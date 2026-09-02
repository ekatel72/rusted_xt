use crate::machine::chipset::pit8253::Pit8253Response;
use crate::types::SAMPLE_RATE;

pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
const PIT_BASE_FREQUENCY: f64 = 1_193_182.0;
const SPEAKER_RISE_TIME_S: f64 = 0.000070;

#[derive(Debug, Clone, Copy)]
pub struct DelayEntry {
    pub pit_clocks: u32,
    pub target_amp: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PitMode {
    Mode0, // InterruptOnTerminalCount
    #[default]
    Mode1, // OneShot
    Mode2, // RateGenerator
    Mode3, // SquareWave
    Mode4, // SoftwareStrobe
    Mode5, // HardwareStrobe
}

impl PitMode {
    pub fn from_u8(mode: u8) -> PitMode {
        match mode {
            0 => PitMode::Mode0,
            1 => PitMode::Mode1,
            2 => PitMode::Mode2,
            3 => PitMode::Mode3,
            4 => PitMode::Mode4,
            5 => PitMode::Mode5,
            _ => PitMode::Mode3, // fallback
        }
    }
}

#[derive(Debug, Default)]
pub struct PcSpeaker {
    gate_select: u8,
    gate: [u8; 2],
    prev_gate_direct: u8,
    delay_queue: Vec<DelayEntry>,
    vol_cur: f32,
    spkr_speed: f32,
    sample_buffer: Vec<f32>,
    last_cpu_cycles: u64,
    pit_clocks_accumulated: f64,
    remaining_pit: f32,
    direct_events: Vec<(u64, u8)>,
    last_timer2_output: bool,
}

impl PcSpeaker {
    pub fn new() -> PcSpeaker {
        PcSpeaker {
            gate_select: PC_SPEAKER_GATE_DIRECT,
            gate: [0; 2],
            prev_gate_direct: 0,
            delay_queue: Vec::with_capacity(256),
            vol_cur: 0.0,
            spkr_speed: (1.0 / SPEAKER_RISE_TIME_S) as f32 / SAMPLE_RATE as f32,
            sample_buffer: Vec::with_capacity(4096),
            last_cpu_cycles: 0,
            pit_clocks_accumulated: 0.0,
            remaining_pit: 0.0,
            direct_events: Vec::with_capacity(256),
            last_timer2_output: true,
        }
    }

    pub fn set_gate_state(&mut self, gate: u8, value: u8) {
        if gate >= 2 {
            return;
        }
        self.gate[gate as usize] = value;
    }

    pub fn record_direct_event(&mut self, cycles: u64, value: u8) {
        self.direct_events.push((cycles, value));
    }

    pub fn select_gate(&mut self, value: u8) {
        self.gate_select = value;
    }

    pub fn tick(&mut self, cpu_cycles: u64, cpu_freq_hz: u64, pit_response: &Pit8253Response) {
        let elapsed_cpu = cpu_cycles.saturating_sub(self.last_cpu_cycles);
        self.last_cpu_cycles = cpu_cycles;

        let cpu_freq = cpu_freq_hz as f64;
        let pit_per_cpu = PIT_BASE_FREQUENCY / cpu_freq;

        self.direct_events.sort_by_key(|(c, _)| *c);
        let tick_start = cpu_cycles.saturating_sub(elapsed_cpu);
        let mut prev_cycle = tick_start;
        let mut accumulated_pit = 0.0f64;

        for (event_cycles, value) in &self.direct_events {
            if *event_cycles < tick_start || *event_cycles > cpu_cycles {
                continue;
            }
            let delta_cpu = event_cycles - prev_cycle;
            let delta_pit_total = delta_cpu as f64 * pit_per_cpu;
            let delta_pit_u = delta_pit_total as u32;
            let frac = delta_pit_total - delta_pit_u as f64;
            accumulated_pit += frac;
            let extra = accumulated_pit as u32;
            accumulated_pit -= extra as f64;
            let pit_clocks = delta_pit_u + extra;

            if let Some(last) = self.delay_queue.last_mut() {
                last.pit_clocks += pit_clocks;
            } else {
                self.delay_queue.push(DelayEntry {
                    pit_clocks,
                    target_amp: self.vol_cur,
                });
            }

            self.gate[PC_SPEAKER_GATE_DIRECT as usize] = *value;
            if *value != self.prev_gate_direct {
                let amp = self.compute_target_amplitude(pit_response.speaker_output);
                self.delay_queue.push(DelayEntry {
                    pit_clocks: 0,
                    target_amp: amp,
                });
                self.prev_gate_direct = *value;
            }
            prev_cycle = *event_cycles;
        }
        self.direct_events.clear();

        let remaining_cpu = cpu_cycles - prev_cycle;
        let pit_clocks_total = remaining_cpu as f64 * pit_per_cpu;
        let pit_clocks_total_u = pit_clocks_total as u32;
        let frac = pit_clocks_total - pit_clocks_total_u as f64;
        self.pit_clocks_accumulated += frac + accumulated_pit;
        let extra = self.pit_clocks_accumulated as u32;
        self.pit_clocks_accumulated -= extra as f64;
        let pit_clocks = pit_clocks_total_u + extra;

        if let Some(last) = self.delay_queue.last_mut() {
            last.pit_clocks += pit_clocks;
        } else {
            self.delay_queue.push(DelayEntry {
                pit_clocks,
                target_amp: self.vol_cur,
            });
        }

        let timer2_changed = self.last_timer2_output != pit_response.speaker_output;
        if timer2_changed {
            let amp = self.compute_target_amplitude(pit_response.speaker_output);
            self.delay_queue.push(DelayEntry {
                pit_clocks: 0,
                target_amp: amp,
            });
            self.last_timer2_output = pit_response.speaker_output;
        }

        self.generate_samples();
    }

    fn compute_target_amplitude(&self, timer2_output: bool) -> f32 {
        let direct_active = self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0;
        let output = if self.gate_select == PC_SPEAKER_USE_TIMER2 {
            timer2_output && direct_active
        } else {
            direct_active
        };
        if output {
            0.4f32
        } else {
            -0.4f32
        }
    }

    fn generate_samples(&mut self) {
        let pit_per_sample = (PIT_BASE_FREQUENCY / SAMPLE_RATE as f64) as f32;
        let mut idx = 0;
        while idx < self.delay_queue.len() {
            let entry = &self.delay_queue[idx];
            let mut entry_pit = entry.pit_clocks as f32 + self.remaining_pit;
            let target = entry.target_amp;

            // pit_clocks=0 means an instantaneous transition; apply target immediately
            // and carry remaining_pit forward to the next entry.
            if entry.pit_clocks == 0 {
                self.vol_cur = target;
                idx += 1;
                continue;
            }

            while entry_pit >= pit_per_sample {
                let delta = target - self.vol_cur;
                let max_delta = self.spkr_speed * pit_per_sample;
                if delta > max_delta {
                    self.vol_cur += max_delta;
                } else if delta < -max_delta {
                    self.vol_cur -= max_delta;
                } else {
                    self.vol_cur = target;
                }
                self.sample_buffer.push(self.vol_cur);
                self.sample_buffer.push(self.vol_cur);
                entry_pit -= pit_per_sample;
            }
            self.remaining_pit = entry_pit;
            idx += 1;
        }

        self.delay_queue.clear();
    }

    pub fn drain_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.sample_buffer)
    }

    pub fn amplitude(&self) -> f32 {
        self.vol_cur
    }
}

use std::collections::VecDeque;

use crate::machine::chipset::pit8253::{PitCounter, PitMode, Transition, MINIMUM_COUNTER_F};
use crate::types::SAMPLE_RATE;

pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;

const AMPLITUDE_POSITIVE: f32 = 0.4f32;
const AMPLITUDE_NEGATIVE: f32 = -0.4f32;
const SINC_OVERSAMPLING_FACTOR: usize = 32;
const SINC_FILTER_DURATION_US: usize = 3125; // 3.125 ms
const SINC_FILTER_QUALITY: usize =
    (SAMPLE_RATE as usize * SINC_FILTER_DURATION_US + 1_000_000 - 1) / 1_000_000; // =150
const SINC_LUT_SIZE: usize = SINC_FILTER_QUALITY * SINC_OVERSAMPLING_FACTOR; // =4800
const SAMPLE_RATE_PER_MS: usize = (SAMPLE_RATE / 1000.0) as usize; // =48
const WAVEFORM_SIZE: usize = SINC_FILTER_QUALITY + SAMPLE_RATE_PER_MS; // =198
const SINC_AMPLITUDE_FADE: f32 = 0.999f32;
const REFERENCE_SAMPLE_RATE: f64 = 32000.0;
const REFERENCE_CUTOFF_MARGIN: f64 = 0.2;

#[derive(Debug, Default)]
pub struct PcSpeaker {
    gate_select: u8,
    gate: [u8; 2],
    prev_gate_direct: u8,
    prev_amplitude: f32,
    sample_buffer: Vec<f32>,
    last_cpu_cycles: u64,
    pit_clocks_accumulated: f64,
    direct_events: Vec<(u64, u8)>,
    waveform: VecDeque<f32>,
    sinc_lut: Vec<f32>,
    integrator_state: f32,
    pit_counter: PitCounter,
    speaker_enabled: bool,
}

impl PcSpeaker {
    pub fn new() -> PcSpeaker {
        let sinc_lut = Self::build_sinc_lut();
        PcSpeaker {
            gate_select: PC_SPEAKER_GATE_DIRECT,
            gate: [0; 2],
            prev_gate_direct: 0,
            prev_amplitude: AMPLITUDE_NEGATIVE,
            sample_buffer: Vec::with_capacity(4096),
            last_cpu_cycles: 0,
            pit_clocks_accumulated: 0.0,
            direct_events: Vec::with_capacity(256),
            waveform: VecDeque::from(vec![0.0f32; WAVEFORM_SIZE]),
            sinc_lut,
            integrator_state: 0.0,
            pit_counter: PitCounter::default(),
            speaker_enabled: false,
        }
    }

    pub fn pit_write_control(&mut self, mode: PitMode) {
        let trans = self.pit_counter.write_control(mode);
        self.add_pit_transitions(trans);
    }

    pub fn pit_write_count(&mut self, count: i32) {
        let effective_count = if count == 0 { 0x10000 } else { count };
        let count_f = effective_count as f32;

        if self.pit_counter.mode() == PitMode::SquareWave
            && count_f > 0.0
            && count_f < MINIMUM_COUNTER_F
        {
            let toggled = if self.prev_amplitude > 0.0 {
                AMPLITUDE_NEGATIVE
            } else {
                AMPLITUDE_POSITIVE
            };
            self.add_impulse(0.0, toggled);

            self.pit_counter.invalidate();
            return;
        }

        let trans = self.pit_counter.write_count(count);
        self.add_pit_transitions(trans);
    }

    pub fn pit_set_gate(&mut self, gate: bool) {
        let trans = self.pit_counter.enable_gate(gate);
        self.add_pit_transitions(trans);
    }

    pub fn pit_sync_advance(&mut self, duration_ms: f32) {
        let trans = self.pit_counter.advance(duration_ms);
        self.add_pit_transitions(trans);
    }

    pub fn reset_cpu_cycles(&mut self, cpu_cycles: u64) {
        self.last_cpu_cycles = cpu_cycles;
        self.pit_clocks_accumulated = 0.0;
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

    pub fn set_speaker_enabled(&mut self, enabled: bool) {
        self.speaker_enabled = enabled;
    }

    pub fn tick(&mut self, cpu_cycles: u64, cpu_freq_hz: u64) {
        let elapsed_cpu = cpu_cycles.saturating_sub(self.last_cpu_cycles);
        self.last_cpu_cycles = cpu_cycles;
        let elapsed_samples_f = if cpu_freq_hz == 0 {
            0.0
        } else {
            elapsed_cpu as f64 / cpu_freq_hz as f64 * SAMPLE_RATE
        };
        let total_samples_f = elapsed_samples_f + self.pit_clocks_accumulated;
        let output_samples = total_samples_f.floor() as usize;
        self.pit_clocks_accumulated = total_samples_f - output_samples as f64;

        let duration_ms = if cpu_freq_hz == 0 {
            0.0f32
        } else {
            (elapsed_cpu as f64 / cpu_freq_hz as f64 * 1000.0) as f32
        };
        if duration_ms > 0.0 {
            self.pit_sync_advance(duration_ms);
        }

        self.direct_events.sort_by_key(|(c, _)| *c);
        let tick_start = cpu_cycles.saturating_sub(elapsed_cpu);

        let mut merged: Vec<(f32, f32)> = Vec::new();

        if self.speaker_enabled {
            for i in 0..self.direct_events.len() {
                let (event_cycles, value) = self.direct_events[i];
                if event_cycles < tick_start || event_cycles > cpu_cycles {
                    continue;
                }
                let offset = if cpu_freq_hz == 0 {
                    0.0f32
                } else {
                    ((event_cycles - tick_start) as f64 / cpu_freq_hz as f64 * SAMPLE_RATE) as f32
                };
                self.gate[PC_SPEAKER_GATE_DIRECT as usize] = value;
                if value != self.prev_gate_direct {
                    let amp = self.compute_target_amplitude();
                    merged.push((offset, amp));
                    self.prev_gate_direct = value;
                }
            }
        }
        self.direct_events.clear();

        merged.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (offset, amp) in merged {
            self.add_impulse(offset, amp);
        }

        self.generate_samples(output_samples);
        self.apply_output_filters();
    }

    fn add_pit_transitions(&mut self, transitions: Vec<Transition>) {
        for t in transitions {
            let offset_samples = (t.offset_ms as f64 / 1000.0 * SAMPLE_RATE) as f32;
            if t.toggled {
                let amp = if self.prev_amplitude > 0.0 {
                    AMPLITUDE_NEGATIVE
                } else {
                    AMPLITUDE_POSITIVE
                };
                self.add_impulse(offset_samples, amp);
            } else {
                let amp = if t.state {
                    AMPLITUDE_POSITIVE
                } else {
                    AMPLITUDE_NEGATIVE
                };
                self.add_impulse(offset_samples, amp);
            }
        }
    }

    fn compute_target_amplitude(&self) -> f32 {
        if !self.speaker_enabled {
            return AMPLITUDE_NEGATIVE;
        }
        if self.gate_select == PC_SPEAKER_USE_TIMER2 {
            if self.pit_counter.output_state() {
                AMPLITUDE_POSITIVE
            } else {
                AMPLITUDE_NEGATIVE
            }
        } else {
            let direct_active = self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0;
            if direct_active {
                AMPLITUDE_POSITIVE
            } else {
                AMPLITUDE_NEGATIVE
            }
        }
    }

    fn generate_samples(&mut self, count: usize) {
        let available = self.waveform.len();
        for i in 0..count {
            let val = if i < available {
                self.waveform.pop_front().unwrap()
            } else {
                0.0f32
            };
            if i < available {
                self.waveform.push_back(0.0f32);
            }
            self.integrator_state += val;
            let out = self.integrator_state;
            self.sample_buffer.push(out);
            self.sample_buffer.push(out);
            self.integrator_state *= SINC_AMPLITUDE_FADE;
        }
        if count > available {
            self.prev_amplitude = 0.0f32; // NeutralAmplitude reset
        }
    }

    fn apply_output_filters(&mut self) {
        let len = self.sample_buffer.len();
        if len == 0 {
            return;
        }
        for i in (0..len).step_by(2) {
            let mono = self.sample_buffer[i];
            if mono.is_nan() || mono.is_infinite() {
                continue;
            }
            if !mono.is_nan() && !mono.is_infinite() {
                self.sample_buffer[i] = mono;
                if i + 1 < len {
                    self.sample_buffer[i + 1] = mono;
                }
            }
        }
    }

    pub fn drain_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.sample_buffer)
    }

    pub fn amplitude(&self) -> f32 {
        self.prev_amplitude
    }

    fn build_sinc_lut() -> Vec<f32> {
        let fs = SAMPLE_RATE;
        let q = SINC_FILTER_QUALITY as f64;
        let gain = REFERENCE_SAMPLE_RATE / fs;
        let fc = fs / (2.0 + Self::cutoff_margin());

        let sample_step = 1.0 / (fs * SINC_OVERSAMPLING_FACTOR as f64);
        let mut lut = vec![0.0f32; SINC_LUT_SIZE];

        let mut sample_time = 0.0f64;
        for i in 0..SINC_LUT_SIZE {
            lut[i] = Self::calc_impulse(sample_time, fs, fc, q, gain) as f32;
            sample_time += sample_step;
        }
        lut
    }

    fn calc_impulse(t: f64, fs: f64, fc: f64, q: f64, gain: f64) -> f64 {
        if t <= 0.0 || t * fs >= q {
            return 0.0;
        }
        let midpoint = q / (2.0 * fs);
        let window = 1.0 + (2.0 * fs * std::f64::consts::PI * (midpoint - t) / q).cos();
        let amplitude =
            gain * window * Self::sinc(2.0 * fc * std::f64::consts::PI * (t - midpoint)) / 2.0;
        amplitude
    }

    fn cutoff_margin() -> f64 {
        (SAMPLE_RATE / REFERENCE_SAMPLE_RATE) * (2.0 + REFERENCE_CUTOFF_MARGIN) - 2.0
    }

    fn sinc(x: f64) -> f64 {
        if x == 0.0 {
            1.0
        } else {
            x.sin() / x
        }
    }

    fn add_impulse(&mut self, offset: f32, amplitude: f32) {
        if (amplitude - self.prev_amplitude).abs() < 1e-9 {
            return;
        }
        self.prev_amplitude = amplitude;

        let base = offset.max(0.0);
        let oversample = SINC_OVERSAMPLING_FACTOR as i32;

        let index_f = base.floor();
        let leads = base - index_f;
        let lead = (leads * oversample as f32).floor() as i32;
        let offset_i = index_f as i32;
        let phase = lead;
        let k_start = if phase == 0 { 1 } else { 0 };

        let waveform_len = self.waveform.len() as i32;
        let k_end = (SINC_FILTER_QUALITY as i32).min(waveform_len - offset_i);
        if k_end <= k_start {
            return;
        }

        for k in k_start..k_end {
            let lut_idx = phase as usize + (k as usize) * SINC_OVERSAMPLING_FACTOR;
            if lut_idx >= self.sinc_lut.len() {
                break;
            }
            let w_idx = offset_i as usize + k as usize;
            if w_idx >= self.waveform.len() {
                break;
            }
            self.waveform[w_idx] += amplitude * self.sinc_lut[lut_idx];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PIT_BASE_FREQUENCY: f64 = 1_193_182.0;

    #[test]
    fn impulse_add_and_integrate() {
        let mut spk = PcSpeaker::new();
        spk.add_impulse(0.0, 0.4);
        spk.generate_samples(WAVEFORM_SIZE / 2);
        let s = spk.drain_samples();
        assert_eq!(s.len(), WAVEFORM_SIZE); // stereo: 2 * (WAVEFORM_SIZE/2)

        let mid = s.len() / 2;
        let max_val = s[mid..].iter().cloned().fold(0.0f32, f32::max);
        assert!(
            max_val > 0.0,
            "impulse should produce positive output after group delay"
        );
    }

    #[test]
    fn impulse_deduplication() {
        let mut spk1 = PcSpeaker::new();
        spk1.add_impulse(0.0, 0.4);
        spk1.generate_samples(WAVEFORM_SIZE / 2);
        let s1 = spk1.drain_samples();

        let mut spk2 = PcSpeaker::new();
        spk2.add_impulse(0.0, 0.4);
        spk2.add_impulse(0.0, 0.4);
        spk2.generate_samples(WAVEFORM_SIZE / 2);
        let s2 = spk2.drain_samples();

        let sum1: f32 = s1.iter().sum();
        let sum2: f32 = s2.iter().sum();
        assert!(
            (sum1 - sum2).abs() < 1e-6,
            "deduplicated impulse should produce same integrated output"
        );
    }

    #[test]
    fn integrator_fade() {
        let mut spk = PcSpeaker::new();
        spk.integrator_state = 1.0;
        spk.generate_samples(10);
        assert!(spk.integrator_state < 1.0);
        assert!(spk.integrator_state > 0.95);
    }

    #[test]
    fn tick_generates_samples() {
        let mut spk = PcSpeaker::new();
        spk.last_cpu_cycles = 0;
        let cpu_freq = PIT_BASE_FREQUENCY as u64;
        spk.tick((PIT_BASE_FREQUENCY / SAMPLE_RATE) as u64 + 1, cpu_freq);
        assert!(!spk.drain_samples().is_empty());
    }

    #[test]
    fn mode3_flips_average_near_zero() {
        let mut spk = PcSpeaker::new();
        spk.pit_write_control(PitMode::SquareWave);
        spk.pit_write_count(10);
        spk.pit_set_gate(true);

        let cpu_freq = PIT_BASE_FREQUENCY as u64;
        let cycles_per_tick = (PIT_BASE_FREQUENCY / SAMPLE_RATE * 50.0) as u64; // 50 samples

        for _ in 0..10 {
            spk.tick(cycles_per_tick, cpu_freq);
        }

        let s = spk.drain_samples();
        assert!(!s.is_empty());
        let avg = s.iter().sum::<f32>() / s.len() as f32;
        assert!(
            avg.abs() < 0.1,
            "average should be near zero under rapid toggling, got {}",
            avg
        );
    }

    #[test]
    fn test_pit_counter_immediate_sync_generates_impulses() {
        let mut spk = PcSpeaker::new();
        spk.pit_write_control(PitMode::SquareWave);
        spk.pit_write_count(1000);
        spk.pit_set_gate(true);

        let cpu_freq = PIT_BASE_FREQUENCY as u64;
        // 10 ms worth of CPU cycles
        let cycles_per_tick = (PIT_BASE_FREQUENCY / 100.0) as u64;

        spk.tick(cycles_per_tick, cpu_freq);
        let s = spk.drain_samples();
        assert!(
            !s.is_empty(),
            "samples should be generated after PitCounter advance"
        );
    }
}

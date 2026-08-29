use crate::machine::timing::Timing;
use crate::types::{Timer, TimerCalleeId, SAMPLE_RATE};

pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
const PC_SPEAKER_MOVEMENT: f32 = 800.0 / 32768.0;

#[derive(Debug, Default)]
pub struct PcSpeaker {
    gate_select: u8,
    gate: [u8; 2usize],
    amplitude: f32,
    sample_buffer: Vec<f32>,
}

impl PcSpeaker {
    pub fn new() -> PcSpeaker {
        PcSpeaker::default()
    }

    pub fn init(&mut self, timing: &mut Timing) {
        self.gate_select = PC_SPEAKER_GATE_DIRECT;
        let timer = Timer {
            interval: SAMPLE_RATE as u64,
            previous: 0,
            callee_id: TimerCalleeId::PCSpeaker,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
    }

    pub fn set_gate_state(&mut self, gate: u8, value: u8) {
        // assert!(gate < 2);
        if gate >= 2 {
            return;
        }
        self.gate[gate as usize] = value;
    }

    pub fn select_gate(&mut self, value: u8) {
        self.gate_select = value;
    }

    pub fn tick(&mut self) {
        if self.gate_select == PC_SPEAKER_USE_TIMER2 {
            if self.gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                && self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
            {
                if self.amplitude < 15000.0 / 32768.0 {
                    self.amplitude += PC_SPEAKER_MOVEMENT;
                }
            } else if self.amplitude > 0.0 {
                self.amplitude -= PC_SPEAKER_MOVEMENT;
            }
        } else {
            if self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                if self.amplitude < 15000.0 / 32768.0 {
                    self.amplitude += PC_SPEAKER_MOVEMENT;
                }
            } else if self.amplitude > 0.0 {
                self.amplitude -= PC_SPEAKER_MOVEMENT;
            }
        }
        if self.amplitude > 15000.0 / 32768.0 {
            self.amplitude = 15000.0 / 32768.0;
        }
        if self.amplitude < 0.0 {
            self.amplitude = 0.0;
        }
        self.sample_buffer.push(self.amplitude);
        self.sample_buffer.push(self.amplitude);
    }

    pub fn drain_samples(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.sample_buffer)
    }

    pub fn amplitude(&self) -> f32 {
        if self.gate_select == PC_SPEAKER_USE_TIMER2 {
            if self.gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                && self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
            {
                5000.0 / 32768.0
            } else {
                -5000.0 / 32768.0
            }
        } else {
            if self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                5000.0 / 32768.0
            } else {
                -5000.0 / 32768.0
            }
        }
    }
}

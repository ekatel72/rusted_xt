use crate::machine::timing::Timing;
use crate::types::{SAMPLE_RATE, Timer, TimerCalleeId};

pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
const PC_SPEAKER_MOVEMENT: i16 = 800;

#[derive(Debug, Default)]
pub struct PcSpeaker {
    gateSelect: u8,
    gate: [u8; 2usize],
    amplitude: i16,
    sampleBuffer: Vec<i16>,
}

impl PcSpeaker {
    pub fn new() -> PcSpeaker {
        PcSpeaker::default()
    }

    pub fn init(&mut self, timing: &mut Timing) {
        self.gateSelect = PC_SPEAKER_GATE_DIRECT;
        let timer = Timer {
            interval: SAMPLE_RATE as u64,
            previous: 0,
            callee_id: TimerCalleeId::PCSpeaker,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
    }

    pub fn setGateState(&mut self, gate: u8, value: u8) {
        // assert!(gate < 2);
        if gate >= 2 {
            return;
        }
        self.gate[gate as usize] = value;
    }

    pub fn selectGate(&mut self, value: u8) {
        self.gateSelect = value;
    }

    pub fn tick(&mut self) {
        if self.gateSelect == PC_SPEAKER_USE_TIMER2 {
            if self.gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                && self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
            {
                if self.amplitude < 15000 {
                    self.amplitude += PC_SPEAKER_MOVEMENT;
                }
            } else if self.amplitude > 0 {
                self.amplitude -= PC_SPEAKER_MOVEMENT;
            }
        } else {
            if self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                if self.amplitude < 15000 {
                    self.amplitude += PC_SPEAKER_MOVEMENT;
                }
            } else if self.amplitude > 0 {
                self.amplitude -= PC_SPEAKER_MOVEMENT;
            }
        }
        if self.amplitude > 15000 {
            self.amplitude = 15000;
        }
        if self.amplitude < 0 {
            self.amplitude = 0;
        }
        self.sampleBuffer.push(self.amplitude);
    }

    pub fn drain_samples(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.sampleBuffer)
    }

    pub fn amplitude(&self) -> i16 {
        if self.gateSelect == PC_SPEAKER_USE_TIMER2 {
            if self.gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                && self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
            {
                5000
            } else {
                -5000
            }
        } else {
            if self.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                5000
            } else {
                -5000
            }
        }
    }
}

#![allow(non_snake_case)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::machine::MACHINE_t;
use crate::timing::{TimerCallBack, TimerRequest, Timing};
use crate::types::SAMPLE_RATE;

pub const PC_SPEAKER_GATE_TIMER2: u8 = 1;
pub const PC_SPEAKER_USE_TIMER2: u8 = 1;
pub const PC_SPEAKER_GATE_DIRECT: u8 = 0;
pub const PC_SPEAKER_USE_DIRECT: u8 = 0;
const PC_SPEAKER_MOVEMENT: i16 = 800;

#[derive(Debug, Copy, Clone)]
pub struct PCSPEAKER_t {
    gateSelect: u8,
    gate: [u8; 2usize],
    amplitude: i16,
}

#[derive(Clone)]
pub struct PCSPEAKER(Rc<RefCell<PCSPEAKER_t>>);
impl PCSPEAKER {
    pub fn new() -> PCSPEAKER {
        PCSPEAKER(Rc::new(RefCell::new(PCSPEAKER_t {
            gateSelect: 0,
            gate: [0; 2usize],
            amplitude: 0,
        })))
    }

    pub fn init(&mut self, mut timing: Timing) {
        self.0.borrow_mut().gateSelect = PC_SPEAKER_GATE_DIRECT;
        timing.addTimer(self.callback(), SAMPLE_RATE, true);
    }

    pub fn setGateState(&mut self, gate: u8, value: u8) {
        // assert!(gate < 2);
        if gate >= 2 {
            return;
        }
        self.0.borrow_mut().gate[gate as usize] = value;
    }

    pub fn selectGate(&mut self, value: u8) {
        self.0.borrow_mut().gateSelect = value;
    }

    // pub fn getSample(&self) -> i16 {
    //     self.0.borrow().amplitude
    // }

    fn callback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let mut ref_mut = cloned.0.borrow_mut();
                if ref_mut.gateSelect == PC_SPEAKER_USE_TIMER2 {
                    if ref_mut.gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                        && ref_mut.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
                    {
                        if ref_mut.amplitude < 15000 {
                            ref_mut.amplitude += PC_SPEAKER_MOVEMENT;
                        }
                    } else if ref_mut.amplitude > 0 {
                        ref_mut.amplitude -= PC_SPEAKER_MOVEMENT;
                    }
                } else {
                    if ref_mut.gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                        if ref_mut.amplitude < 15000 {
                            ref_mut.amplitude += PC_SPEAKER_MOVEMENT;
                        }
                    } else if ref_mut.amplitude > 0 {
                        ref_mut.amplitude -= PC_SPEAKER_MOVEMENT;
                    }
                }
                if ref_mut.amplitude > 15000 {
                    ref_mut.amplitude = 15000;
                }
                if ref_mut.amplitude < 0 {
                    ref_mut.amplitude = 0;
                }
                None
            },
        ))
    }
}

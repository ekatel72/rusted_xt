#![allow(non_snake_case)]

use std::ptr::write_bytes;

use crate::timing::{TIMING_ENABLED, Timing};
use crate::types::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_GATE_TIMER2, PC_SPEAKER_USE_TIMER2, SAMPLE_RATE,
};

const PC_SPEAKER_MOVEMENT: i16 = 800;

#[derive(Debug, Copy, Clone)]
pub struct PCSPEAKER_t {
    pub pcspeaker_gateSelect: u8,
    pub pcspeaker_gate: [u8; 2usize],
    pub pcspeaker_amplitude: i16,
}

impl PCSPEAKER_t {
    pub fn new() -> PCSPEAKER_t {
        PCSPEAKER_t {
            pcspeaker_gateSelect: 0,
            pcspeaker_gate: [0; 2usize],
            pcspeaker_amplitude: 0,
        }
    }

    pub fn init(timing: *mut Timing, spk: *mut PCSPEAKER_t) {
        unsafe {
            write_bytes(spk, 0, 1);
            (*spk).pcspeaker_gateSelect = PC_SPEAKER_GATE_DIRECT;
            Timing::addTimer(timing, Self::callback(spk), SAMPLE_RATE, TIMING_ENABLED);
        }
    }

    pub fn setGateState(spk: *mut PCSPEAKER_t, gate: u8, value: u8) {
        unsafe {
            // assert!(gate < 2);
            if gate >= 2 {
                return;
            }
            (*spk).pcspeaker_gate[gate as usize] = value;
        }
    }

    pub fn selectGate(spk: *mut PCSPEAKER_t, value: u8) {
        unsafe {
            (*spk).pcspeaker_gateSelect = value;
        }
    }

    pub fn getSample(spk: *mut PCSPEAKER_t) -> i16 {
        unsafe { (*spk).pcspeaker_amplitude }
    }

    fn callback(spk: *mut PCSPEAKER_t) -> Box<dyn FnMut()> {
        Box::new(move || unsafe {
            if (*spk).pcspeaker_gateSelect == PC_SPEAKER_USE_TIMER2 {
                if (*spk).pcspeaker_gate[PC_SPEAKER_GATE_TIMER2 as usize] != 0
                    && (*spk).pcspeaker_gate[PC_SPEAKER_GATE_DIRECT as usize] != 0
                {
                    if (*spk).pcspeaker_amplitude < 15000 {
                        (*spk).pcspeaker_amplitude += PC_SPEAKER_MOVEMENT;
                    }
                } else if (*spk).pcspeaker_amplitude > 0 {
                    (*spk).pcspeaker_amplitude -= PC_SPEAKER_MOVEMENT;
                }
            } else {
                if (*spk).pcspeaker_gate[PC_SPEAKER_GATE_DIRECT as usize] != 0 {
                    if (*spk).pcspeaker_amplitude < 15000 {
                        (*spk).pcspeaker_amplitude += PC_SPEAKER_MOVEMENT;
                    }
                } else if (*spk).pcspeaker_amplitude > 0 {
                    (*spk).pcspeaker_amplitude -= PC_SPEAKER_MOVEMENT;
                }
            }
            if (*spk).pcspeaker_amplitude > 15000 {
                (*spk).pcspeaker_amplitude = 15000;
            }
            if (*spk).pcspeaker_amplitude < 0 {
                (*spk).pcspeaker_amplitude = 0;
            }
        })
    }
}

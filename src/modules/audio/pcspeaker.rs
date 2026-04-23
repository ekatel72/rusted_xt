#![allow(non_snake_case)]

use core::ffi::{c_short, c_uchar, c_void};
use core::mem::size_of;

use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_GATE_TIMER2, PC_SPEAKER_USE_TIMER2, SAMPLE_RATE, memset,
};

const PC_SPEAKER_MOVEMENT: c_short = 800;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct PCSPEAKER_t {
    pub pcspeaker_gateSelect: c_uchar,
    pub pcspeaker_gate: [c_uchar; 2usize],
    pub pcspeaker_amplitude: c_short,
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pcspeaker_callback(spk: *mut PCSPEAKER_t) {
    unsafe {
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
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pcspeaker_setGateState(
    spk: *mut PCSPEAKER_t,
    gate: c_uchar,
    value: c_uchar,
) {
    unsafe {
        // assert!(gate < 2);
        if gate >= 2 {
            return;
        }
        (*spk).pcspeaker_gate[gate as usize] = value;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pcspeaker_selectGate(spk: *mut PCSPEAKER_t, value: c_uchar) {
    unsafe {
        (*spk).pcspeaker_gateSelect = value;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pcspeaker_getSample(spk: *mut PCSPEAKER_t) -> c_short {
    unsafe {
        return (*spk).pcspeaker_amplitude;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn pcspeaker_init(spk: *mut PCSPEAKER_t) {
    unsafe {
        memset(spk as *mut c_void, 0, size_of::<PCSPEAKER_t>());
        (*spk).pcspeaker_gateSelect = PC_SPEAKER_GATE_DIRECT;
        timing_addTimer(
            pcspeaker_callback as *mut c_void,
            spk as *mut c_void,
            SAMPLE_RATE,
            TIMING_ENABLED,
        );
    }
}

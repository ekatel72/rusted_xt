#![allow(non_snake_case)]

use core::ffi::{c_uchar, c_uint, c_void};
use core::mem::size_of;
use core::ptr::null_mut;

use crate::modules::audio::pcspeaker::{PCSPEAKER_t, pcspeaker_selectGate, pcspeaker_setGateState};
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{
    KEYSTATE_t, PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2, ReadB,
    WriteB, memset,
};
use crate::videocard;

const VIDEO_CARD_CGA: c_uchar = 1;
const VIDEO_CARD_VGA: c_uchar = 3;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8255_t {
    pub sw2: c_uchar,
    pub portA: c_uchar,
    pub portB: c_uchar,
    pub portC: c_uchar,
    pub keystate: *mut KEYSTATE_t,
    pub pcspeaker: *mut PCSPEAKER_t,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8255_readport(i8255: *mut c_void, portnum: c_uint) -> c_uchar {
    unsafe {
        let i8255 = i8255 as *mut I8255_t;
        match portnum & 7 {
            0 => return (*(*i8255).keystate).scancode,
            1 => return (*i8255).portB,
            2 => {
                if ((*i8255).portB & 8) != 0 {
                    return (*i8255).sw2 >> 4;
                }
                return (*i8255).sw2 & 0x0F;
            }
            _ => {}
        }
    }
    return 0xFF;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8255_writeport(i8255: *mut c_void, portnum: c_uint, value: u8) {
    unsafe {
        let i8255 = i8255 as *mut I8255_t;
        match portnum & 7 {
            0 => {
                (*(*i8255).keystate).scancode = 0xAA;
            }
            1 => {
                if value & 0x01 != 0 {
                    pcspeaker_selectGate((*i8255).pcspeaker, PC_SPEAKER_USE_TIMER2);
                } else {
                    pcspeaker_selectGate((*i8255).pcspeaker, PC_SPEAKER_USE_DIRECT);
                }
                pcspeaker_setGateState(
                    (*i8255).pcspeaker,
                    PC_SPEAKER_GATE_DIRECT,
                    (value >> 1) & 1,
                );
                if (value & 0x40 != 0) && ((*i8255).portB & 0x40) == 0 {
                    (*(*i8255).keystate).scancode = 0xAA;
                }
                (*i8255).portB = (value & 0xEF) | ((*i8255).portB & 0x10);
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8255_refreshToggle(i8255: *mut c_void) {
    unsafe {
        let i8255 = i8255 as *mut I8255_t;
        //simulate DRAM refresh toggle, many BIOSes require this...
        (*i8255).portB ^= 0x10;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8255_init(
    i8255: *mut I8255_t,
    keystate: *mut KEYSTATE_t,
    pcspeaker: *mut PCSPEAKER_t,
) {
    unsafe {
        memset(i8255 as *mut c_void, 0, size_of::<I8255_t>());
        (*i8255).keystate = keystate;
        (*i8255).pcspeaker = pcspeaker;

        if videocard == VIDEO_CARD_VGA {
            (*i8255).sw2 = 0x46;
        } else if videocard == VIDEO_CARD_CGA {
            (*i8255).sw2 = 0x66;
        }
        ports_cbRegister(
            0x60,
            6,
            i8255_readport as *mut ReadB,
            null_mut(),
            i8255_writeport as *mut WriteB,
            null_mut(),
            i8255 as *mut c_void,
        );
        timing_addTimer(
            i8255_refreshToggle as *mut c_void,
            i8255 as *mut c_void,
            66667.0,
            TIMING_ENABLED,
        );
    }
}

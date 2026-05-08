#![allow(non_snake_case)]

use std::collections::VecDeque;
use std::ptr::{null_mut, write_bytes};

use crate::modules::audio::pcspeaker::PCSPEAKER_t;
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, Timing};
use crate::types::{
    KEYSTATE_t, PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2, ReadB, WriteB,
};

const NUM_PORTS: usize = 6;

#[allow(unused)]
#[derive(Debug, Copy, Clone)]
pub struct I8255_t {
    pub sw2: u8,
    pub portA: u8,
    pub portB: u8,
    pub portC: u8,
    pub keystate: *mut KEYSTATE_t,
    pub pcspeaker: *mut PCSPEAKER_t,
}

impl I8255_t {
    pub fn new() -> I8255_t {
        I8255_t {
            sw2: 0,
            portA: 0,
            portB: 0,
            portC: 0,
            keystate: null_mut(),
            pcspeaker: null_mut(),
        }
    }

    pub fn init(
        timing: *mut Timing,
        i8255: *mut I8255_t,
        keystate: *mut KEYSTATE_t,
        pcspeaker: *mut PCSPEAKER_t,
    ) {
        unsafe {
            write_bytes(i8255, 0, 1);
            (*i8255).keystate = keystate;
            (*i8255).pcspeaker = pcspeaker;
            (*i8255).sw2 = 0x46;

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(Self::readport(i8255)));
                read_ws.push_back(None);
                write_bs.push_back(Some(Self::writeport(i8255)));
                write_ws.push_back(None);
            }
            ports_cbRegister(0x60, read_bs, read_ws, write_bs, write_ws);
            Timing::addTimer(timing, Self::refreshToggle(i8255), 66667.0, TIMING_ENABLED);
        }
    }

    fn readport(i8255: *mut I8255_t) -> ReadB {
        Box::new(move |portnum| unsafe {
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
            0xFF
        })
    }

    fn writeport(i8255: *mut I8255_t) -> WriteB {
        Box::new(move |portnum, value| unsafe {
            match portnum & 7 {
                0 => {
                    (*(*i8255).keystate).scancode = 0xAA;
                }
                1 => {
                    if value & 0x01 != 0 {
                        PCSPEAKER_t::selectGate((*i8255).pcspeaker, PC_SPEAKER_USE_TIMER2);
                    } else {
                        PCSPEAKER_t::selectGate((*i8255).pcspeaker, PC_SPEAKER_USE_DIRECT);
                    }
                    PCSPEAKER_t::setGateState(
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
        })
    }

    fn refreshToggle(i8255: *mut I8255_t) -> Box<dyn FnMut()> {
        Box::new(move || unsafe {
            //simulate DRAM refresh toggle, many BIOSes require this...
            (*i8255).portB ^= 0x10;
        })
    }
}

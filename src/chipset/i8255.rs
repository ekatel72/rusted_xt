#![allow(non_snake_case)]

use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::ptr::null_mut;
use std::rc::Rc;

use crate::cpu::types::CPU_t;
use crate::machine::Machine;
use crate::modules::audio::pcspeaker::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2, PCSPEAKER,
};
use crate::timing::{TimerCallBack, TimerRequest, Timing};
use crate::types::{KEYSTATE_t, ReadB, WriteB};

const NUM_PORTS: usize = 6;

#[allow(unused)]
#[derive(Clone)]
pub struct I8255_t {
    sw2: u8,
    portA: u8,
    portB: u8,
    portC: u8,
    keystate: *mut KEYSTATE_t,
    pcspeaker: OnceCell<PCSPEAKER>,
}

#[derive(Clone)]
pub struct I8255(Rc<RefCell<I8255_t>>);

impl I8255 {
    pub fn new() -> I8255 {
        I8255(Rc::new(RefCell::new(I8255_t {
            sw2: 0,
            portA: 0,
            portB: 0,
            portC: 0,
            keystate: null_mut(),
            pcspeaker: OnceCell::new(),
        })))
    }

    pub fn init(
        &mut self,
        cpu: *mut CPU_t,
        mut timing: Timing,
        keystate: *mut KEYSTATE_t,
        pcspeaker: PCSPEAKER,
    ) {
        unsafe {
            let cloned = self.0.clone();
            let mut ref_mut = cloned.borrow_mut();
            ref_mut.keystate = keystate;
            let _ = ref_mut.pcspeaker.set(pcspeaker);
            ref_mut.sw2 = 0x46;

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.readport()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.writeport()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x60, read_bs, read_ws, write_bs, write_ws);
            timing.addTimer(self.refreshToggle(), 66667.0, true);
        }
    }

    fn readport(&mut self) -> ReadB {
        let cloned = self.0.clone();
        Rc::new(RefCell::new(move |portnum| unsafe {
            let ref_mut = cloned.borrow_mut();
            match portnum & 7 {
                0 => return (*ref_mut.keystate).scancode,
                1 => return ref_mut.portB,
                2 => {
                    if (ref_mut.portB & 8) != 0 {
                        return ref_mut.sw2 >> 4;
                    }
                    return ref_mut.sw2 & 0x0F;
                }
                _ => {}
            }
            0xFF
        }))
    }

    fn writeport(&mut self) -> WriteB {
        let cloned = self.0.clone();
        Rc::new(RefCell::new(move |portnum, value| unsafe {
            let mut ref_mut = cloned.borrow_mut();
            match portnum & 7 {
                0 => {
                    (*ref_mut.keystate).scancode = 0xAA;
                }
                1 => {
                    let spk = ref_mut.pcspeaker.get_mut().unwrap();
                    if value & 0x01 != 0 {
                        spk.selectGate(PC_SPEAKER_USE_TIMER2);
                    } else {
                        spk.selectGate(PC_SPEAKER_USE_DIRECT);
                    }
                    spk.setGateState(PC_SPEAKER_GATE_DIRECT, (value >> 1) & 1 as u8);
                    if (value & 0x40 != 0) && (ref_mut.portB & 0x40) == 0 {
                        (*ref_mut.keystate).scancode = 0xAA;
                    }
                    ref_mut.portB = (value & 0xEF) | (ref_mut.portB & 0x10);
                }
                _ => {}
            }
        }))
    }

    fn refreshToggle(&mut self) -> TimerCallBack {
        let cloned = self.0.clone();
        Box::new(move |_: &mut Machine| -> Option<TimerRequest> {
            //simulate DRAM refresh toggle, many BIOSes require this...
            cloned.borrow_mut().portB ^= 0x10;
            None
        })
    }
}

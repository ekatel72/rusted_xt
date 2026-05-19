#![allow(non_snake_case)]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::cpu::types::CPU_t;
use crate::machine::MACHINE_t;
use crate::modules::audio::pcspeaker::{
    PC_SPEAKER_GATE_DIRECT, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2,
};
use crate::timing::Timing;
use crate::types::{ReadB, Timer, TimerCallee, TimerCalleeId, TimerRequest, WriteB};

const NUM_PORTS: usize = 6;

#[allow(unused)]
#[derive(Clone)]
pub struct I8255_t {
    sw2: u8,
    portA: u8,
    portB: u8,
    portC: u8,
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
        })))
    }

    pub fn init(&mut self, cpu: *mut CPU_t, mut timing: Timing) {
        unsafe {
            let cloned = self.0.clone();
            let mut ref_mut = cloned.borrow_mut();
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
            let timer = Timer {
                interval: 66667,
                previous: 0,
                callee_id: TimerCalleeId::I8255,
                enabled: true,
            };
            timing.addTimer(timer);
        }
    }

    fn readport(&mut self) -> ReadB {
        let cloned = self.0.clone();
        Rc::new(RefCell::new(move |machine: &mut MACHINE_t, portnum| {
            let ref_mut = cloned.borrow_mut();
            match portnum & 7 {
                0 => return machine.scancode(),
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
        Rc::new(RefCell::new(
            move |machine: &mut MACHINE_t, portnum, value| {
                let mut ref_mut = cloned.borrow_mut();
                match portnum & 7 {
                    0 => {
                        machine.set_scancode(0xAA);
                    }
                    1 => {
                        let mut spk = machine.pcspeaker.clone();
                        if value & 0x01 != 0 {
                            spk.selectGate(PC_SPEAKER_USE_TIMER2);
                        } else {
                            spk.selectGate(PC_SPEAKER_USE_DIRECT);
                        }
                        spk.setGateState(PC_SPEAKER_GATE_DIRECT, (value >> 1) & 1 as u8);
                        if (value & 0x40 != 0) && (ref_mut.portB & 0x40) == 0 {
                            machine.set_scancode(0xAA);
                        }
                        ref_mut.portB = (value & 0xEF) | (ref_mut.portB & 0x10);
                    }
                    _ => {}
                }
            },
        ))
    }
}

impl TimerCallee for I8255 {
    fn tick(&mut self, _: &mut MACHINE_t, _: TimerCalleeId) -> Option<TimerRequest> {
        //simulate DRAM refresh toggle, many BIOSes require this...
        self.0.borrow_mut().portB ^= 0x10;
        None
    }
}

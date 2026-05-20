#![allow(non_snake_case)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::cpu::{
    ports::{PortsCalleeId, PortsPair},
    types::CPU_t,
};

const NUM_PORTS: usize = 2;

#[derive(Debug, Default, Copy, Clone)]
pub struct I8259_t {
    imr: u8,
    irr: u8,
    isr: u8,
    icwstep: u8,
    icw: [u8; 5usize],
    ocw: [u8; 5usize],
    intoffset: u8,
    readmode: u8,
}

#[derive(Clone)]
pub struct I8259(Rc<RefCell<I8259_t>>);
impl I8259 {
    pub fn new() -> I8259 {
        I8259(Rc::new(RefCell::new(I8259_t::default())))
    }

    pub fn init(&mut self, cpu: *mut CPU_t) {
        unsafe {
            let cloned = self.clone();
            let mut ref_mut = cloned.0.borrow_mut();
            ref_mut.intoffset = 8;

            let start: u16 = 0x20;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::I8259Read);
            let write8_pair: PortsPair = (range, PortsCalleeId::I8259Write);
            (*cpu).reqister_ranges(read8_pair, None, Some(write8_pair), None);
        }
    }

    pub fn nextintr(&mut self) -> u8 {
        let mut ref_mut = self.0.borrow_mut();
        //AND request register with inverted mask register
        let tmpirr: u8 = ref_mut.irr & (!ref_mut.imr);
        for i in 0usize..8 {
            if ((tmpirr >> i) & 1) != 0 {
                ref_mut.irr &= !(1 << i);
                ref_mut.isr |= 1 << i;
                return ref_mut.icw[2] + i as u8;
            }
        }
        0
    }

    pub fn doirq(&mut self, irqnum: u8) {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.irr |= (1 << irqnum) & (!ref_mut.imr);
    }

    pub fn irr(&self) -> u8 {
        self.0.borrow().irr
    }

    pub fn imr(&self) -> u8 {
        self.0.borrow().imr
    }

    pub fn write(&mut self, portnum: u16, value: u8) {
        let mut ref_mut = self.0.borrow_mut();
        if (portnum & 1) == 0 {
            if (value & 0x10) != 0 {
                //ICW1
                ref_mut.imr = 0x00;
                ref_mut.icw[1] = value;
                ref_mut.icwstep = 2;
                ref_mut.readmode = 0;
            } else if (value & 0x08) == 0 {
                //OCW2
                ref_mut.ocw[2] = value;
                match value & 0xE0 {
                    0x60 => {
                        //specific EOI
                        ref_mut.irr &= !(1 << (value & 0x03));
                        ref_mut.isr &= !(1 << (value & 0x03));
                    }
                    0x20 => {
                        //non-specific EOI
                        ref_mut.irr &= !ref_mut.isr;
                        ref_mut.isr = 0x00;
                    }
                    0x40 | _ => {} //other
                }
            } else {
                //OCW3
                ref_mut.ocw[3] = value;
                if value & 0x02 != 0 {
                    ref_mut.readmode = value & 1;
                }
            }
            return;
        }
        match ref_mut.icwstep {
            2 => {
                //ICW2
                ref_mut.icw[2] = value;
                ref_mut.intoffset = value & 0xF8;
                if ref_mut.icw[1] & 0x02 != 0 {
                    ref_mut.icwstep = 4;
                } else {
                    ref_mut.icwstep = 3;
                }
            }
            3 => {
                //ICW3
                ref_mut.icw[3] = value;
                if ref_mut.icw[1] & 0x01 != 0 {
                    ref_mut.icwstep = 4;
                } else {
                    ref_mut.icwstep = 5; //done with ICWs
                }
            }
            4 => {
                //ICW4
                ref_mut.icw[4] = value;
                ref_mut.icwstep = 5; //done with ICWs
            }
            5 => {
                //just set IMR value now
                ref_mut.imr = value;
            }
            _ => {}
        }
    }

    pub fn read(&mut self, portnum: u16) -> u8 {
        let ref_mut = self.0.borrow_mut();
        if (portnum & 1) == 0 {
            if ref_mut.readmode == 0 {
                return ref_mut.irr;
            } else {
                return ref_mut.isr;
            }
        }
        ref_mut.imr
    }
}

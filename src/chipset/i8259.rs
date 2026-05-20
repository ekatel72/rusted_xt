#![allow(non_snake_case)]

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
pub struct I8259(I8259_t);
impl I8259 {
    pub fn new() -> I8259 {
        I8259(I8259_t::default())
    }

    pub fn init(&mut self, cpu: *mut CPU_t) {
        unsafe {
            self.0.intoffset = 8;

            let start: u16 = 0x20;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::I8259Read);
            let write8_pair: PortsPair = (range, PortsCalleeId::I8259Write);
            (*cpu).reqister_ranges(read8_pair, Some(write8_pair));
        }
    }

    pub fn nextintr(&mut self) -> u8 {
        //AND request register with inverted mask register
        let tmpirr: u8 = self.0.irr & (!self.0.imr);
        for i in 0usize..8 {
            if ((tmpirr >> i) & 1) != 0 {
                self.0.irr &= !(1 << i);
                self.0.isr |= 1 << i;
                return self.0.icw[2] + i as u8;
            }
        }
        0
    }

    pub fn doirq(&mut self, irqnum: u8) {
        self.0.irr |= (1 << irqnum) & (!self.0.imr);
    }

    pub fn irr(&self) -> u8 {
        self.0.irr
    }

    pub fn imr(&self) -> u8 {
        self.0.imr
    }

    pub fn write(&mut self, portnum: u16, value: u8) {
        if (portnum & 1) == 0 {
            if (value & 0x10) != 0 {
                //ICW1
                self.0.imr = 0x00;
                self.0.icw[1] = value;
                self.0.icwstep = 2;
                self.0.readmode = 0;
            } else if (value & 0x08) == 0 {
                //OCW2
                self.0.ocw[2] = value;
                match value & 0xE0 {
                    0x60 => {
                        //specific EOI
                        self.0.irr &= !(1 << (value & 0x03));
                        self.0.isr &= !(1 << (value & 0x03));
                    }
                    0x20 => {
                        //non-specific EOI
                        self.0.irr &= !self.0.isr;
                        self.0.isr = 0x00;
                    }
                    0x40 | _ => {} //other
                }
            } else {
                //OCW3
                self.0.ocw[3] = value;
                if value & 0x02 != 0 {
                    self.0.readmode = value & 1;
                }
            }
            return;
        }
        match self.0.icwstep {
            2 => {
                //ICW2
                self.0.icw[2] = value;
                self.0.intoffset = value & 0xF8;
                if self.0.icw[1] & 0x02 != 0 {
                    self.0.icwstep = 4;
                } else {
                    self.0.icwstep = 3;
                }
            }
            3 => {
                //ICW3
                self.0.icw[3] = value;
                if self.0.icw[1] & 0x01 != 0 {
                    self.0.icwstep = 4;
                } else {
                    self.0.icwstep = 5; //done with ICWs
                }
            }
            4 => {
                //ICW4
                self.0.icw[4] = value;
                self.0.icwstep = 5; //done with ICWs
            }
            5 => {
                //just set IMR value now
                self.0.imr = value;
            }
            _ => {}
        }
    }

    pub fn read(&self, portnum: u16) -> u8 {
        if (portnum & 1) == 0 {
            if self.0.readmode == 0 {
                return self.0.irr;
            } else {
                return self.0.isr;
            }
        }
        self.0.imr
    }
}

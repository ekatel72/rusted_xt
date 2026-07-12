#[cfg(debug_assertions)]
use crate::cpu_logger::Pic8259State;
use crate::machine::{PortsCalleeId, PortsPair};

const NUM_PORTS: usize = 2;

#[derive(Debug, Default)]
pub struct Pic8259A {
    imr: u8,
    irr: u8,
    isr: u8,
    icwstep: u8,
    icw: [u8; 5usize],
    ocw: [u8; 5usize],
    intoffset: u8,
    readmode: u8,
}

impl Pic8259A {
    pub fn new() -> Pic8259A {
        Pic8259A::default()
    }

    pub fn port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = 0x20;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::Pic8259Read);
        let write8_pair: PortsPair = (range, PortsCalleeId::Pic8259Write);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self) {
        self.intoffset = 8;
    }

    pub fn nextintr(&mut self) -> u8 {
        //AND request register with inverted mask register
        let tmpirr: u8 = self.irr & (!self.imr);
        for i in 0usize..8 {
            if ((tmpirr >> i) & 1) != 0 {
                self.irr &= !(1 << i);
                self.isr |= 1 << i;
                return self.icw[2] + i as u8;
            }
        }
        0
    }

    pub fn doirq(&mut self, irqnum: u8) {
        self.irr |= (1 << irqnum) & (!self.imr);
    }

   pub fn clear_irq(&mut self, irqnum: u8) {
        self.irr &= !(1 << irqnum);
    }

    pub fn irr(&self) -> u8 {
        self.irr
    }

    pub fn imr(&self) -> u8 {
        self.imr
    }
    
    pub fn write(&mut self, portnum: u16, value: u8) {
        if (portnum & 1) == 0 {
            if (value & 0x10) != 0 {
                //ICW1
                self.imr = 0x00;
                self.icw[1] = value;
                self.icwstep = 2;
                self.readmode = 0;
            } else if (value & 0x08) == 0 {
                //OCW2
                self.ocw[2] = value;
                match value & 0xE0 {
                    0x60 => {
                        //specific EOI
                        self.irr &= !(1 << (value & 0x03));
                        self.isr &= !(1 << (value & 0x03));
                    }
                    0x20 => {
                        //non-specific EOI
                        self.irr &= !self.isr;
                        self.isr = 0x00;
                    }
                    0x40 | _ => {} //other
                }
            } else {
                //OCW3
                self.ocw[3] = value;
                if value & 0x02 != 0 {
                    self.readmode = value & 1;
                }
            }
            return;
        }
        match self.icwstep {
            2 => {
                //ICW2
                self.icw[2] = value;
                self.intoffset = value & 0xF8;
                if self.icw[1] & 0x02 != 0 {
                    self.icwstep = 4;
                } else {
                    self.icwstep = 3;
                }
            }
            3 => {
                //ICW3
                self.icw[3] = value;
                if self.icw[1] & 0x01 != 0 {
                    self.icwstep = 4;
                } else {
                    self.icwstep = 5; //done with ICWs
                }
            }
            4 => {
                //ICW4
                self.icw[4] = value;
                self.icwstep = 5; //done with ICWs
            }
            5 => {
                //just set IMR value now
                self.imr = value;
            }
            _ => {}
        }
    }

    pub fn read(&self, portnum: u16) -> u8 {
        if (portnum & 1) == 0 {
            if self.readmode == 0 {
                return self.irr;
            } else {
                return self.isr;
            }
        }
        self.imr
    }

    #[cfg(debug_assertions)]
    pub fn set_state(&self, pic_state: &mut Pic8259State) {
        pic_state.imr = self.imr;
        pic_state.irr = self.irr;
        pic_state.isr = self.isr;
        pic_state.icw_step = self.icwstep;
        pic_state.int_offset = self.intoffset;
        pic_state.readmode = self.readmode;
        for i in 0..5 {
            pic_state.icw[i] = self.icw[i];
            pic_state.ocw[i] = self.ocw[i];
        }
    }
}

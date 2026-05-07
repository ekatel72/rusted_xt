#![allow(non_snake_case)]

use std::collections::VecDeque;
use std::ptr::write_bytes;

use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};

const NUM_PORTS: usize = 2;

#[derive(Debug, Default, Copy, Clone)]
pub struct I8259_t {
    pub imr: u8,
    pub irr: u8,
    pub isr: u8,
    pub icwstep: u8,
    pub icw: [u8; 5usize],
    pub ocw: [u8; 5usize],
    pub intoffset: u8,
    pub readmode: u8,
}

impl I8259_t {
    pub fn new() -> I8259_t {
        I8259_t::default()
    }

    pub fn init(i8259: *mut I8259_t) {
        unsafe {
            write_bytes(i8259, 0, 1);
            (*i8259).intoffset = 8;
            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(Self::read(i8259)));
                read_ws.push_back(None);
                write_bs.push_back(Some(Self::write(i8259)));
                write_ws.push_back(None);
            }
            ports_cbRegister(0x20, read_bs, read_ws, write_bs, write_ws);
        }
    }

    pub fn nextintr(i8259: *mut I8259_t) -> u8 {
        unsafe {
            //AND request register with inverted mask register
            let tmpirr: u8 = (*i8259).irr & (!(*i8259).imr);
            for i in 0usize..8 {
                if ((tmpirr >> i) & 1) != 0 {
                    (*i8259).irr &= !(1 << i);
                    (*i8259).isr |= 1 << i;
                    return (*i8259).icw[2] + i as u8;
                }
            }
            return 0;
        }
    }

    pub fn doirq(i8259: *mut I8259_t, irqnum: u8) {
        unsafe {
            (*i8259).irr |= (1 << irqnum) & (!(*i8259).imr);
        }
    }

    fn write(i8259: *mut I8259_t) -> WriteB {
        Box::new(move |portnum, value| unsafe {
            if (portnum & 1) == 0 {
                if (value & 0x10) != 0 {
                    //ICW1
                    (*i8259).imr = 0x00;
                    (*i8259).icw[1] = value;
                    (*i8259).icwstep = 2;
                    (*i8259).readmode = 0;
                } else if (value & 0x08) == 0 {
                    //OCW2
                    (*i8259).ocw[2] = value;
                    match value & 0xE0 {
                        0x60 => {
                            //specific EOI
                            (*i8259).irr &= !(1 << (value & 0x03));
                            (*i8259).isr &= !(1 << (value & 0x03));
                        }
                        0x20 => {
                            //non-specific EOI
                            (*i8259).irr &= !(*i8259).isr;
                            (*i8259).isr = 0x00;
                        }
                        0x40 | _ => {} //other
                    }
                } else {
                    //OCW3
                    (*i8259).ocw[3] = value;
                    if value & 0x02 != 0 {
                        (*i8259).readmode = value & 1;
                    }
                }
                return;
            }
            match (*i8259).icwstep {
                2 => {
                    //ICW2
                    (*i8259).icw[2] = value;
                    (*i8259).intoffset = value & 0xF8;
                    if (*i8259).icw[1] & 0x02 != 0 {
                        (*i8259).icwstep = 4;
                    } else {
                        (*i8259).icwstep = 3;
                    }
                }
                3 => {
                    //ICW3
                    (*i8259).icw[3] = value;
                    if (*i8259).icw[1] & 0x01 != 0 {
                        (*i8259).icwstep = 4;
                    } else {
                        (*i8259).icwstep = 5; //done with ICWs
                    }
                }
                4 => {
                    //ICW4
                    (*i8259).icw[4] = value;
                    (*i8259).icwstep = 5; //done with ICWs
                }
                5 => {
                    //just set IMR value now
                    (*i8259).imr = value;
                }
                _ => {}
            }
        })
    }

    fn read(i8259: *mut I8259_t) -> ReadB {
        Box::new(move |portnum| unsafe {
            if (portnum & 1) == 0 {
                if (*i8259).readmode == 0 {
                    return (*i8259).irr;
                } else {
                    return (*i8259).isr;
                }
            }
            (*i8259).imr
        })
    }

}

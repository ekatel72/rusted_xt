#![allow(non_snake_case)]

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::{
    cpu::types::CPU_t,
    machine::MACHINE_t,
    types::{ReadB, WriteB},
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
unsafe impl Send for I8259 {}
impl I8259 {
    pub fn new() -> I8259 {
        I8259(Rc::new(RefCell::new(I8259_t::default())))
    }

    pub fn init(&mut self, cpu: *mut CPU_t) {
        unsafe {
            let cloned = self.clone();
            let mut ref_mut = cloned.0.borrow_mut();
            ref_mut.intoffset = 8;
            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.read()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.write()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x20, read_bs, read_ws, write_bs, write_ws);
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

    fn write(&mut self) -> WriteB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, portnum, value| {
            let mut ref_mut = cloned.0.borrow_mut();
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
        }))
    }

    fn read(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, portnum| {
            let ref_mut = cloned.0.borrow_mut();
            if (portnum & 1) == 0 {
                if ref_mut.readmode == 0 {
                    return ref_mut.irr;
                } else {
                    return ref_mut.isr;
                }
            }
            ref_mut.imr
        }))
    }
}

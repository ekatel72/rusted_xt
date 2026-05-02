#![allow(non_snake_case)]

use core::ffi::c_void;
use std::ptr::{null_mut, write_bytes};

use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8259_t {
    pub imr: u8,
    pub irr: u8,
    pub isr: u8,
    pub icwstep: u8,
    pub icw: [u8; 5usize],
    pub ocw: [u8; 5usize],
    pub intoffset: u8,
    pub priority: u8,
    pub autoeoi: u8,
    pub readmode: u8,
    pub vector: u8,
    pub lastintr: u8,
    pub enabled: u8,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_write(i8259: *mut c_void, portnum: u32, value: u8) {
    unsafe {
        let i8259 = i8259 as *mut I8259_t;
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
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_read(i8259: *mut c_void, portnum: u32) -> u8 {
    unsafe {
        let i8259 = i8259 as *mut I8259_t;
        if (portnum & 1) == 0 {
            if (*i8259).readmode == 0 {
                return (*i8259).irr;
            } else {
                return (*i8259).isr;
            }
        }
        return (*i8259).imr;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_nextintr(i8259: *mut I8259_t) -> u8 {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_doirq(i8259: *mut I8259_t, irqnum: u8) {
    unsafe {
        (*i8259).irr |= (1 << irqnum) & (!(*i8259).imr);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_init(i8259: *mut I8259_t) {
    unsafe {
        write_bytes(i8259, 0, 1);
        (*i8259).intoffset = 8;
        ports_cbRegister(
            0x20,
            2,
            i8259_read as *mut ReadB,
            null_mut(),
            i8259_write as *mut WriteB,
            null_mut(),
            i8259 as *mut c_void,
        );
    }
}

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::ffi::c_void;
use std::ptr::{null_mut, write_bytes};

use crate::memory::{cpu_read, cpu_write};
use crate::ports::ports_cbRegister;
use crate::types::{CPU_t, ReadB, WriteB};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8237_s__bindgen_ty_1 {
    pub page: u32,
    pub addr: u32,
    pub reloadaddr: u32,
    pub addrinc: u32,
    pub count: u16,
    pub reloadcount: u16,
    pub autoinit: u8,
    pub mode: u8,
    pub enable: u8,
    pub masked: u8,
    pub dreq: u8,
    pub terminal: u8,
    pub operation: u8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8237_s {
    pub chan: [I8237_s__bindgen_ty_1; 4usize],
    pub flipflop: u8,
    pub tempreg: u8,
    pub memtomem: u8,
    pub cpu: *mut CPU_t,
}
pub type I8237_t = I8237_s;

fn i8237_reset(i8237: *mut I8237_t) {
    unsafe {
        write_bytes(i8237, 0, 1);
        (*i8237).chan[0].masked = 1;
        (*i8237).chan[1].masked = 1;
        (*i8237).chan[2].masked = 1;
        (*i8237).chan[3].masked = 1;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn i8237_readpage(i8237: *mut c_void, addr: u32) -> u8 {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let ch = match addr & 0x0F {
            0x07 => 0,
            0x03 => 1,
            0x01 => 2,
            0x02 => 3,
            _ => return 0xFF,
        };
        return ((*i8237).chan[ch].page >> 16) as u8;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn i8237_writepage(i8237: *mut c_void, addr: u32, value: u8) {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let ch: usize = match addr & 0x0F {
            0x07 => 0,
            0x03 => 1,
            0x01 => 2,
            0x02 => 3,
            _ => {
                return;
            }
        };
        (*i8237).chan[ch].page = (value as u32) << 16;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_writeport(i8237: *mut c_void, addr: u32, value: u8) {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let addr = addr & 0x0F;
        match addr {
            0..=7 => {
                let ch = ((addr >> 1) & 3) as usize;
                if addr & 0x01 != 0 {
                    //write terminal count
                    if (*i8237).flipflop != 0 {
                        (*i8237).chan[ch].count =
                            ((*i8237).chan[ch].count & 0x00FF) | (value as u16) << 8;
                    } else {
                        (*i8237).chan[ch].count = ((*i8237).chan[ch].count & 0xFF00) | value as u16;
                    }
                    (*i8237).chan[ch].reloadcount = (*i8237).chan[ch].count;
                } else {
                    if (*i8237).flipflop != 0 {
                        (*i8237).chan[ch].addr =
                            ((*i8237).chan[ch].addr & 0x00FF) | (value as u32) << 8;
                    } else {
                        (*i8237).chan[ch].addr = ((*i8237).chan[ch].addr & 0xFF00) | value as u32;
                    }
                    (*i8237).chan[ch].reloadaddr = (*i8237).chan[ch].addr;
                }
                (*i8237).flipflop ^= 1;
            }
            0x08 => {
                //DMA channel 0-3 command register
                (*i8237).memtomem = value & 1;
            }
            0x09 => {
                //DMA request register
                (*i8237).chan[(value & 3) as usize].dreq = (value >> 2) & 1;
            }
            0x0A => {
                //DMA channel 0-3 mask register
                (*i8237).chan[(value & 3) as usize].masked = (value >> 2) & 1;
            }
            0x0B => {
                //DMA channel 0-3 mode register
                let idx = (value & 3) as usize;
                (*i8237).chan[idx].operation = (value >> 2) & 3;
                (*i8237).chan[idx].mode = (value >> 6) & 3;
                (*i8237).chan[idx].autoinit = (value >> 4) & 1;
                (*i8237).chan[idx].addrinc = if value & 0x20 != 0 {
                    0xFFFFFFFF
                } else {
                    0x00000001
                };
            }
            0x0C => {
                //clear byte pointer flip flop
                (*i8237).flipflop = 0;
            }
            0x0D => {
                //DMA master clear
                i8237_reset(i8237);
            }
            0x0F => {
                //DMA write mask register
                (*i8237).chan[0].masked = value & 1;
                (*i8237).chan[1].masked = (value >> 1) & 1;
                (*i8237).chan[2].masked = (value >> 2) & 1;
                (*i8237).chan[3].masked = (value >> 3) & 1;
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_readport(i8237: *mut c_void, addr: u32) -> u8 {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let mut ret: u8 = 0xFF;

        let addr = addr & 0x0F;
        match addr {
            0..=7 => {
                let ch = ((addr >> 1) & 3) as usize;
                ret = if addr & 1 != 0 {
                    //count
                    if (*i8237).flipflop != 0 {
                        ((*i8237).chan[ch].count >> 8) as u8
                    } else {
                        (*i8237).chan[ch].count as u8
                    }
                } else {
                    //address
                    if (*i8237).flipflop != 0 {
                        ((*i8237).chan[ch].addr >> 8) as u8
                    } else {
                        (*i8237).chan[ch].addr as u8
                    }
                };
                (*i8237).flipflop ^= 1;
            }
            0x08 => {
                //status register
                ret = 0x0F;
            }
            _ => {}
        }
        return ret;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_read(i8237: *mut I8237_t, ch: u8) -> u8 {
    unsafe {
        let ch = ch as usize;
        //assert!(ch < (*i8237).chan.len());
        if ch >= (*i8237).chan.len() {
            return 0xFF;
        }

        let ret = cpu_read(
            (*i8237).cpu,
            (*i8237).chan[ch].page + (*i8237).chan[ch].addr,
        );
        (*i8237).chan[ch].addr += (*i8237).chan[ch].addrinc;
        (*i8237).chan[ch].count = (*i8237).chan[ch].count.wrapping_sub(1);
        if (*i8237).chan[ch].count == 0xFFFF {
            if (*i8237).chan[ch].autoinit != 0 {
                (*i8237).chan[ch].count = (*i8237).chan[ch].reloadcount;
                (*i8237).chan[ch].addr = (*i8237).chan[ch].reloadaddr;
            } else {
                (*i8237).chan[ch].terminal = 1;
            }
        }
        return ret;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_write(i8237: *mut I8237_t, ch: u8, value: u8) {
    unsafe {
        let ch = ch as usize;
        //assert!(ch < (*i8237).chan.len());
        if ch >= (*i8237).chan.len() {
            return;
        }

        cpu_write(
            (*i8237).cpu,
            (*i8237).chan[ch].page + (*i8237).chan[ch].addr,
            value,
        );
        (*i8237).chan[ch].addr += (*i8237).chan[ch].addrinc;
        (*i8237).chan[ch].count -= 1;
        if (*i8237).chan[ch].count == 0xFFFF {
            if (*i8237).chan[ch].autoinit != 0 {
                (*i8237).chan[ch].count = (*i8237).chan[ch].reloadcount;
                (*i8237).chan[ch].addr = (*i8237).chan[ch].reloadaddr;
            } else {
                (*i8237).chan[ch].terminal = 1;
            }
        } else {
            (*i8237).chan[ch].terminal = 1;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_init(i8237: *mut I8237_t, _: *mut CPU_t) {
    unsafe {
        i8237_reset(i8237);

        ports_cbRegister(
            0x00,
            16,
            i8237_readport as *mut ReadB,
            null_mut(),
            i8237_writeport as *mut WriteB,
            null_mut(),
            i8237 as *mut c_void,
        );
        ports_cbRegister(
            0x80,
            16,
            i8237_readpage as *mut ReadB,
            null_mut(),
            i8237_writepage as *mut WriteB,
            null_mut(),
            i8237 as *mut c_void,
        );
    }
}

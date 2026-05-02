#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::ffi::{c_uchar, c_uint, c_ushort, c_void};
use std::ptr::{null_mut, write_bytes};

use crate::ports::ports_cbRegister;
use crate::types::{CPU_t, ReadB, WriteB, cpu_read, cpu_write};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8237_s__bindgen_ty_1 {
    pub page: c_uint,
    pub addr: c_uint,
    pub reloadaddr: c_uint,
    pub addrinc: c_uint,
    pub count: c_ushort,
    pub reloadcount: c_ushort,
    pub autoinit: c_uchar,
    pub mode: c_uchar,
    pub enable: c_uchar,
    pub masked: c_uchar,
    pub dreq: c_uchar,
    pub terminal: c_uchar,
    pub operation: c_uchar,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8237_s {
    pub chan: [I8237_s__bindgen_ty_1; 4usize],
    pub flipflop: c_uchar,
    pub tempreg: c_uchar,
    pub memtomem: c_uchar,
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
unsafe extern "C" fn i8237_readpage(i8237: *mut c_void, addr: c_uint) -> c_uchar {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let ch = match addr & 0x0F {
            0x07 => 0,
            0x03 => 1,
            0x01 => 2,
            0x02 => 3,
            _ => return 0xFF,
        };
        return ((*i8237).chan[ch].page >> 16) as c_uchar;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn i8237_writepage(i8237: *mut c_void, addr: c_uint, value: c_uchar) {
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
        (*i8237).chan[ch].page = (value as c_uint) << 16;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8237_writeport(i8237: *mut c_void, addr: c_uint, value: c_uchar) {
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
                            ((*i8237).chan[ch].count & 0x00FF) | (value as c_ushort) << 8;
                    } else {
                        (*i8237).chan[ch].count =
                            ((*i8237).chan[ch].count & 0xFF00) | value as c_ushort;
                    }
                    (*i8237).chan[ch].reloadcount = (*i8237).chan[ch].count;
                } else {
                    if (*i8237).flipflop != 0 {
                        (*i8237).chan[ch].addr =
                            ((*i8237).chan[ch].addr & 0x00FF) | (value as c_uint) << 8;
                    } else {
                        (*i8237).chan[ch].addr =
                            ((*i8237).chan[ch].addr & 0xFF00) | value as c_uint;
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
pub unsafe extern "C" fn i8237_readport(i8237: *mut c_void, addr: c_uint) -> c_uchar {
    unsafe {
        let i8237 = i8237 as *mut I8237_t;
        let mut ret: c_uchar = 0xFF;

        let addr = addr & 0x0F;
        match addr {
            0..=7 => {
                let ch = ((addr >> 1) & 3) as usize;
                ret = if addr & 1 != 0 {
                    //count
                    if (*i8237).flipflop != 0 {
                        ((*i8237).chan[ch].count >> 8) as c_uchar
                    } else {
                        (*i8237).chan[ch].count as c_uchar
                    }
                } else {
                    //address
                    if (*i8237).flipflop != 0 {
                        ((*i8237).chan[ch].addr >> 8) as c_uchar
                    } else {
                        (*i8237).chan[ch].addr as c_uchar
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
pub unsafe extern "C" fn i8237_read(i8237: *mut I8237_t, ch: c_uchar) -> c_uchar {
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
pub unsafe extern "C" fn i8237_write(i8237: *mut I8237_t, ch: c_uchar, value: c_uchar) {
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

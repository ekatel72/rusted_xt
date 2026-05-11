#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::cpu::types::CPU_t;
use crate::types::{ReadB, WriteB};
use core::option::Option;
use core::ptr::null_mut;

pub const MEMORY_RANGE: usize = 0x100000;
pub const MEMORY_MASK: u32 = 0x0FFFFF;

pub static mut memory_mapRead: [*mut u8; MEMORY_RANGE] = [null_mut(); MEMORY_RANGE];
pub static mut memory_mapWrite: [*mut u8; MEMORY_RANGE] = [null_mut(); MEMORY_RANGE];
static mut memory_mapReadCallback: Option<ReadB> = None;
static mut memory_mapWriteCallback: Option<WriteB> = None;

pub fn cpu_write(_: *mut CPU_t, addr32: u32, value: u8) {
    unsafe {
        let addr32 = (addr32 & MEMORY_MASK) as usize;

        if memory_mapWrite[addr32] != null_mut() {
            *(memory_mapWrite[addr32]) = value;
        } else if let Some(cb) = memory_mapWriteCallback.as_mut() {
            cb.borrow_mut()(addr32 as u32, value);
        }
    }
}

pub fn cpu_read(_: *mut CPU_t, addr32: u32) -> u8 {
    unsafe {
        let addr32 = addr32 & MEMORY_MASK;

        if memory_mapRead[addr32 as usize] != null_mut() {
            let v = *memory_mapRead[addr32 as usize];
            return v;
        }
        if let Some(cb) = memory_mapReadCallback.as_mut() {
            return cb.borrow_mut()(addr32);
        }
        0xFF
    }
}

pub fn memory_mapRegister(start: u32, len: u32, readb: *mut u8, writeb: *mut u8) {
    unsafe {
        for i in 0..len {
            if (start + i) >= MEMORY_RANGE as u32 {
                break;
            }
            memory_mapRead[(start + i) as usize] = if readb.is_null() {
                null_mut()
            } else {
                readb.offset(i as isize)
            };
            memory_mapWrite[(start + i) as usize] = if writeb.is_null() {
                null_mut()
            } else {
                writeb.offset(i as isize)
            };
        }
    }
}

pub fn memory_mapCallbackRegister(readb: ReadB, writeb: WriteB) {
    // start:0xA0000, count:0x20000
    unsafe {
        memory_mapReadCallback = Some(readb);
        memory_mapWriteCallback = Some(writeb);
    }
}

pub fn memory_init() {
    unsafe {
        for i in 0..MEMORY_RANGE {
            memory_mapRead[i] = null_mut();
            memory_mapWrite[i] = null_mut();
        }
        memory_mapReadCallback = None;
        memory_mapWriteCallback = None;
    }
}

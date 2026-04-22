#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{CPU_t, ReadB, WriteB};
use core::ffi::{c_int, c_uchar, c_uint, c_void};
use core::mem::transmute;
use core::option::Option;
use core::ptr::null_mut;

pub const MEMORY_RANGE: usize = 1048576;
pub const MEMORY_MASK: c_uint = 1048575;

#[unsafe(no_mangle)]
pub static mut memory_mapRead: [*mut c_uchar; MEMORY_RANGE] = [null_mut(); MEMORY_RANGE];
#[unsafe(no_mangle)]
pub static mut memory_mapWrite: [*mut c_uchar; MEMORY_RANGE] = [null_mut(); MEMORY_RANGE];
#[unsafe(no_mangle)]
pub static mut memory_udata: [*mut c_void; MEMORY_RANGE] = [null_mut(); MEMORY_RANGE];
static mut memory_mapReadCallback: Option<ReadB> = None;
static mut memory_mapWriteCallback: Option<WriteB> = None;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpu_write(_: *mut CPU_t, addr32: c_uint, value: c_uchar) {
    unsafe {
        let addr32 = (addr32 & MEMORY_MASK) as usize;

        if memory_mapWrite[addr32] != null_mut() {
            *(memory_mapWrite[addr32]) = value;
        } else if let Some(cb) = memory_mapWriteCallback {
            cb(memory_udata[addr32], addr32 as c_uint, value);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cpu_read(_: *mut CPU_t, addr32: c_uint) -> c_uchar {
    unsafe {
        let addr32 = addr32 & MEMORY_MASK;

        if memory_mapRead[addr32 as usize] != null_mut() {
            let v = *memory_mapRead[addr32 as usize];
            return v;
        }
        if let Some(cb) = memory_mapReadCallback {
            let ud = memory_udata[addr32 as usize];
            return cb(ud, addr32);
        }
        return 0xFF;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memory_mapRegister(
    start: c_uint,
    len: c_uint,
    readb: *mut c_uchar,
    writeb: *mut c_uchar,
) {
    unsafe {
        for i in 0..len {
            if (start + i) >= MEMORY_RANGE as c_uint {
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memory_mapCallbackRegister(
    start: c_uint,
    count: c_uint,
    readb: *mut ReadB,
    writeb: *mut WriteB,
    udata: *mut c_void,
) {
    unsafe {
        for i in 0..count {
            if (start + i) >= MEMORY_RANGE as c_uint {
                break;
            }
            memory_udata[(start + i) as usize] = udata;
        }
        memory_mapReadCallback = transmute(readb);
        memory_mapWriteCallback = transmute(writeb);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memory_init() -> c_int {
    unsafe {
        for i in 0..MEMORY_RANGE {
            memory_mapRead[i] = null_mut();
            memory_mapWrite[i] = null_mut();
            memory_udata[i] = null_mut();
        }
        memory_mapReadCallback = None;
        memory_mapWriteCallback = None;
        0
    }
}

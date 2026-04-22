#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{CPU_t, ReadB, ReadW, WriteB, WriteW};
use core::ffi::{c_uchar, c_uint, c_ushort, c_void};
use core::mem::transmute;
use core::ptr::null_mut;

const PORTS_COUNT: usize = 4096;

static mut ports_cbReadB: [Option<ReadB>; PORTS_COUNT] = [None; PORTS_COUNT];
static mut ports_cbReadW: [Option<ReadW>; PORTS_COUNT] = [None; PORTS_COUNT];
static mut ports_cbWriteB: [Option<WriteB>; PORTS_COUNT] = [None; PORTS_COUNT];
static mut ports_cbWriteW: [Option<WriteW>; PORTS_COUNT] = [None; PORTS_COUNT];

#[unsafe(no_mangle)]
pub static mut ports_udata: [*mut c_void; PORTS_COUNT] = [null_mut(); PORTS_COUNT];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn port_write(_: *mut CPU_t, portnum: c_ushort, value: c_uchar) {
    unsafe {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = ports_cbWriteB[portnum] {
            cb(ports_udata[portnum], portnum as c_uint, value);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn port_writew(cpu: *mut CPU_t, portnum: c_ushort, value: c_ushort) {
    unsafe {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = ports_cbWriteW[portnum as usize] {
            cb(ports_udata[portnum as usize], portnum as c_uint, value);
            return;
        }
        port_write(cpu, portnum, value as c_uchar);
        port_write(cpu, portnum + 1, (value >> 8) as c_uchar);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn port_read(_: *mut CPU_t, portnum: c_ushort) -> c_uchar {
    unsafe {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = ports_cbReadB[portnum] {
            return cb(ports_udata[portnum], portnum as c_uint);
        }
        return 0xFF;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn port_readw(cpu: *mut CPU_t, portnum: c_ushort) -> c_ushort {
    unsafe {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = ports_cbReadW[portnum as usize] {
            return cb(ports_udata[portnum as usize], portnum as c_uint);
        }
        let lo = port_read(cpu, portnum) as c_ushort;
        lo | ((port_read(cpu, portnum + 1) as c_ushort) << 8)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ports_cbRegister(
    start: c_uint,
    count: c_uint,
    readb: *mut ReadB,
    readw: *mut ReadW,
    writeb: *mut WriteB,
    writew: *mut WriteW,
    udata: *mut c_void,
) {
    unsafe {
        let start = start as usize;
        for i in 0..(count as usize) {
            if (start + i) >= PORTS_COUNT {
                break;
            }
            ports_cbReadB[start + i] = transmute(readb);
            ports_cbReadW[start + i] = transmute(readw);
            ports_cbWriteB[start + i] = transmute(writeb);
            ports_cbWriteW[start + i] = transmute(writew);
            ports_udata[start + i] = udata;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ports_init() {
    unsafe {
        for i in 0..PORTS_COUNT {
            ports_cbReadB[i] = None;
            ports_cbReadW[i] = None;
            ports_cbWriteB[i] = None;
            ports_cbWriteW[i] = None;
            ports_udata[i] = null_mut();
        }
    }
}

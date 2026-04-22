#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{ReadB, WriteB, localtime, time, time_t, tm};
use crate::ports::ports_cbRegister;
use core::ffi::{c_uchar, c_ushort, c_void};
use core::ptr::null_mut;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc_read(_: *mut c_void, addr: c_ushort) -> c_uchar {
    unsafe {
        let now: time_t = time(null_mut());
        let tdata: *mut tm = localtime(&now);

        let addr = addr & 0x1F;
        let ret = match addr {
            1 => 0,
            2 => (*tdata).tm_sec as u8,
            3 => (*tdata).tm_min as u8,
            4 => (*tdata).tm_hour as u8,
            5 => (*tdata).tm_wday as u8,
            6 => (*tdata).tm_mday as u8,
            7 => ((*tdata).tm_mon + 1) as u8, // tm_mon is 0-11, RTC expects 1-12
            9 => ((*tdata).tm_year % 100) as u8,
            _ => return 0xFF,
        };

        let rh: u8 = (ret / 10) % 10;
        let rl: u8 = ret % 10;
        (rh << 4) | rl
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc_write(_: *mut c_void, _: c_ushort, _: c_uchar) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc_init() {
    unsafe {
        ports_cbRegister(
            0x240,
            0x18,
            rtc_read as *mut ReadB,
            null_mut(),
            rtc_write as *mut WriteB,
            null_mut(),
            null_mut(),
        );
    }
}

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};
use chrono::{Datelike, Local, Timelike};
use core::ffi::{c_uchar, c_ushort, c_void};
use core::ptr::null_mut;

fn rtc_read(_: *mut c_void, addr: c_ushort) -> c_uchar {
    let td = Local::now();
    let addr = addr & 0x1F;
    let ret = match addr {
        1 => 0,
        2 => td.second(),
        3 => td.minute(),
        4 => td.hour(),
        5 => td.weekday() as u32,
        6 => td.day(),
        7 => td.month0(), // tm_mon is 0-11, RTC expects 1-12
        9 => td.year() as u32,
        _ => return 0xFF,
    };

    let rh: u8 = ((ret / 10) % 10) as u8;
    let rl: u8 = (ret % 10) as u8;
    (rh << 4) | rl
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

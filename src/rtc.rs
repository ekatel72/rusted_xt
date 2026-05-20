#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::cpu::{
    ports::{PortsCalleeId, PortsPair},
    types::CPU_t,
};
use chrono::{Datelike, Local, Timelike};

const NUM_PORTS: usize = 0x18;

pub fn rtc_read(portnum: u16) -> u8 {
    let td = Local::now();
    let addr = portnum & 0x1F;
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

pub fn rtc_init(cpu: *mut CPU_t) {
    unsafe {
        let start: u16 = 0x240;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range, PortsCalleeId::RtcRead);
        (*cpu).reqister_ranges(read8_pair, None);
    }
}

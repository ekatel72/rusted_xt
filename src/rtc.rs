#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::{
    cpu::types::CPU_t,
    machine::MACHINE_t,
    types::{ReadB, WriteB},
};
use chrono::{Datelike, Local, Timelike};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

const NUM_PORTS: usize = 0x18;

fn rtc_read() -> ReadB {
    Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr| {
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
    }))
}

pub fn rtc_write() -> WriteB {
    Rc::new(RefCell::new(|_: &mut MACHINE_t, _, _| {}))
}

pub fn rtc_init(cpu: *mut CPU_t) {
    unsafe {
        let mut read_bs = VecDeque::new();
        let mut read_ws = VecDeque::new();
        let mut write_bs = VecDeque::new();
        let mut write_ws = VecDeque::new();
        for _ in 0..NUM_PORTS {
            read_bs.push_back(Some(rtc_read()));
            read_ws.push_back(None);
            write_bs.push_back(Some(rtc_write()));
            write_ws.push_back(None);
        }
        (*cpu).register_ports_cbs(0x240, read_bs, read_ws, write_bs, write_ws);
    }
}

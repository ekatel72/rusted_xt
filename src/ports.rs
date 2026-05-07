#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::cpu::types::CPU_t;
use crate::types::{ReadB, ReadW, WriteB, WriteW};
use std::cmp::min;
use std::collections::VecDeque;

const PORTS_COUNT: usize = 4096;

static mut ports_cbReadB: [Option<ReadB>; PORTS_COUNT] = [const { None }; PORTS_COUNT];
static mut ports_cbReadW: [Option<ReadW>; PORTS_COUNT] = [const { None }; PORTS_COUNT];
static mut ports_cbWriteB: [Option<WriteB>; PORTS_COUNT] = [const { None }; PORTS_COUNT];
static mut ports_cbWriteW: [Option<WriteW>; PORTS_COUNT] = [const { None }; PORTS_COUNT];

pub fn port_write(_: *mut CPU_t, portnum: u16, value: u8) {
    unsafe {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = ports_cbWriteB[portnum].as_mut() {
            cb.as_mut()(portnum as u32, value);
        }
    }
}

pub fn port_writew(cpu: *mut CPU_t, portnum: u16, value: u16) {
    unsafe {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = ports_cbWriteW[portnum as usize].as_mut() {
            cb.as_mut()(portnum as u32, value);
            return;
        }
        port_write(cpu, portnum, value as u8);
        port_write(cpu, portnum + 1, (value >> 8) as u8);
    }
}

pub fn port_read(_: *mut CPU_t, portnum: u16) -> u8 {
    unsafe {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = ports_cbReadB[portnum].as_mut() {
            return cb.as_mut()(portnum as u32);
        }
        return 0xFF;
    }
}

pub fn port_readw(cpu: *mut CPU_t, portnum: u16) -> u16 {
    unsafe {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = ports_cbReadW[portnum as usize].as_mut() {
            return cb.as_mut()(portnum as u32);
        }
        let lo = port_read(cpu, portnum) as u16;
        lo | ((port_read(cpu, portnum + 1) as u16) << 8)
    }
}

pub fn ports_cbRegister(
    start: u32,
    mut readb: VecDeque<Option<ReadB>>,
    mut readw: VecDeque<Option<ReadW>>,
    mut writeb: VecDeque<Option<WriteB>>,
    mut writew: VecDeque<Option<WriteW>>,
) {
    unsafe {
        let start = start as usize;
        let count = readb.len();
        let end = min(start + count, PORTS_COUNT);
        for i in start..end {
            ports_cbReadB[i] = readb.pop_front().unwrap();
            ports_cbReadW[i] = readw.pop_front().unwrap();
            ports_cbWriteB[i] = writeb.pop_front().unwrap();
            ports_cbWriteW[i] = writew.pop_front().unwrap();
        }
    }
}

pub fn ports_init() {
    unsafe {
        for i in 0..PORTS_COUNT {
            ports_cbReadB[i] = None;
            ports_cbReadW[i] = None;
            ports_cbWriteB[i] = None;
            ports_cbWriteW[i] = None;
        }
    }
}

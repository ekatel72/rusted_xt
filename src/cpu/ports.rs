#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::MACHINE_t;
use crate::types::{ReadB, ReadW, WriteB, WriteW};
use std::cmp::min;
use std::collections::VecDeque;

const PORTS_COUNT: usize = 4096;

pub struct Ports {
    cbReadB: [Option<ReadB>; PORTS_COUNT],
    cbReadW: [Option<ReadW>; PORTS_COUNT],
    cbWriteB: [Option<WriteB>; PORTS_COUNT],
    cbWriteW: [Option<WriteW>; PORTS_COUNT],
}

impl Ports {
    pub fn new() -> Ports {
        Ports {
            cbReadB: [const { None }; PORTS_COUNT],
            cbReadW: [const { None }; PORTS_COUNT],
            cbWriteB: [const { None }; PORTS_COUNT],
            cbWriteW: [const { None }; PORTS_COUNT],
        }
    }

    pub fn register_callbacks(
        &mut self,
        start: u32,
        mut readb: VecDeque<Option<ReadB>>,
        mut readw: VecDeque<Option<ReadW>>,
        mut writeb: VecDeque<Option<WriteB>>,
        mut writew: VecDeque<Option<WriteW>>,
    ) {
        let start = start as usize;
        let count = readb.len();
        let end = min(start + count, PORTS_COUNT);
        for i in start..end {
            self.cbReadB[i] = readb.pop_front().unwrap();
            self.cbReadW[i] = readw.pop_front().unwrap();
            self.cbWriteB[i] = writeb.pop_front().unwrap();
            self.cbWriteW[i] = writew.pop_front().unwrap();
        }
    }

    pub fn write8(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u8) {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = self.cbWriteB[portnum].as_mut() {
            cb.borrow_mut()(machine, portnum as u32, value);
        }
    }

    pub fn write16(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u16) {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = self.cbWriteW[portnum as usize].as_mut() {
            cb.borrow_mut()(machine, portnum as u32, value);
            return;
        }
        self.write8(machine, portnum, value as u8);
        self.write8(machine, portnum + 1, (value >> 8) as u8);
    }

    pub fn read8(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u8 {
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = self.cbReadB[portnum].as_mut() {
            return cb.borrow_mut()(machine, portnum as u32);
        }
        0xFF
    }

    pub fn read16(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u16 {
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = self.cbReadW[portnum as usize].as_mut() {
            return cb.borrow_mut()(machine, portnum as u32);
        }
        let lo = self.read8(machine, portnum) as u16;
        lo | ((self.read8(machine, portnum + 1) as u16) << 8)
    }
}

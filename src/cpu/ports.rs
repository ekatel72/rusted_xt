#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use crate::machine::MACHINE_t;
use crate::types::{ReadB, ReadW, WriteB, WriteW};
use std::cmp::min;
use std::collections::VecDeque;
use std::ops::Range;

const PORTS_COUNT: usize = 4096;

#[derive(Clone)]
pub enum PortsCalleeId {
    I8237ReadPort,
    I8237ReadPage,
    I8237WritePort,
    I8237WritePage,
    I8253Read,
    I8253Write,
    I8255ReadPort,
    I8255WritePort,
    I8259Read,
    I8259Write,
    UartReadPort,
    UartWritePort,
}

pub type PortsPair = (Range<u16>, PortsCalleeId);
pub struct Ports {
    cbReadB: [Option<ReadB>; PORTS_COUNT],
    cbReadW: [Option<ReadW>; PORTS_COUNT],
    cbWriteB: [Option<WriteB>; PORTS_COUNT],
    cbWriteW: [Option<WriteW>; PORTS_COUNT],
    read8_ranges: Vec<PortsPair>,
    read16_ranges: Vec<PortsPair>,
    write8_ranges: Vec<PortsPair>,
    write16_ranges: Vec<PortsPair>,
}

impl Ports {
    pub fn new() -> Ports {
        Ports {
            cbReadB: [const { None }; PORTS_COUNT],
            cbReadW: [const { None }; PORTS_COUNT],
            cbWriteB: [const { None }; PORTS_COUNT],
            cbWriteW: [const { None }; PORTS_COUNT],
            read8_ranges: Vec::new(),
            read16_ranges: Vec::new(),
            write8_ranges: Vec::new(),
            write16_ranges: Vec::new(),
        }
    }

    pub fn reqister_ranges(
        &mut self,
        read8_pair: PortsPair,
        read16_pair: Option<PortsPair>,
        write8_pair: Option<PortsPair>,
        write16_pair: Option<PortsPair>,
    ) {
        self.read8_ranges.push(read8_pair);
        if let Some(pair) = read16_pair {
            self.read16_ranges.push(pair);
        }
        if let Some(pair) = write8_pair {
            self.write8_ranges.push(pair);
        }
        if let Some(pair) = write16_pair {
            self.write16_ranges.push(pair);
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
        if let Some(id) = self.callee_id_w8(portnum) {
            match id {
                PortsCalleeId::I8237WritePort => {
                    machine.i8237.writeport(portnum, value);
                    return;
                }
                PortsCalleeId::I8237WritePage => {
                    machine.i8237.writepage(portnum, value);
                    return;
                }
                PortsCalleeId::I8253Write => {
                    machine.i8253.write(portnum, value);
                    return;
                }
                PortsCalleeId::I8255WritePort => {
                    let mut i8255 = machine.i8255.clone();
                    i8255.writeport(machine, portnum, value);
                    return;
                }
                PortsCalleeId::I8259Write => {
                    machine.i8259.write(portnum, value);
                    return;
                }
                PortsCalleeId::UartWritePort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let mut uart = machine.UART[idx].clone();
                    uart.writeport(machine, portnum, value);
                    return;
                }
                _ => {}
            };
        }
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = self.cbWriteB[portnum].as_mut() {
            cb.borrow_mut()(machine, portnum as u32, value);
        }
    }

    pub fn write16(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u16) {
        if let Some(id) = self.callee_id_w16(portnum) {
            match id {
                _ => {}
            };
        }
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = self.cbWriteW[portnum as usize].as_mut() {
            cb.borrow_mut()(machine, portnum as u32, value);
            return;
        }
        self.write8(machine, portnum, value as u8);
        self.write8(machine, portnum + 1, (value >> 8) as u8);
    }

    pub fn read8(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u8 {
        if let Some(id) = self.callee_id_r8(portnum) {
            match id {
                PortsCalleeId::I8237ReadPort => return machine.i8237.readport(portnum),
                PortsCalleeId::I8237ReadPage => return machine.i8237.readpage(portnum),
                PortsCalleeId::I8253Read => return machine.i8253.read(portnum),
                PortsCalleeId::I8255ReadPort => {
                    let mut i8255 = machine.i8255.clone();
                    return i8255.readport(machine, portnum);
                }
                PortsCalleeId::I8259Read => return machine.i8259.read(portnum),
                PortsCalleeId::UartReadPort => {
                    let idx: usize = if portnum == 0x3F8 { 0 } else { 1 };
                    let mut uart = machine.UART[idx].clone();
                    return uart.readport(machine, portnum);
                }

                _ => {}
            };
        }
        let portnum = (portnum & 0x0FFF) as usize;
        if let Some(cb) = self.cbReadB[portnum].as_mut() {
            return cb.borrow_mut()(machine, portnum as u32);
        }
        0xFF
    }

    pub fn read16(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u16 {
        if let Some(id) = self.callee_id_r16(portnum) {
            match id {
                _ => {}
            };
        }
        let portnum = portnum & 0x0FFF;
        if let Some(cb) = self.cbReadW[portnum as usize].as_mut() {
            return cb.borrow_mut()(machine, portnum as u32);
        }
        let lo = self.read8(machine, portnum) as u16;
        lo | ((self.read8(machine, portnum + 1) as u16) << 8)
    }

    fn callee_id_r8(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.read8_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }

    fn callee_id_r16(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.read16_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }

    fn callee_id_w8(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.write8_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }

    fn callee_id_w16(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.write16_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }
}

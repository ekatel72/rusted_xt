#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::MACHINE_t;
use crate::rtc::rtc_read;
use std::ops::Range;

// const PORTS_COUNT: usize = 4096;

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
    BlasterRead,
    BlasterWrite,
    Opl3Read,
    Opl3Write,
    RtcRead,
    VgaReadPort,
    VgaWritePort,
}

pub type PortsPair = (Range<u16>, PortsCalleeId);
pub struct Ports {
    read8_ranges: Vec<PortsPair>,
    write8_ranges: Vec<PortsPair>,
}

impl Ports {
    pub fn new() -> Ports {
        Ports {
            read8_ranges: Vec::new(),
            write8_ranges: Vec::new(),
        }
    }

    pub fn reqister_ranges(&mut self, read8_pair: PortsPair, write8_pair: Option<PortsPair>) {
        self.read8_ranges.push(read8_pair);
        if let Some(pair) = write8_pair {
            self.write8_ranges.push(pair);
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
                    let i8259_irq = machine.UART[idx].writeport(portnum, value);
                    if let Some(irq) = i8259_irq {
                        machine.i8259.doirq(irq);
                    }
                    return;
                }
                PortsCalleeId::BlasterWrite => {
                    let mut blaster = machine.blaster.clone();
                    blaster.write(machine, portnum, value);
                    return;
                }
                PortsCalleeId::Opl3Write => {
                    machine.OPL3.write(portnum, value);
                    return;
                }
                PortsCalleeId::VgaWritePort => {
                    let mut vga = machine.vga.clone();
                    vga.writeport(machine, portnum, value);
                    return;
                }
                _ => {}
            };
        }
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
                    let uart = machine.UART[idx].clone();
                    let (val, irq) = uart.readport(portnum);
                    if let Some(irq) = irq {
                        machine.i8259.doirq(irq);
                    }
                    return val;
                }
                PortsCalleeId::BlasterRead => {
                    let mut blaster = machine.blaster.clone();
                    return blaster.read(portnum);
                }
                PortsCalleeId::Opl3Read => return machine.OPL3.read(portnum),
                PortsCalleeId::RtcRead => return rtc_read(portnum),
                PortsCalleeId::VgaReadPort => {
                    let vga = machine.vga.clone();
                    return vga.readport(portnum);
                }
                _ => {}
            };
        }
        0xFF
    }

    pub fn write16(&mut self, machine: &mut MACHINE_t, portnum: u16, value: u16) {
        let portnum = portnum & 0x0FFF;
        self.write8(machine, portnum, value as u8);
        self.write8(machine, portnum + 1, (value >> 8) as u8);
    }

    pub fn read16(&mut self, machine: &mut MACHINE_t, portnum: u16) -> u16 {
        let portnum = portnum & 0x0FFF;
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

    fn callee_id_w8(&self, portnum: u16) -> Option<PortsCalleeId> {
        for (range, id) in self.write8_ranges.iter() {
            if range.contains(&portnum) {
                return Some(id.clone());
            }
        }
        None
    }
}

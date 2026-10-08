use crate::machine::{PortsCalleeId, PortsPair};

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

const NUM_PORTS: usize = 16;

#[derive(Debug, Default, Copy, Clone)]
struct I8237Channel {
    page: u32,
    addr: u32,
    reloadaddr: u32,
    addrinc: u32,
    count: u16,
    reloadcount: u16,
    autoinit: u8,
    mode: u8,
    masked: u8,
    dreq: u8,
    terminal: u8,
    operation: u8,
    is_16bit: u8,
}

impl I8237Channel {
    fn new() -> I8237Channel {
        I8237Channel::default()
    }
}

pub struct I8237A {
    chan: [I8237Channel; 8usize],
    flipflop: u8,
    memtomem: u8,
}

impl I8237A {
    pub fn new() -> I8237A {
        let mut i = I8237A {
            chan: [
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
                I8237Channel::new(),
            ],
            flipflop: 0,
            memtomem: 0,
        };
        for ch in 5..=7 {
            i.chan[ch].is_16bit = 1;
        }
        i
    }

    pub fn port_ranges() -> (
        ((PortsPair, PortsPair), (PortsPair, PortsPair)),
        (PortsPair, PortsPair),
    ) {
        let start1: u16 = 0x00;
        let range1 = start1..(start1 + NUM_PORTS as u16);
        let read8_pair1: PortsPair = (range1.clone(), PortsCalleeId::I8237ReadPort);
        let write8_pair1: PortsPair = (range1, PortsCalleeId::I8237WritePort);
        let start2: u16 = 0x81;
        let range2 = start2..(start2 + (NUM_PORTS - 1) as u16);
        let read8_pair2: PortsPair = (range2.clone(), PortsCalleeId::I8237ReadPage);
        let write8_pair2: PortsPair = (range2, PortsCalleeId::I8237WritePage);
        let start3: u16 = 0xC0;
        let range3 = start3..(start3 + (NUM_PORTS * 2) as u16);
        let read8_pair3: PortsPair = (range3.clone(), PortsCalleeId::I8237ReadPort);
        let write8_pair3: PortsPair = (range3, PortsCalleeId::I8237WritePort);
        (
            ((read8_pair1, write8_pair1), (read8_pair2, write8_pair2)),
            (read8_pair3, write8_pair3),
        )
    }

    pub fn is_channel_masked(&self, ch: u8) -> bool {
        let ch = ch as usize;
        if ch >= self.chan.len() {
            return true;
        }
        self.chan[ch].masked != 0
    }

    pub fn init(&mut self) {
        self.reset();
    }

    pub fn next_address_r(&mut self, ch: u8) -> u32 {
        let ch = ch as usize;
        if ch >= self.chan.len() {
            panic!("Illigal channel feeded");
        }
        let addr = self.chan[ch].page + self.chan[ch].addr;
        let inc = self.chan[ch].addrinc as i32;
        self.chan[ch].addr = ((self.chan[ch].addr as i32).wrapping_add(inc) & 0xFFFF) as u32;
        self.chan[ch].count = self.chan[ch].count.wrapping_sub(1);
        if self.chan[ch].count == 0xFFFF {
            self.chan[ch].terminal = 1;
            if self.chan[ch].autoinit != 0 {
                self.chan[ch].count = self.chan[ch].reloadcount;
                self.chan[ch].addr = self.chan[ch].reloadaddr;
            } else {
                self.chan[ch].masked = 1;
            }
            true
        } else {
            false
        };
        addr
    }

    pub fn next_address_w(&mut self, ch: u8) -> u32 {
        let ch = ch as usize;
        if ch >= self.chan.len() {
            panic!("Illigal channel feeded");
        }

        let addr = self.chan[ch].page + self.chan[ch].addr;
        let inc = self.chan[ch].addrinc as i32;
        self.chan[ch].addr = ((self.chan[ch].addr as i32).wrapping_add(inc) & 0xFFFF) as u32;
        self.chan[ch].count = self.chan[ch].count.wrapping_sub(1);
        if self.chan[ch].count == 0xFFFF {
            self.chan[ch].terminal = 1;
            if self.chan[ch].autoinit != 0 {
                self.chan[ch].count = self.chan[ch].reloadcount;
                self.chan[ch].addr = self.chan[ch].reloadaddr;
            } else {
                self.chan[ch].masked = 1;
            }
            true
        } else {
            false
        };
        addr
    }

    pub fn set_dreq(&mut self, ch: u8, active: bool) {
        let ch = ch as usize;
        if ch < self.chan.len() {
            self.chan[ch].dreq = if active { 1 } else { 0 };
        }
    }

    pub fn can_transfer(&self, ch: u8) -> bool {
        let ch = ch as usize;
        if ch >= self.chan.len() {
            return false;
        }
        let c = &self.chan[ch];
        c.dreq != 0 && c.masked == 0 && c.terminal == 0
    }

    pub fn is_terminal_count(&self, ch: u8) -> bool {
        let ch = ch as usize;
        if ch >= self.chan.len() {
            return false;
        }
        self.chan[ch].terminal != 0
    }

    pub fn clear_terminal_count(&mut self, ch: u8) {
        let ch = ch as usize;
        if ch < self.chan.len() {
            self.chan[ch].terminal = 0;
        }
    }

    fn reset(&mut self) {
        for i in 0..self.chan.len() {
            self.chan[i].masked = 1;
        }
    }

    pub fn read_page(&mut self, addr: u16) -> u8 {
        let ch = match addr {
            0x87 => 0,
            0x83 => 1,
            0x81 => 2,
            0x82 => 3,
            0x8B => 5,
            0x89 => 6,
            0x8A => 7,
            _ => return 0xFF,
        };
        (self.chan[ch].page >> 16) as u8
    }

    pub fn write_page(&mut self, addr: u16, value: u8) {
        let ch: usize = match addr {
            0x87 => 0,
            0x83 => 1,
            0x81 => 2,
            0x82 => 3,
            0x8B => 5,
            0x89 => 6,
            0x8A => 7,
            _ => return,
        };
        self.chan[ch].page = (value as u32) << 16;
    }

    pub fn write_port(&mut self, portnum: u16, value: u8) {
        let ch_offset = if portnum >= 0xC0 { 4 } else { 0 };
        let addr = if portnum >= 0xC0 {
            ((portnum - 0xC0) >> 1) & 0x0F
        } else {
            portnum & 0x0F
        };
        match addr {
            0..=7 => {
                let ch = ((addr >> 1) & 3) as usize + ch_offset;
                if addr & 0x01 != 0 {
                    //write terminal count
                    if self.flipflop != 0 {
                        self.chan[ch].count = (self.chan[ch].count & 0x00FF) | (value as u16) << 8;
                    } else {
                        self.chan[ch].count = (self.chan[ch].count & 0xFF00) | value as u16;
                    }
                    self.chan[ch].reloadcount = self.chan[ch].count;
                } else {
                    if self.flipflop != 0 {
                        self.chan[ch].addr = (self.chan[ch].addr & 0x00FF) | (value as u32) << 8;
                    } else {
                        self.chan[ch].addr = (self.chan[ch].addr & 0xFF00) | value as u32;
                    }
                    self.chan[ch].reloadaddr = self.chan[ch].addr;
                    // 16-bit channel: convert word address to byte address after high byte is written
                    if ch_offset == 4 && self.flipflop != 0 {
                        self.chan[ch].addr <<= 1;
                        self.chan[ch].reloadaddr <<= 1;
                    }
                }
                self.flipflop ^= 1;
            }
            0x08 => {
                //DMA channel 0-3 command register
                self.memtomem = value & 1;
            }
            0x09 => {
                //DMA request register
                let ch = (value & 3) as usize + ch_offset;
                self.chan[ch].dreq = (value >> 2) & 1 as u8;
            }
            0x0A => {
                //DMA channel 0-3 mask register
                let ch = (value & 3) as usize + ch_offset;
                self.chan[ch].masked = (value >> 2) & 1 as u8;
            }
            0x0B | 0xD6 => {
                let idx = (value & 3) as usize + ch_offset;
                self.chan[idx].operation = (value >> 2) & 3 as u8;
                self.chan[idx].mode = (value >> 6) & 3 as u8;
                self.chan[idx].autoinit = (value >> 4) & 1 as u8;
                let base_inc: i32 = if value & 0x20 != 0 { -1 } else { 1 };
                let inc: i32 = if idx >= 4 { base_inc * 2 } else { base_inc };
                self.chan[idx].addrinc = inc as u32;
            }
            0x0C => {
                //clear byte pointer flip flop
                self.flipflop = 0;
            }
            0x0D => {
                //DMA master clear
                self.reset();
            }
            0x0E | 0x0F => {
                //DMA write mask register
                let base = ch_offset;
                self.chan[base + 0].masked = value & 1;
                self.chan[base + 1].masked = (value >> 1) & 1 as u8;
                self.chan[base + 2].masked = (value >> 2) & 1 as u8;
                self.chan[base + 3].masked = (value >> 3) & 1 as u8;
            }
            _ => {}
        }
    }

    pub fn read_port(&mut self, portnum: u16) -> u8 {
        let mut ret: u8 = 0xFF;
        let ch_offset = if portnum >= 0xC0 { 4 } else { 0 };
        let addr = if portnum >= 0xC0 {
            ((portnum - 0xC0) >> 1) & 0x0F
        } else {
            portnum & 0x0F
        };
        match addr {
            0..=7 => {
                let ch = ((addr >> 1) & 3) as usize + ch_offset;
                ret = if addr & 1 != 0 {
                    //count
                    if self.flipflop != 0 {
                        (self.chan[ch].count >> 8) as u8
                    } else {
                        self.chan[ch].count as u8
                    }
                } else {
                    //address
                    if self.flipflop != 0 {
                        (self.chan[ch].addr >> 8) as u8
                    } else {
                        self.chan[ch].addr as u8
                    }
                };
                self.flipflop ^= 1;
            }
            0x08 => {
                ret = 0u8;
                let base = ch_offset;
                for i in 0..4 {
                    ret |= (self.chan[base + i].dreq & 1) << i;
                    ret |= (self.chan[base + i].terminal & 1) << (i + 4);
                }
                for i in 0..4 {
                    self.chan[base + i].terminal = 0;
                }
            }
            _ => {}
        }
        ret
    }
}

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::collections::VecDeque;
use std::ptr::{null_mut, write_bytes};

use crate::cpu::types::CPU_t;
use crate::memory::{cpu_read, cpu_write};
use crate::ports::ports_cbRegister;
use crate::types::{ReadB, WriteB};

const NUM_PORTS: usize = 16;

#[derive(Debug, Default, Copy, Clone)]
pub struct I8237_s {
    pub page: u32,
    pub addr: u32,
    pub reloadaddr: u32,
    pub addrinc: u32,
    pub count: u16,
    pub reloadcount: u16,
    pub autoinit: u8,
    pub mode: u8,
    pub masked: u8,
    pub dreq: u8,
    pub terminal: u8,
    pub operation: u8,
}

impl I8237_s {
    pub fn new() -> I8237_s {
        I8237_s::default()
    }
}

#[derive(Debug, Copy, Clone)]
pub struct I8237_t {
    pub chan: [I8237_s; 4usize],
    pub flipflop: u8,
    pub memtomem: u8,
    pub cpu: *mut CPU_t,
}

impl I8237_t {
    pub fn new() -> I8237_t {
        I8237_t {
            chan: [
                I8237_s::new(),
                I8237_s::new(),
                I8237_s::new(),
                I8237_s::new(),
            ],
            flipflop: 0,
            memtomem: 0,
            cpu: null_mut(),
        }
    }

    pub fn init(i8237: *mut I8237_t, _: *mut CPU_t) {
        Self::reset(i8237);

        let mut read_bs = VecDeque::new();
        let mut read_ws = VecDeque::new();
        let mut write_bs = VecDeque::new();
        let mut write_ws = VecDeque::new();
        for _ in 0..NUM_PORTS {
            read_bs.push_back(Some(Self::readport(i8237)));
            read_ws.push_back(None);
            write_bs.push_back(Some(Self::writeport(i8237)));
            write_ws.push_back(None);
        }
        ports_cbRegister(0x00, read_bs, read_ws, write_bs, write_ws);
        let mut read_bs = VecDeque::new();
        let mut read_ws = VecDeque::new();
        let mut write_bs = VecDeque::new();
        let mut write_ws = VecDeque::new();
        for _ in 0..NUM_PORTS {
            read_bs.push_back(Some(Self::readpage(i8237)));
            read_ws.push_back(None);
            write_bs.push_back(Some(Self::writepage(i8237)));
            write_ws.push_back(None);
        }
        ports_cbRegister(0x80, read_bs, read_ws, write_bs, write_ws);
    }

    pub fn read(i8237: *mut I8237_t, ch: u8) -> u8 {
        unsafe {
            let ch = ch as usize;
            //assert!(ch < (*i8237).chan.len());
            if ch >= (*i8237).chan.len() {
                return 0xFF;
            }

            let ret = cpu_read(
                (*i8237).cpu,
                (*i8237).chan[ch].page + (*i8237).chan[ch].addr,
            );
            (*i8237).chan[ch].addr += (*i8237).chan[ch].addrinc;
            (*i8237).chan[ch].count = (*i8237).chan[ch].count.wrapping_sub(1);
            if (*i8237).chan[ch].count == 0xFFFF {
                if (*i8237).chan[ch].autoinit != 0 {
                    (*i8237).chan[ch].count = (*i8237).chan[ch].reloadcount;
                    (*i8237).chan[ch].addr = (*i8237).chan[ch].reloadaddr;
                } else {
                    (*i8237).chan[ch].terminal = 1;
                }
            }
            return ret;
        }
    }

    pub fn write(i8237: *mut I8237_t, ch: u8, value: u8) {
        unsafe {
            let ch = ch as usize;
            //assert!(ch < (*i8237).chan.len());
            if ch >= (*i8237).chan.len() {
                return;
            }

            cpu_write(
                (*i8237).cpu,
                (*i8237).chan[ch].page + (*i8237).chan[ch].addr,
                value,
            );
            (*i8237).chan[ch].addr += (*i8237).chan[ch].addrinc;
            (*i8237).chan[ch].count -= 1;
            if (*i8237).chan[ch].count == 0xFFFF {
                if (*i8237).chan[ch].autoinit != 0 {
                    (*i8237).chan[ch].count = (*i8237).chan[ch].reloadcount;
                    (*i8237).chan[ch].addr = (*i8237).chan[ch].reloadaddr;
                } else {
                    (*i8237).chan[ch].terminal = 1;
                }
            } else {
                (*i8237).chan[ch].terminal = 1;
            }
        }
    }

    fn reset(i8237: *mut I8237_t) {
        unsafe {
            write_bytes(i8237, 0, 1);
            (*i8237).chan[0].masked = 1;
            (*i8237).chan[1].masked = 1;
            (*i8237).chan[2].masked = 1;
            (*i8237).chan[3].masked = 1;
        }
    }

    fn readpage(i8237: *mut I8237_t) -> ReadB {
        Box::new(move |addr| unsafe {
            let ch = match addr & 0x0F {
                0x07 => 0,
                0x03 => 1,
                0x01 => 2,
                0x02 => 3,
                _ => return 0xFF,
            };
            ((*i8237).chan[ch].page >> 16) as u8
        })
    }

    fn writepage(i8237: *mut I8237_t) -> WriteB {
        Box::new(move |addr, value| unsafe {
            let ch: usize = match addr & 0x0F {
                0x07 => 0,
                0x03 => 1,
                0x01 => 2,
                0x02 => 3,
                _ => {
                    return;
                }
            };
            (*i8237).chan[ch].page = (value as u32) << 16;
        })
    }

    fn writeport(i8237: *mut I8237_t) -> WriteB {
        Box::new(move |addr, value| unsafe {
            let addr = addr & 0x0F;
            match addr {
                0..=7 => {
                    let ch = ((addr >> 1) & 3) as usize;
                    if addr & 0x01 != 0 {
                        //write terminal count
                        if (*i8237).flipflop != 0 {
                            (*i8237).chan[ch].count =
                                ((*i8237).chan[ch].count & 0x00FF) | (value as u16) << 8;
                        } else {
                            (*i8237).chan[ch].count =
                                ((*i8237).chan[ch].count & 0xFF00) | value as u16;
                        }
                        (*i8237).chan[ch].reloadcount = (*i8237).chan[ch].count;
                    } else {
                        if (*i8237).flipflop != 0 {
                            (*i8237).chan[ch].addr =
                                ((*i8237).chan[ch].addr & 0x00FF) | (value as u32) << 8;
                        } else {
                            (*i8237).chan[ch].addr =
                                ((*i8237).chan[ch].addr & 0xFF00) | value as u32;
                        }
                        (*i8237).chan[ch].reloadaddr = (*i8237).chan[ch].addr;
                    }
                    (*i8237).flipflop ^= 1;
                }
                0x08 => {
                    //DMA channel 0-3 command register
                    (*i8237).memtomem = value & 1;
                }
                0x09 => {
                    //DMA request register
                    (*i8237).chan[(value & 3) as usize].dreq = (value >> 2) & 1;
                }
                0x0A => {
                    //DMA channel 0-3 mask register
                    (*i8237).chan[(value & 3) as usize].masked = (value >> 2) & 1;
                }
                0x0B => {
                    //DMA channel 0-3 mode register
                    let idx = (value & 3) as usize;
                    (*i8237).chan[idx].operation = (value >> 2) & 3;
                    (*i8237).chan[idx].mode = (value >> 6) & 3;
                    (*i8237).chan[idx].autoinit = (value >> 4) & 1;
                    (*i8237).chan[idx].addrinc = if value & 0x20 != 0 {
                        0xFFFFFFFF
                    } else {
                        0x00000001
                    };
                }
                0x0C => {
                    //clear byte pointer flip flop
                    (*i8237).flipflop = 0;
                }
                0x0D => {
                    //DMA master clear
                    Self::reset(i8237);
                }
                0x0F => {
                    //DMA write mask register
                    (*i8237).chan[0].masked = value & 1;
                    (*i8237).chan[1].masked = (value >> 1) & 1;
                    (*i8237).chan[2].masked = (value >> 2) & 1;
                    (*i8237).chan[3].masked = (value >> 3) & 1;
                }
                _ => {}
            }
        })
    }

    fn readport(i8237: *mut I8237_t) -> ReadB {
        Box::new(move |addr| unsafe {
            let mut ret: u8 = 0xFF;

            let addr = addr & 0x0F;
            match addr {
                0..=7 => {
                    let ch = ((addr >> 1) & 3) as usize;
                    ret = if addr & 1 != 0 {
                        //count
                        if (*i8237).flipflop != 0 {
                            ((*i8237).chan[ch].count >> 8) as u8
                        } else {
                            (*i8237).chan[ch].count as u8
                        }
                    } else {
                        //address
                        if (*i8237).flipflop != 0 {
                            ((*i8237).chan[ch].addr >> 8) as u8
                        } else {
                            (*i8237).chan[ch].addr as u8
                        }
                    };
                    (*i8237).flipflop ^= 1;
                }
                0x08 => {
                    //status register
                    ret = 0x0F;
                }
                _ => {}
            }
            ret
        })
    }
}

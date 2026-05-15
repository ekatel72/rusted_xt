#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::ptr::null_mut;
use std::rc::Rc;

use crate::cpu::types::CPU_t;
use crate::machine::MACHINE_t;
use crate::memory_map::MemoryMap;
use crate::types::{ReadB, WriteB};

const NUM_PORTS: usize = 16;

#[derive(Debug, Default, Copy, Clone)]
pub struct I8237_s {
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
}

impl I8237_s {
    pub fn new() -> I8237_s {
        I8237_s::default()
    }
}

#[derive(Clone)]
pub struct I8237_t {
    chan: [I8237_s; 4usize],
    flipflop: u8,
    memtomem: u8,
    cpu: *mut CPU_t,
    memmap: OnceCell<MemoryMap>,
}

#[derive(Clone)]
pub struct I8237(Rc<RefCell<I8237_t>>);
impl I8237 {
    pub fn new() -> I8237 {
        I8237(Rc::new(RefCell::new(I8237_t {
            chan: [
                I8237_s::new(),
                I8237_s::new(),
                I8237_s::new(),
                I8237_s::new(),
            ],
            flipflop: 0,
            memtomem: 0,
            cpu: null_mut(),
            memmap: OnceCell::new(),
        })))
    }

    pub fn init(&mut self, cpu: *mut CPU_t) {
        unsafe {
            let cloned = self.clone();
            cloned.0.borrow_mut().cpu = cpu;
            let _ = cloned.0.borrow_mut().memmap.set((*cpu).memmap.clone());
            self.reset();

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.readport()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.writeport()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x00, read_bs, read_ws, write_bs, write_ws);
            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.readpage()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.writepage()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x80, read_bs, read_ws, write_bs, write_ws);
        }
    }

    pub fn read(&mut self, machine: &mut MACHINE_t, ch: u8) -> u8 {
        let mut ref_mut = self.0.borrow_mut();
        let ch = ch as usize;
        //assert!(ch < (*i8237).chan.len());
        if ch >= ref_mut.chan.len() {
            return 0xFF;
        }

        let addr = ref_mut.chan[ch].page + ref_mut.chan[ch].addr;
        let ret = ref_mut.memmap.get_mut().unwrap().read(machine, addr);
        ref_mut.chan[ch].addr += ref_mut.chan[ch].addrinc;
        ref_mut.chan[ch].count = ref_mut.chan[ch].count.wrapping_sub(1);
        if ref_mut.chan[ch].count == 0xFFFF {
            if ref_mut.chan[ch].autoinit != 0 {
                ref_mut.chan[ch].count = ref_mut.chan[ch].reloadcount;
                ref_mut.chan[ch].addr = ref_mut.chan[ch].reloadaddr;
            } else {
                ref_mut.chan[ch].terminal = 1;
            }
        }
        ret
    }

    pub fn write(&mut self, machine: &mut MACHINE_t, ch: u8, value: u8) {
        let mut ref_mut = self.0.borrow_mut();
        let ch = ch as usize;
        if ch >= ref_mut.chan.len() {
            return;
        }

        let addr = ref_mut.chan[ch].page + ref_mut.chan[ch].addr;
        ref_mut
            .memmap
            .get_mut()
            .unwrap()
            .write(machine, addr, value);
        ref_mut.chan[ch].addr += ref_mut.chan[ch].addrinc;
        let v = ref_mut.chan[ch].count.saturating_sub(1); // caused sub overflow in PofP demo.
        ref_mut.chan[ch].count = v;
        if ref_mut.chan[ch].count == 0xFFFF {
            if ref_mut.chan[ch].autoinit != 0 {
                ref_mut.chan[ch].count = ref_mut.chan[ch].reloadcount;
                ref_mut.chan[ch].addr = ref_mut.chan[ch].reloadaddr;
            } else {
                ref_mut.chan[ch].terminal = 1;
            }
        } else {
            ref_mut.chan[ch].terminal = 1;
        }
    }

    fn reset(&mut self) {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.chan[0].masked = 1;
        ref_mut.chan[1].masked = 1;
        ref_mut.chan[2].masked = 1;
        ref_mut.chan[3].masked = 1;
    }

    fn readpage(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr| {
            let ch = match addr & 0x0F {
                0x07 => 0,
                0x03 => 1,
                0x01 => 2,
                0x02 => 3,
                _ => return 0xFF,
            };
            (cloned.0.borrow().chan[ch].page >> 16) as u8
        }))
    }

    fn writepage(&mut self) -> WriteB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr, value| {
            let ch: usize = match addr & 0x0F {
                0x07 => 0,
                0x03 => 1,
                0x01 => 2,
                0x02 => 3,
                _ => {
                    return;
                }
            };
            cloned.0.borrow_mut().chan[ch].page = (value as u32) << 16;
        }))
    }

    fn writeport(&mut self) -> WriteB {
        let mut cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr, value| {
            let addr = addr & 0x0F;
            match addr {
                0..=7 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let ch = ((addr >> 1) & 3) as usize;
                    if addr & 0x01 != 0 {
                        //write terminal count
                        if ref_mut.flipflop != 0 {
                            ref_mut.chan[ch].count =
                                (ref_mut.chan[ch].count & 0x00FF) | (value as u16) << 8;
                        } else {
                            ref_mut.chan[ch].count =
                                (ref_mut.chan[ch].count & 0xFF00) | value as u16;
                        }
                        ref_mut.chan[ch].reloadcount = ref_mut.chan[ch].count;
                    } else {
                        if ref_mut.flipflop != 0 {
                            ref_mut.chan[ch].addr =
                                (ref_mut.chan[ch].addr & 0x00FF) | (value as u32) << 8;
                        } else {
                            ref_mut.chan[ch].addr = (ref_mut.chan[ch].addr & 0xFF00) | value as u32;
                        }
                        ref_mut.chan[ch].reloadaddr = ref_mut.chan[ch].addr;
                    }
                    ref_mut.flipflop ^= 1;
                }
                0x08 => {
                    //DMA channel 0-3 command register
                    cloned.0.borrow_mut().memtomem = value & 1;
                }
                0x09 => {
                    //DMA request register
                    cloned.0.borrow_mut().chan[(value & 3) as usize].dreq = (value >> 2) & 1 as u8;
                }
                0x0A => {
                    //DMA channel 0-3 mask register
                    cloned.0.borrow_mut().chan[(value & 3) as usize].masked =
                        (value >> 2) & 1 as u8;
                }
                0x0B => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    //DMA channel 0-3 mode register
                    let idx = (value & 3) as usize;
                    ref_mut.chan[idx].operation = (value >> 2) & 3 as u8;
                    ref_mut.chan[idx].mode = (value >> 6) & 3 as u8;
                    ref_mut.chan[idx].autoinit = (value >> 4) & 1 as u8;
                    ref_mut.chan[idx].addrinc = if value & 0x20 != 0 {
                        0xFFFFFFFF
                    } else {
                        0x00000001
                    };
                }
                0x0C => {
                    //clear byte pointer flip flop
                    cloned.0.borrow_mut().flipflop = 0;
                }
                0x0D => {
                    //DMA master clear
                    cloned.reset();
                }
                0x0F => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    //DMA write mask register
                    ref_mut.chan[0].masked = value & 1;
                    ref_mut.chan[1].masked = (value >> 1) & 1 as u8;
                    ref_mut.chan[2].masked = (value >> 2) & 1 as u8;
                    ref_mut.chan[3].masked = (value >> 3) & 1 as u8;
                }
                _ => {}
            }
        }))
    }

    fn readport(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr| {
            let mut ref_mut = cloned.0.borrow_mut();
            let mut ret: u8 = 0xFF;

            let addr = addr & 0x0F;
            match addr {
                0..=7 => {
                    let ch = ((addr >> 1) & 3) as usize;
                    ret = if addr & 1 != 0 {
                        //count
                        if ref_mut.flipflop != 0 {
                            (ref_mut.chan[ch].count >> 8) as u8
                        } else {
                            ref_mut.chan[ch].count as u8
                        }
                    } else {
                        //address
                        if ref_mut.flipflop != 0 {
                            (ref_mut.chan[ch].addr >> 8) as u8
                        } else {
                            ref_mut.chan[ch].addr as u8
                        }
                    };
                    ref_mut.flipflop ^= 1;
                }
                0x08 => {
                    //status register
                    ret = 0x0F;
                }
                _ => {}
            }
            ret
        }))
    }
}

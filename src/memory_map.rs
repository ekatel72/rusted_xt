#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::Machine;
use crate::types::{ReadB, WriteB};
use core::ptr::null_mut;
use std::cell::OnceCell;
use std::cmp::min;
use std::sync::{Arc, Mutex};

pub const MEMORY_RANGE: usize = 0x100000;
pub const MEMORY_MASK: u32 = 0x0FFFFF;

struct _MemoryMap {
    read: &'static mut [*mut u8],
    write: &'static mut [*mut u8],
    read_callback: OnceCell<ReadB>,
    write_callback: OnceCell<WriteB>,
}

#[derive(Clone)]
pub struct MemoryMap(Arc<Mutex<_MemoryMap>>);
impl MemoryMap {
    pub fn new() -> MemoryMap {
        let r_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        let w_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        MemoryMap(Arc::new(Mutex::new(_MemoryMap {
            read: r_map,
            write: w_map,
            read_callback: OnceCell::new(),
            write_callback: OnceCell::new(),
        })))
    }

    pub fn write(&mut self, machine: &mut Machine, addr32: u32, value: u8) {
        unsafe {
            let addr32 = (addr32 & MEMORY_MASK) as usize;
            let mut ref_mut = self.0.lock().unwrap();
            if ref_mut.write[addr32] != null_mut() {
                *(ref_mut.write[addr32]) = value;
            } else if let Some(cb) = ref_mut.write_callback.get_mut() {
                cb.borrow_mut()(machine, addr32 as u32, value);
            }
        }
    }

    pub fn read(&mut self, machine: &mut Machine, addr32: u32) -> u8 {
        unsafe {
            let addr32 = addr32 & MEMORY_MASK;
            let mut ref_mut = self.0.lock().unwrap();
            if ref_mut.read[addr32 as usize] != null_mut() {
                let v = *ref_mut.read[addr32 as usize];
                return v;
            }
            if let Some(cb) = ref_mut.read_callback.get_mut() {
                return cb.borrow_mut()(machine, addr32);
            }
            0xFF
        }
    }

    pub fn register_memories(&mut self, start: u32, len: u32, readb: *mut u8, writeb: *mut u8) {
        unsafe {
            let mut ref_mut = self.0.lock().unwrap();
            let start = start as usize;
            let end = min(start + len as usize, MEMORY_RANGE);
            for (idx, off_i) in (start..end).zip(0..len as isize) {
                ref_mut.read[idx] = if readb.is_null() {
                    null_mut()
                } else {
                    readb.offset(off_i)
                };
                ref_mut.write[idx] = if writeb.is_null() {
                    null_mut()
                } else {
                    writeb.offset(off_i)
                };
            }
        }
    }

    pub fn register_callback(&mut self, readb: ReadB, writeb: WriteB) {
        // start:0xA0000, count:0x20000
        let ref_ = self.0.lock().unwrap();
        let _ = ref_.read_callback.set(readb);
        let _ = ref_.write_callback.set(writeb);
    }
}

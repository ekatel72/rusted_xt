#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::MACHINE_t;
use core::ptr::null_mut;
use std::cell::RefCell;
use std::cmp::min;
use std::rc::Rc;

pub const MEMORY_RANGE: usize = 0x100000;
pub const MEMORY_MASK: u32 = 0x0FFFFF;

struct _MemoryMap {
    read: &'static mut [*mut u8],
    write: &'static mut [*mut u8],
}

#[derive(Clone)]
pub struct MemoryMap(Rc<RefCell<_MemoryMap>>);
impl MemoryMap {
    pub fn new() -> MemoryMap {
        let r_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        let w_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        MemoryMap(Rc::new(RefCell::new(_MemoryMap {
            read: r_map,
            write: w_map,
        })))
    }

    pub fn write(&mut self, machine: &mut MACHINE_t, addr32: u32, value: u8) {
        unsafe {
            let addr32 = (addr32 & MEMORY_MASK) as usize;
            let mut ref_mut = self.0.borrow_mut();
            if ref_mut.write[addr32] != null_mut() {
                *(ref_mut.write[addr32]) = value;
            } else {
                // start:0xA0000, count:0x20000
                machine.vga.writememory(addr32 as u32, value);
            }
        }
    }

    pub fn read(&self, machine: &mut MACHINE_t, addr32: u32) -> u8 {
        unsafe {
            let addr32 = addr32 & MEMORY_MASK;
            let ref_mut = self.0.borrow_mut();
            if ref_mut.read[addr32 as usize] != null_mut() {
                let v = *ref_mut.read[addr32 as usize];
                return v;
            }
            // start:0xA0000, count:0x20000
            machine.vga.readmemory(addr32)
        }
    }

    pub fn register_memories(&mut self, start: u32, len: u32, readb: *mut u8, writeb: *mut u8) {
        unsafe {
            let mut ref_mut = self.0.borrow_mut();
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
}

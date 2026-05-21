use core::ptr::null_mut;
use std::cmp::min;

pub const MEMORY_RANGE: usize = 0x100000;
pub const MEMORY_MASK: u32 = 0x0FFFFF;

pub struct MemoryMap {
    read: &'static mut [*mut u8],
    write: &'static mut [*mut u8],
}

impl MemoryMap {
    pub fn new() -> MemoryMap {
        let r_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        let w_map: &'static mut [*mut u8] = vec![null_mut(); MEMORY_RANGE].leak();
        MemoryMap {
            read: r_map,
            write: w_map,
        }
    }

    pub fn write(&mut self, addr32: u32, value: u8) -> bool {
        unsafe {
            let addr32 = (addr32 & MEMORY_MASK) as usize;
            if self.write[addr32] != null_mut() {
                *(self.write[addr32]) = value;
                return true;
            }
            false
        }
    }

    pub fn read(&self, addr32: u32) -> Option<u8> {
        unsafe {
            let addr32 = addr32 & MEMORY_MASK;
            if self.read[addr32 as usize] != null_mut() {
                let v = *self.read[addr32 as usize];
                return Some(v);
            }
            None
        }
    }

    pub fn register_memories(&mut self, start: u32, len: u32, readb: *mut u8, writeb: *mut u8) {
        unsafe {
            let start = start as usize;
            let end = min(start + len as usize, MEMORY_RANGE);
            for (idx, off_i) in (start..end).zip(0..len as isize) {
                self.read[idx] = if readb.is_null() {
                    null_mut()
                } else {
                    readb.offset(off_i)
                };
                self.write[idx] = if writeb.is_null() {
                    null_mut()
                } else {
                    writeb.offset(off_i)
                };
            }
        }
    }
}

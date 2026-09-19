use std::fs;
use std::io::Write;

#[cfg(debug_assertions)]
use crate::types::LOGGING_ENABLED;

pub struct CpuLogger {
    log: String,
    count: u32,
}

impl CpuLogger {
    pub fn new() -> CpuLogger {
        CpuLogger {
            log: String::new(),
            count: 0,
        }
    }

    pub fn write_state(&mut self, ip: u16, addr: u32, opcode: u8) {
        #[cfg(debug_assertions)]
        if self.count > 3000000 {
            LOGGING_ENABLED.store(false, std::sync::atomic::Ordering::Relaxed);
            self.write_to_file("cpu_log_rust.log");
            return;
        }
        self.log
            .push_str(format!("IP: {:04X} ADDR:{:06X} Opcode:{:02X}\n", ip, addr, opcode).as_str());
        self.count += 1;
    }

    pub fn write_to_file(&self, file_name: &str) {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open(file_name)
            .unwrap();
        let _ = file.write_all(self.log.as_bytes());
    }

    pub fn dump_memory(&self, mem: &[u8]) {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open("memory_dump_rust.bin")
            .unwrap();
        let _ = file.write_all(mem);
    }

    /// Dump memory in a format similar to DOS DEBUG.EXE's D command.
    /// segment:offset is the starting logical address, and the output
    /// is formatted as text with hex bytes and ASCII representation.
    pub fn dump_memory_debug_style(&self, mem: &[u8], segment: u16, offset: u16, filename: &str) {
        let base = ((segment as usize) << 4).wrapping_add(offset as usize);
        if base >= mem.len() {
            return;
        }

        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(filename)
            .unwrap();

        // Dump 256 bytes (16 lines of 16 bytes)
        for line in 0..16 {
            let line_offset = base + line * 16;
            if line_offset >= mem.len() {
                break;
            }

            let current_offset = (offset as usize + line * 16) as u16;
            let mut line_str = format!("{:04X}:{:04X}  ", segment, current_offset);

            let bytes_in_line = (mem.len() - line_offset).min(16);

            for i in 0..bytes_in_line {
                if i == 8 {
                    line_str.push_str("- ");
                }
                line_str.push_str(&format!("{:02X} ", mem[line_offset + i]));
            }

            // Pad remaining space if line is shorter than 16 bytes
            for i in bytes_in_line..16 {
                if i == 8 {
                    line_str.push_str("  ");
                }
                line_str.push_str("   ");
            }

            line_str.push(' ');

            for i in 0..bytes_in_line {
                let byte = mem[line_offset + i];
                if byte.is_ascii_graphic() || byte == b' ' {
                    line_str.push(byte as char);
                } else {
                    line_str.push('.');
                }
            }

            line_str.push('\n');
            let _ = file.write_all(line_str.as_bytes());
        }
    }
}

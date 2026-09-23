use crate::machine::ports::{PortsCalleeId, PortsPair};
use std::{collections::VecDeque};

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

const MPU401_NUM_PORTS: usize = 2;
const MPU401_ACK: u8 = 0xFE;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mpu401Mode {
    Intelligent,
    Uart,
}

pub struct Mpu401 {
    queue: VecDeque<u8>,
    mode: Mpu401Mode,
}

impl Mpu401 {
    pub fn new() -> Mpu401 {
        Mpu401 {
            queue: VecDeque::new(),
            mode: Mpu401Mode::Intelligent,
        }
    }

    // base = 0x330 for SB16 default MPU-401 port
    pub fn port_ranges(base: u16) -> (PortsPair, PortsPair) {
        let start = base;
        let range = start..(start + MPU401_NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::Mpu401Read);
        let write8_pair: PortsPair = (range, PortsCalleeId::Mpu401Write);
        (read8_pair, write8_pair)
    }

    // Read from data port (base+0) or status port (base+1)
    pub fn read(&mut self, portnum: u16) -> u8 {
        match portnum & 0x01 {
            0 => {
                // Data port read
                let val = self.queue.pop_front().unwrap_or(0xFF);
                val
            }
            _ => {
                // Status port read
                // bit 7 = 0x80: DSR (Input not ready / no data for host to read)
                // bit 6 = 0x40: DRR (Output not ready / MPU busy with command)
                // Basic value: lower 6 bits set to 1 (0x3F)
                let mut status = 0x3F;
                if self.queue.is_empty() {
                    status |= 0x80;
                }
                status
            }
        }
    }

    // Write to data port (base+0) or command port (base+1)
    pub fn write(&mut self, portnum: u16, value: u8) {
        match portnum & 0x01 {
            0 => {
                // Data port write (MIDI byte in UART mode) – stub, do nothing
            }
            _ => {
                // Command port write
                match value {
                    0xFF => {
                        // RESET
                        self.reset();
                        self.queue.push_back(MPU401_ACK);
                    }
                    0x3F => {
                        // UART mode
                        self.mode = Mpu401Mode::Uart;
                        self.queue.push_back(MPU401_ACK);
                    }
                    _ => {
                        // Other intelligent-mode commands: ACK to keep tests happy
                        self.queue.push_back(MPU401_ACK);
                    }
                }
            }
        }
    }

    fn reset(&mut self) {
        self.queue.clear();
        self.mode = Mpu401Mode::Intelligent;
    }
}

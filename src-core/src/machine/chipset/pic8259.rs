// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported to Rust and modified from XTulator (`XTulator/chipset/i8259.c`).
// Original work: Copyright (C) 2020 Mike Chambers (GPL-2.0-or-later).

use crate::machine::{PortsCalleeId, PortsPair};
#[allow(unused)]
#[cfg(debug_assertions)]
use crate::types::LOGGING_ENABLED;
#[allow(unused)]
#[cfg(debug_assertions)]
use std::sync::atomic::Ordering;

const NUM_PORTS: usize = 2;

#[derive(Debug, Default)]
pub struct Pic8259A {
    imr: u8,
    irr: u8,
    isr: u8,
    icw_step: u8,
    icw: [u8; 5usize],
    int_offset: u8,
    read_mode: u8,
}

impl Pic8259A {
    pub fn new() -> Pic8259A {
        Pic8259A::default()
    }

    pub fn port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = 0x20;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::Pic8259Read);
        let write8_pair: PortsPair = (range, PortsCalleeId::Pic8259Write);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self) {
        self.int_offset = 8;
        self.icw_step = 5;
    }

    pub fn nextintr(&mut self) -> Option<u8> {
        let pending = self.irr & !self.imr;
        if pending == 0 {
            return None;
        }
        let limit = if self.isr != 0 {
            self.isr.trailing_zeros() as usize
        } else {
            8
        };
        for i in 0..limit {
            if ((pending >> i) & 1) != 0 {
                self.irr &= !(1 << i);
                self.isr |= 1 << i;
                return Some(self.int_offset.wrapping_add(i as u8));
            }
        }
        None
    }

    pub fn doirq(&mut self, irqnum: u8) {
        if irqnum >= 8 {
            log::warn!("PIC8259: IRQ {} ignored (>= 8, no slave PIC)", irqnum);
            return;
        }
        self.irr |= 1 << irqnum;
    }

    pub fn clear_irq(&mut self, irqnum: u8) {
        if irqnum >= 8 {
            return;
        }
        self.irr &= !(1 << irqnum);
    }

    pub fn irr(&self) -> u8 {
        self.irr
    }

    pub fn imr(&self) -> u8 {
        self.imr
    }

    pub fn is_pending(&self, irqnum: u8) -> bool {
        irqnum < 8 && (self.irr >> irqnum) & 1 != 0
    }

    pub fn is_in_service(&self, irqnum: u8) -> bool {
        irqnum < 8 && (self.isr >> irqnum) & 1 != 0
    }

    pub fn write(&mut self, portnum: u16, value: u8) {
        if (portnum & 1) == 0 {
            if (value & 0x10) != 0 {
                // ICW1
                self.imr = 0x00;
                self.isr = 0x00;
                self.icw[1] = value;
                self.icw_step = 2;
                self.read_mode = 0;
            } else if (value & 0x08) == 0 {
                // OCW2
                match value & 0xE0 {
                    0x60 => {
                        // Specific EOI: clear only the targeted ISR bit (never IRR).
                        self.isr &= !(1 << (value & 0x07));
                    }
                    0x20 => {
                        // Non-specific EOI: clear only the highest-priority ISR bit.
                        if self.isr != 0 {
                            let highest = self.isr.trailing_zeros();
                            self.isr &= !(1 << highest);
                        }
                    }
                    _ => {}
                }
            } else {
                // OCW3
                if value & 0x02 != 0 {
                    self.read_mode = value & 1;
                }
            }
            return;
        }
        match self.icw_step {
            2 => {
                // ICW2
                self.icw[2] = value;
                self.int_offset = value & 0xF8;
                if (self.icw[1] & 0x02) != 0 {
                    self.icw_step = if (self.icw[1] & 0x01) != 0 { 4 } else { 5 };
                } else {
                    self.icw_step = 3;
                }
            }
            3 => {
                // ICW3
                self.icw[3] = value;
                if (self.icw[1] & 0x01) != 0 {
                    self.icw_step = 4;
                } else {
                    self.icw_step = 5; // done with ICWs
                }
            }
            4 => {
                // ICW4
                self.icw[4] = value;
                self.icw_step = 5; // done with ICWs
            }
            5 => {
                // OCW1: set IMR
                self.imr = value;
            }
            _ => {}
        }
    }

    pub fn read(&self, portnum: u16) -> u8 {
        if (portnum & 1) == 0 {
            if self.read_mode == 0 {
                self.irr
            } else {
                self.isr
            }
        } else {
            self.imr
        }
    }
}

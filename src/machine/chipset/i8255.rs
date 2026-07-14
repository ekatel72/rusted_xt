use crate::machine::{PortsCalleeId, PortsPair, Timing};
use crate::types::{Timer, TimerCalleeId};

const NUM_PORTS: usize = 6;

pub(crate) enum I8255Response {
    SetScancode(u8),
    PcSpeakerGate(PcSpeakerGateRequest),
}

pub(crate) struct PcSpeakerGateRequest {
    pub use_timer2: bool,
    pub direct_gate: u8,
}

#[allow(unused)]
#[derive(Debug, Default)]
pub struct I8255 {
    sw2: u8,
    portA: u8,
    portB: u8,
    portC: u8,
    control: u8,
}

impl I8255 {
    pub fn new() -> I8255 {
        I8255::default()
    }

    pub fn port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = 0x60;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::I8255ReadPort);
        let write8_pair: PortsPair = (range, PortsCalleeId::I8255WritePort);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self, timing: &mut Timing) {
        self.sw2 = 0x46;
        let timer = Timer {
            interval: 66667,
            previous: 0,
            callee_id: TimerCalleeId::I8255,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
    }

    pub fn tick(&mut self) {
        //simulate DRAM refresh toggle, many BIOSes require this...
        self.portB ^= 0x10;
    }

    pub fn readport(&mut self, portnum: u16) -> Option<u8> {
        match portnum & 7 {
            0 => return None,
            1 => return Some(self.portB),
            2 => {
                let upper = self.portC & 0xF0;
                let lower = if (self.portB & 8) != 0 {
                    self.sw2 >> 4
                } else {
                    self.sw2 & 0x0F
                };
                return Some(upper | (lower & 0x0F));
            }
            _ => {}
        }
        Some(0xFF)
    }

    pub fn writeport(&mut self, portnum: u16, value: u8) -> Vec<I8255Response> {
        match portnum & 7 {
            0 => vec![I8255Response::SetScancode(0xAA)],
            1 => {
                let mut res = vec![];
                let portB = self.portB;
                res.push(I8255Response::PcSpeakerGate(PcSpeakerGateRequest {
                    use_timer2: value & 0x01 != 0,
                    direct_gate: (value >> 1) & 1,
                }));
                if (value & 0x40 != 0) && (portB & 0x40) == 0 {
                    res.push(I8255Response::SetScancode(0xAA));
                }
                self.portB = (value & 0xEF) | (portB & 0x10);
                res
            }
            2 => {
                // Only the upper nibble (4 bits) is outputted; the lower nibble (4 bits) is ignored.
                self.portC = (self.portC & 0x0F) | (value & 0xF0);
                vec![]
            }
            3 => {
                if (value & 0x80) != 0 {
                    self.control = value;
                } else {
                    // BSR command (bit set/reset)
                    let bit_num = (value >> 1) & 0x07;
                    let mask = 1u8 << bit_num;
                    if (value & 0x01) != 0 {
                        self.portC |= mask;
                    } else {
                        self.portC &= !mask;
                    }
                }
                vec![]
            }
            _ => vec![],
        }
    }

    pub fn keyboard_disabled(&self) -> bool {
        (self.portB & 0x80) != 0
    }
}

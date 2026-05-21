use crate::cpu::ports::{PortsCalleeId, PortsPair};
use crate::cpu::types::CPU_t;
use crate::timing::Timing;
use crate::types::{Timer, TimerCalleeId};

const NUM_PORTS: usize = 6;

#[allow(unused)]
#[derive(Debug, Default)]
pub struct I8255 {
    sw2: u8,
    portA: u8,
    portB: u8,
    portC: u8,
}

impl I8255 {
    pub fn new() -> I8255 {
        I8255::default()
    }

    pub fn init(&mut self, cpu: *mut CPU_t, mut timing: Timing) {
        unsafe {
            self.sw2 = 0x46;

            let start: u16 = 0x60;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::I8255ReadPort);
            let write8_pair: PortsPair = (range, PortsCalleeId::I8255WritePort);
            (*cpu).reqister_ranges(read8_pair, Some(write8_pair));

            let timer = Timer {
                interval: 66667,
                previous: 0,
                callee_id: TimerCalleeId::I8255,
                enabled: true,
            };
            timing.addTimer(timer);
        }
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
                if (self.portB & 8) != 0 {
                    return Some(self.sw2 >> 4);
                }
                return Some(self.sw2 & 0x0F);
            }
            _ => {}
        }
        Some(0xFF)
    }

    pub fn portB(&self) -> u8 {
        self.portB
    }

    pub fn set_portB(&mut self, value: u8) {
        self.portB = value;
    }
}

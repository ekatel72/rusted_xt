use crate::cpu::ports::{PortsCalleeId, PortsPair};
use crate::cpu::types::CPU_t;
use crate::timing::Timing;
use crate::types::{Timer, TimerCalleeId, TimerRequest};

use core::ffi::c_void;
use std::ptr;

const cmd_E2_table: [i16; 9] = [0x01, -0x02, -0x04, 0x08, -0x10, 0x20, 0x40, -0x80, -106];
const NUM_PORTS: usize = 16;

#[derive(Default)]
pub struct BlasterResponse {
    pub timer_request: Option<TimerRequest>,
    pub write_value: u8,
    pub do_irq: bool,
    pub needs_sample_fill: bool,
    pub needs_memory_fill: bool,
    pub needs_interval_update: bool,
    pub interval_timer_id: u32,
}

pub struct Blaster {
    dspenable: u8,
    sample: i16,
    readbuf: [u8; 16usize],
    readlen: u8,
    timeconst: u8,
    samplerate: f64,
    timer: u32,
    dmalen: u32,
    dmachan: u8,
    irq: u8,
    lastcmd: u8,
    writehilo: u8,
    dmacount: u32,
    autoinit: u8,
    testreg: u8,
    silencedsp: u8,
    dorecord: bool,
    activedma: u8,
}

impl Blaster {
    pub fn new() -> Blaster {
        Blaster {
            dspenable: 0,
            sample: 0,
            readbuf: [0; 16usize],
            readlen: 0,
            timeconst: 0,
            samplerate: 0.0,
            timer: 0,
            dmalen: 0,
            dmachan: 0,
            irq: 0,
            lastcmd: 0,
            writehilo: 0,
            dmacount: 0,
            autoinit: 0,
            testreg: 0,
            silencedsp: 0,
            dorecord: false,
            activedma: 0,
        }
    }

    pub fn init(&mut self, cpu: *mut CPU_t, mut timing: Timing, base: u16, dma: u8, irq: u8) {
        unsafe {
            self.dmachan = dma;
            self.irq = irq;

            let start: u16 = base;
            let range = start..(start + NUM_PORTS as u16);
            let read8_pair: PortsPair = (range.clone(), PortsCalleeId::BlasterRead);
            let write8_pair: PortsPair = (range, PortsCalleeId::BlasterWrite);
            (*cpu).reqister_ranges(read8_pair, Some(write8_pair));

            let timer = Timer {
                interval: 22050,
                previous: 0,
                callee_id: TimerCalleeId::Blaster,
                enabled: false,
            };
            let timer_id = timing.addTimer(timer);
            self.timer = timer_id;
        }
    }

    pub fn tick(&mut self) -> BlasterResponse {
        //for DMA mode
        let mut response = BlasterResponse::default();
        let silencedsp = self.silencedsp;
        let dorecord = self.dorecord;
        if silencedsp == 0 {
            if !dorecord {
                response.needs_sample_fill = true;
            } else {
                response.needs_memory_fill = true;
                response.write_value = 128;
            }
        } else {
            self.sample = 0;
        }

        self.dmacount += 1;
        let dmacount = self.dmacount;
        let dmalen = self.dmalen;
        if dmacount == dmalen {
            self.dmacount = 0;
            response.do_irq = true;
            let autoinit = self.autoinit;
            if autoinit == 0 {
                self.activedma = 0;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: timer_id,
                });
            }
        }
        let dspenable = self.dspenable;
        if dspenable == 0 {
            self.sample = 0;
        }
        response
    }

    pub fn write(&mut self, portnum: u16, value: u8) -> BlasterResponse {
        let mut res = BlasterResponse::default();
        match portnum & 0x0F {
            0x06 => {
                if value == 0 {
                    self.reset();
                }
            }
            0x0C => self.write_cmd(value, &mut res), //DSP write (command/data)
            _ => {}
        }
        res
    }

    pub fn read(&mut self, portnum: u16) -> u8 {
        match portnum & 0x0F {
            0x0A => self.get_readbuf(),
            0x0C => 0x00,
            0x0E => {
                if self.readlen > 0 {
                    0x80
                } else {
                    0x00
                }
            }
            _ => 0xFF,
        }
    }

    pub fn set_sample(&mut self, value: i16) {
        self.sample = value;
    }

    pub fn dmachan(&self) -> u8 {
        self.dmachan
    }

    pub fn irq(&self) -> u8 {
        self.irq
    }

    pub fn samplerate(&self) -> f64 {
        self.samplerate
    }

    fn put_readbuf(&mut self, value: u8) {
        if self.readlen >= 16 {
            return;
        }

        let idx = self.readlen as usize;
        self.readlen += 1;
        self.readbuf[idx] = value;
    }

    fn reset(&mut self) {
        {
            self.dspenable = 0;
            self.sample = 0;
            self.readlen = 0;
        }
        self.put_readbuf(0xAA);
    }

    fn write_cmd(&mut self, value: u8, response: &mut BlasterResponse) {
        let lastcmd = self.lastcmd;
        match lastcmd {
            0x10 => {
                //direct DAC, 8-bit
                self.sample = value as i16;
                self.sample -= 128;
                self.sample *= 256;
                self.lastcmd = 0;
                return;
            }
            0x14 | 0x24 => {
                //DMA DAC, 8-bit
                if self.writehilo == 0 {
                    self.dmalen = value as u32;
                    self.writehilo = 1;
                } else {
                    self.dmalen |= (value as u32) << 8;
                    self.dmalen += 1;
                    self.lastcmd = 0;
                    self.dmacount = 0;
                    self.silencedsp = 0;
                    self.autoinit = 0;
                    self.dorecord = true;
                    self.activedma = 1;
                    let timer_id = self.timer;
                    response.timer_request = Some(TimerRequest {
                        id: timer_id,
                        enabled: true,
                    });
                }
                return;
            }
            0x40 => {
                //set time constant
                self.timeconst = value;
                self.samplerate = 1000000.0 / (256.0 - value as f64);

                response.needs_interval_update = true;
                response.interval_timer_id = self.timer;
                self.lastcmd = 0;
                return;
            }
            0x48 => {
                //set DMA block size
                if self.writehilo == 0 {
                    self.dmalen = value as u32;
                    self.writehilo = 1;
                } else {
                    self.dmalen |= (value as u32) << 8;
                    self.dmalen += 1;
                    self.lastcmd = 0;
                }
                return;
            }
            0x80 => {
                //silence DAC
                if self.writehilo == 0 {
                    self.dmalen = value as u32;
                    self.writehilo = 1;
                } else {
                    self.dmalen |= (value as u32) << 8;
                    self.dmalen += 1;
                    self.lastcmd = 0;
                    self.dmacount = 0;
                    self.silencedsp = 1;
                    self.autoinit = 0;
                    let timer_id = self.timer;
                    response.timer_request = Some(TimerRequest {
                        enabled: true,
                        id: timer_id,
                    });
                }
                return;
            }
            0xE0 => {
                //DSP identification (returns bitwise NOT of data byte)
                self.put_readbuf(!value);
                self.lastcmd = 0;
                return;
            }
            0xE2 => {
                //DMA identification write
                let mut val: i16 = 0xAA;
                for i in 0..8 {
                    if (value >> i) & 0x01 != 0 {
                        val += cmd_E2_table[i];
                    }
                }
                val += cmd_E2_table[8];
                response.needs_memory_fill = true;
                response.write_value = val as u8;
                self.lastcmd = 0;
                return;
            }
            0xE4 => {
                //write test register
                self.testreg = value;
                self.lastcmd = 0;
                return;
            }
            _ => {}
        }

        match value {
            0x10 => {}                         //direct DAC, 8-bit
            0x14 | 0x24 => self.writehilo = 0, //DMA DAC, 8-bit
            0x1C | 0x2C => {
                //auto-initialize DMA DAC, 8-bit
                self.dmacount = 0;
                self.silencedsp = 0;
                self.autoinit = 1;
                self.dorecord = value == 0x2C;
                self.activedma = 1;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
            }
            0x20 => self.put_readbuf(128), //direct DAC, 8-bit record
            0x40 => {}                     //set time constant
            0x48 => {
                //set DMA block size
                self.writehilo = 0;
            }
            0x80 => self.writehilo = 0, //silence DAC
            0xD0 => {
                //halt DMA operation, 8-bit
                self.activedma = 0;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: timer_id,
                });
            }
            0xD1 => {
                //speaker on
                self.dspenable = 1;
            }
            0xD3 => self.dspenable = 0, //speaker off
            0xD4 => {
                //continue DMA operation, 8-bit
                self.activedma = 1;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
            }
            0xDA => {
                //exit auto-initialize DMA operation, 8-bit
                self.activedma = 0;
                self.autoinit = 0;
            }
            0xE0 => {} //DSP identification (returns bitwise NOT of data byte)
            0xE1 => {
                //DSP version (SB 2.0 is DSP 2.01)
                self.put_readbuf(2);
                self.put_readbuf(1);
            }
            0xE2 => {} //DMA identification write
            0xE4 => {} //write test register
            0xE8 => {
                let testreg = self.testreg;
                self.put_readbuf(testreg);
            } //read test register
            0xF2 => {
                response.do_irq = true;
            } //trigger 8-bit IRQ
            0xF8 => self.put_readbuf(0), //Undocumented
            _ => {}
        }
        self.lastcmd = value;
    }

    fn get_readbuf(&mut self) -> u8 {
        unsafe {
            let ret = self.readbuf[0];
            if self.readlen > 0 {
                self.readlen -= 1;
            }
            let dst = self.readbuf.as_mut_ptr() as *mut c_void;
            let src = (self.readbuf.as_ptr() as *const c_void).add(1);
            ptr::copy(src, dst, 15);

            return ret;
        }
    }

    // pub fn getSample(&self) -> i16 {
    //     self.0.borrow().sample
    // }
}

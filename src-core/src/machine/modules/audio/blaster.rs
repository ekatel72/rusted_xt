use crate::machine::{
    ports::{PortsCalleeId, PortsPair},
    timing::Timing,
};
use crate::types::{Timer, TimerCalleeId, TimerRequest};

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

use std::collections::VecDeque;

const CMD_E2_TABLE: [i16; 9] = [0x01, -0x02, -0x04, 0x08, -0x10, 0x20, 0x40, -0x80, -106];
const NUM_PORTS: usize = 16;
const COPYRIGHT: &[u8] = b"COPYRIGHT (C) CREATIVE TECHNOLOGY LTD, 1992.";

#[derive(Default)]
pub struct BlasterResponse {
    pub timer_request: Option<TimerRequest>,
    pub write_value: u8,
    pub do_irq: bool,
    pub needs_sample_fill: bool,
    pub needs_memory_fill: bool,
    pub needs_interval_update: bool,
    pub interval_timer_id: u32,
    pub dma_dreq_active: bool,
}
#[derive(Default)]
pub struct BlasterReadResponse {
    pub value: u8,
    pub clear_irq: bool,
}

pub struct Blaster {
    dspenable: u8,
    sample: i16,
    readbuf: VecDeque<u8>,
    readlen: u8,
    timeconst: u8,
    samplerate: f64,
    timer: u32,
    dmalen: u32,
    dmachan: u8,
    dma16chan: u8,
    irq: u8,
    lastcmd: u8,
    writehilo: u8,
    dmacount: u32,
    autoinit: u8,
    testreg: u8,
    silencedsp: u8,
    dorecord: bool,
    activedma: u8,
    dma_masked: [bool; 8],
    sample_buffer: VecDeque<f32>,
    last_sample: f32,
    last_read_byte: u8,
    reset_reg: u8,
    cmd_arg_buf: [u8; 3],
    cmd_arg_idx: u8,
    dma16bit: bool,
    stereo: bool,
    signed: bool,
    mixer_index: u8,
    mixer_regs: [u8; 256],
    irq_pending_8bit: bool,
    irq_pending_16bit: bool,
    write_status_busy: bool,
    write_status_counter: u8,
    highspeed: bool,
    freq_derived_from_tc: bool,
}

impl Blaster {
    pub fn new() -> Blaster {
        let mut b = Blaster {
            dspenable: 0,
            sample: 0,
            readbuf: VecDeque::new(),
            readlen: 0,
            timeconst: 0,
            samplerate: 0.0,
            timer: 0,
            dmalen: 0,
            dmachan: 0,
            dma16chan: 0,
            irq: 0,
            lastcmd: 0,
            writehilo: 0,
            dmacount: 0,
            autoinit: 0,
            testreg: 0,
            silencedsp: 0,
            dorecord: false,
            activedma: 0,
            dma_masked: [false; 8],
            sample_buffer: VecDeque::new(),
            last_sample: 0.0,
            last_read_byte: 0,
            reset_reg: 0,
            cmd_arg_buf: [0; 3],
            cmd_arg_idx: 0,
            dma16bit: false,
            stereo: false,
            signed: false,
            mixer_index: 0,
            mixer_regs: [0x00; 256],
            irq_pending_8bit: false,
            irq_pending_16bit: false,
            write_status_busy: false,
            write_status_counter: 0,
            highspeed: false,
            freq_derived_from_tc: false,
        };
        b.reset_mixer();
        b
    }

    pub fn port_ranges(base: u16) -> (PortsPair, PortsPair) {
        let start: u16 = base;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::BlasterRead);
        let write8_pair: PortsPair = (range, PortsCalleeId::BlasterWrite);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self, timing: &mut Timing, dma: u8, dma16: u8, irq: u8) {
        self.dmachan = dma;
        self.dma16chan = dma16;
        self.irq = irq;
        self.mixer_regs[0x80] = Blaster::irq_to_magic(irq);
        let mut dma81 = 0u8;
        if dma < 4 {
            dma81 |= 1 << dma;
        }
        if dma16 >= 5 && dma16 <= 7 {
            dma81 |= 1 << dma16;
        }
        self.mixer_regs[0x81] = dma81;

        let timer = Timer {
            interval: 22050,
            previous: 0,
            callee_id: TimerCalleeId::Blaster,
            enabled: false,
            hz: 0,
        };
        let timer_id = timing.add_timer(timer);
        self.timer = timer_id;
    }

    pub fn set_dma_masked(&mut self, ch: u8, masked: bool) {
        self.dma_masked[ch as usize] = masked;
    }

    pub fn push_sample(&mut self, sample: i16) {
        self.sample_buffer.push_back(sample as f32 / 32768.0);
    }

    pub fn tick(&mut self) -> BlasterResponse {
        let mut response = BlasterResponse::default();
        let active_chan = if self.dma16bit {
            self.dma16chan
        } else {
            self.dmachan
        };
        let is_masked = self.dma_masked[active_chan as usize];
        response.dma_dreq_active = self.activedma != 0 && !is_masked;
        if is_masked || self.activedma == 0 {
            self.sample = 0;
            return response;
        }
        //for DMA mode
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

        let dspenable = self.dspenable;
        if dspenable == 0 {
            self.sample = 0;
        }
        response
    }

    pub fn write(&mut self, portnum: u16, value: u8) -> BlasterResponse {
        let mut res = BlasterResponse::default();
        match portnum & 0x0F {
            0x04 => {
                self.mixer_index = value;
            }
            0x05 => {
                self.mixer_regs[self.mixer_index as usize] = value;
            }
            0x06 => {
                if value == 1 || value == 3 {
                    self.reset_reg = value;
                } else if value == 0 && self.reset_reg != 0 {
                    self.reset();
                    self.reset_reg = 0;
                    res.timer_request = Some(TimerRequest {
                        enabled: false,
                        id: self.timer,
                    });
                }
            }
            0x0C => {
                self.write_status_busy = true;
                self.write_cmd(value, &mut res);
            }
            _ => {}
        }
        res
    }

    pub fn read(&mut self, portnum: u16) -> BlasterReadResponse {
        let mut clear_irq = false;
        let value = match portnum & 0x0F {
            0x04 => self.mixer_index,
            0x05 => {
                let val = if self.mixer_index == 0x82 {
                    let temp = (if self.irq_pending_8bit { 0x01 } else { 0 })
                        | (if self.irq_pending_16bit { 0x02 } else { 0 });
                    // SB16 DSP version 4.05 -> 0x20
                    temp | 0x20
                } else {
                    self.mixer_regs[self.mixer_index as usize]
                };
                val
            }
            0x0A => {
                let val = self.get_readbuf();
                val
            }
            0x0C => {
                // SB16 write-status port: emulate busy/ready toggle based on read count.
                // 86Box behaviour: increment busy_count on every read, busy when (busy_count & 2) != 0
                self.write_status_counter = self.write_status_counter.wrapping_add(1);
                let ret = if (self.write_status_counter & 2) != 0 {
                    0xFF // busy
                } else {
                    0x7F // ready
                };
                ret
            }
            0x0E => {
                let ret = if self.readlen > 0 { 0xFF } else { 0x7F };
                self.irq_pending_8bit = false;
                self.mixer_regs[0x82] &= !0x01;
                clear_irq = true;
                ret
            }
            0x0F => {
                if self.irq_pending_16bit {
                    self.irq_pending_16bit = false;
                    self.mixer_regs[0x82] &= !0x02;
                }
                clear_irq = !self.irq_pending_8bit;
                0xFF
            }
            _ => 0xFF,
        };
        BlasterReadResponse { value, clear_irq }
    }

    pub fn notify_dma_tc(&mut self, _ch: u8) -> BlasterResponse {
        let mut response = BlasterResponse::default();
        if self.activedma == 0 {
            return response;
        }
        self.dmacount = 0;
        if self.autoinit == 0 {
            self.activedma = 0;
            response.timer_request = Some(TimerRequest {
                enabled: false,
                id: self.timer,
            });
        }
        self.set_irq_pending(self.dma16bit);
        response.do_irq = true;
        response
    }

    pub fn set_sample(&mut self, value: i16) {
        self.sample = value;
    }

    pub fn dmachan(&self) -> u8 {
        self.dmachan
    }

    pub fn dma16chan(&self) -> u8 {
        self.dma16chan
    }

    pub fn irq(&self) -> u8 {
        self.irq
    }

    pub fn samplerate(&self) -> f64 {
        self.samplerate
    }

    pub fn dma16bit(&self) -> bool {
        self.dma16bit
    }

    pub fn signed(&self) -> bool {
        self.signed
    }

    pub fn stereo(&self) -> bool {
        self.stereo
    }

    pub fn drain_samples(&mut self, count: usize) -> Vec<f32> {
        let master_left = (self.mixer_regs[0x30] >> 4) & 0x0F;
        let master_right = (self.mixer_regs[0x31] >> 4) & 0x0F;
        let gain_l = master_left as f32 / 15.0;
        let gain_r = master_right as f32 / 15.0;
        let mut out = Vec::with_capacity(count);
        let mut is_right = false;
        for _ in 0..count {
            if let Some(s) = self.sample_buffer.pop_front() {
                self.last_sample = s;
                if self.stereo {
                    out.push(s * if is_right { gain_r } else { gain_l });
                    is_right = !is_right;
                } else {
                    out.push(s * gain_l);
                }
            } else {
                let g = if self.stereo && is_right {
                    gain_r
                } else {
                    gain_l
                };
                out.push(self.last_sample * g);
                if self.stereo {
                    is_right = !is_right;
                }
            }
        }
        out
    }

    fn reset_mixer(&mut self) {
        self.mixer_regs.fill(0x00);
        self.mixer_regs[0x02] = 4;
        self.mixer_regs[0x06] = 4;
        self.mixer_regs[0x08] = 0;
        self.mixer_regs[0x0a] = 0;
        self.mixer_regs[0x0c] = 0;
        self.mixer_regs[0x0e] = 0;
        self.mixer_regs[0x04] = (4 << 5) | (4 << 1);
        self.mixer_regs[0x22] = (4 << 5) | (4 << 1);
        self.mixer_regs[0x26] = (4 << 5) | (4 << 1);
        for i in 0x30..0x48 {
            self.mixer_regs[i] = 0x20;
        }
        // IRQ/DMA config reflect init() parameters
        self.mixer_regs[0x80] = 0x02;
        self.mixer_regs[0x81] = 0x21;
        self.mixer_regs[0x82] = 0x20;
        // MPU401 config: port 0x330, interrupt enabled
        self.mixer_regs[0x84] = 0x04;
    }

    fn put_readbuf(&mut self, value: u8) {
        self.readbuf.push_back(value);
        self.readlen = self.readbuf.len() as u8;
    }

    fn reset(&mut self) {
        self.dspenable = 1;
        self.sample = 0;
        self.readlen = 0;
        self.lastcmd = 0;
        self.writehilo = 0;
        self.cmd_arg_idx = 0;
        self.activedma = 0;
        self.autoinit = 0;
        self.dmacount = 0;
        self.silencedsp = 0;
        self.irq_pending_8bit = false;
        self.irq_pending_16bit = false;
        self.write_status_busy = true;
        self.write_status_counter = 0;
        self.readbuf.clear();
        self.mixer_regs[0x82] = 0x20;
        self.put_readbuf(0xAA);
        self.highspeed = false;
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
            0x14 => {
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
                    self.dorecord = false;
                    if self.freq_derived_from_tc {
                        self.samplerate = 1000000.0 / (256.0 - self.timeconst as f64);
                        response.needs_interval_update = true;
                        response.interval_timer_id = self.timer;
                    }
                    self.activedma = 1;
                    let timer_id = self.timer;
                    response.timer_request = Some(TimerRequest {
                        id: timer_id,
                        enabled: true,
                    });
                }
                return;
            }
            0x24 => {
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
                self.freq_derived_from_tc = true;
                self.samplerate = 1000000.0 / (256.0 - value as f64);

                response.needs_interval_update = true;
                response.interval_timer_id = self.timer;
                self.lastcmd = 0;
                return;
            }
            0x41 | 0x42 => {
                if self.writehilo == 0 {
                    self.samplerate = value as f64; // low byte
                    self.writehilo = 1;
                } else {
                    self.samplerate += (value as f64) * 256.0;
                    self.samplerate = self.samplerate.clamp(5000.0, 45000.0);
                    self.writehilo = 0;
                    self.lastcmd = 0;
                    self.stereo = lastcmd == 0x42;
                    self.freq_derived_from_tc = false;
                    response.needs_interval_update = true;
                    response.interval_timer_id = self.timer;
                }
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
                    self.dspenable = 1;
                    self.autoinit = 0;
                    if self.freq_derived_from_tc {
                        self.samplerate = 1000000.0 / (256.0 - self.timeconst as f64);
                        response.needs_interval_update = true;
                        response.interval_timer_id = self.timer;
                    }
                    self.activedma = 1;
                    let timer_id = self.timer;
                    response.timer_request = Some(TimerRequest {
                        enabled: true,
                        id: timer_id,
                    });
                }
                return;
            }
            0x05 | 0x0E => {
                // Argument for undocumented / sample-rate commands — ignore and clear
                self.lastcmd = 0;
                return;
            }
            0x0F => {
                // 0x0F argument consumed; 86Box pushes 0xFF afterwards
                self.put_readbuf(0xFF);
                self.lastcmd = 0;
                return;
            }
            0xE0 => {
                //DSP identification (returns bitwise NOT of data byte)
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(!value);
                self.lastcmd = 0;
                return;
            }
            0xE2 => {
                //DMA identification write
                let mut val: i16 = 0xAA;
                for i in 0..8 {
                    if (value >> i) & 0x01 != 0 {
                        val += CMD_E2_TABLE[i];
                    }
                }
                val += CMD_E2_TABLE[8];
                response.needs_memory_fill = true;
                response.write_value = val as u8;
                self.lastcmd = 0;
                return;
            }
            0xE3 => {
                self.readbuf.clear();
                self.readlen = 0;
                for &b in COPYRIGHT.iter().rev() {
                    self.put_readbuf(b);
                }
                self.put_readbuf(0x00);
                self.lastcmd = 0;
                return;
            }
            0xE4 => {
                //write test register
                self.testreg = value;
                self.lastcmd = 0;
                return;
            }
            0xF9 => {
                let ret = match value {
                    0x0E => 0xFF,
                    0x0F => 0x07,
                    0x37 => 0x38,
                    _ => 0x00,
                };
                self.put_readbuf(ret);
                self.lastcmd = 0;
                return;
            }
            _ => {}
        }

        if self.lastcmd >= 0xB0 && self.lastcmd <= 0xCF {
            self.cmd_arg_buf[self.cmd_arg_idx as usize] = value;
            self.cmd_arg_idx += 1;
            if self.cmd_arg_idx >= 3 {
                self.cmd_arg_idx = 0;
                let cmd = self.lastcmd;
                self.lastcmd = 0;
                let len_lo = self.cmd_arg_buf[1] as u32;
                let len_hi = self.cmd_arg_buf[2] as u32;
                self.dmalen = (len_hi << 8) | len_lo;
                self.dmalen += 1;
                self.dmacount = 0;
                self.silencedsp = 0;
                self.autoinit = if (cmd & 0x04) != 0 { 1 } else { 0 };
                self.dma16bit = cmd >= 0xB0 && cmd <= 0xBF;
                self.stereo = (self.cmd_arg_buf[0] & 0x02) != 0;
                self.dorecord = (cmd & 0x08) != 0;
                self.signed = (self.cmd_arg_buf[0] & 0x10) != 0;
                if self.freq_derived_from_tc {
                    self.samplerate = 1000000.0 / (256.0 - self.timeconst as f64);
                    response.needs_interval_update = true;
                    response.interval_timer_id = self.timer;
                }
                self.activedma = 1;
                response.needs_interval_update = true;
                response.interval_timer_id = self.timer;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
            }
            return;
        }

        match value {
            0x10 => {
                // direct DAC, 8-bit
                self.lastcmd = value;
            }
            0x14 | 0x24 => {
                // DMA DAC, 8-bit
                self.writehilo = 0;
                self.lastcmd = value;
            }
            0x1C | 0x2C => {
                // auto-initialize DMA DAC, 8-bit
                self.writehilo = 0;
                self.dmacount = 0;
                self.silencedsp = 0;
                self.autoinit = 1;
                self.dorecord = value == 0x2C;
                if self.freq_derived_from_tc {
                    self.samplerate = 1000000.0 / (256.0 - self.timeconst as f64);
                    response.needs_interval_update = true;
                    response.interval_timer_id = self.timer;
                }
                self.activedma = 1;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
                self.lastcmd = 0;
                return;
            }
            0x20 => {
                // direct DAC, 8-bit record
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(128);
                self.lastcmd = 0;
                return;
            }
            0x40 => {
                // set time constant
                self.lastcmd = value;
            }
            0x41 => {
                // set sampling rate, mono
                self.writehilo = 0;
                self.stereo = false;
                self.lastcmd = value;
            }
            0x42 => {
                // set sampling rate, stereo
                self.writehilo = 0;
                self.stereo = true;
                self.lastcmd = value;
            }
            0x45 => {
                // QEMU compatible stub
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0xAA);
                self.lastcmd = 0;
                return;
            }
            0x48 => {
                // set DMA block size
                self.writehilo = 0;
                self.lastcmd = value;
            }
            0x80 => {
                // silence DAC
                self.writehilo = 0;
                self.lastcmd = value;
            }
            0x90 | 0x91 => {
                self.highspeed = true;
                self.lastcmd = 0;
                return;
            }
            0xB0..=0xBF | 0xC0..=0xCF => {
                self.lastcmd = value;
                self.cmd_arg_idx = 0;
            }
            0xD0 => {
                // halt DMA operation, 8-bit
                self.activedma = 0;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: timer_id,
                });
                self.lastcmd = 0;
                return;
            }
            0xD1 => {
                // speaker on
                self.dspenable = 1;
                self.silencedsp = 0;
                self.lastcmd = 0;
                return;
            }
            0xD3 => {
                // speaker off — SB16 ignores this
                self.lastcmd = 0;
                return;
            }
            0xD4 => {
                // continue DMA operation, 8-bit
                self.activedma = 1;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
                self.lastcmd = 0;
                return;
            }
            0xD5 => {
                // halt 16-bit DMA
                self.activedma = 0;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: timer_id,
                });
                self.lastcmd = 0;
                return;
            }
            0xD6 => {
                // continue 16-bit DMA
                self.activedma = 1;
                let timer_id = self.timer;
                response.timer_request = Some(TimerRequest {
                    enabled: true,
                    id: timer_id,
                });
                self.lastcmd = 0;
                return;
            }
            0xD8 => {
                // GetSpeaker Status (SB16: always on / dspenable == 1)
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0xFF);
                self.lastcmd = 0;
                return;
            }
            0xD9 => {
                // exit 16-bit auto-init DMA
                self.activedma = 0;
                self.autoinit = 0;
                self.lastcmd = 0;
                return;
            }
            0xDA => {
                // exit auto-initialize DMA operation, 8-bit
                self.activedma = 0;
                self.autoinit = 0;
                self.lastcmd = 0;
                return;
            }
            0x05 => {
                // Undocumented / DIAGNOSE.EXE compatibility — 1 argument
                self.lastcmd = value;
            }
            0x0E | 0x0F => {
                // Set Input/Output Sample Rate (SB16) — 1 argument
                self.lastcmd = value;
            }
            0xE0 => {
                // DSP identification (returns bitwise NOT of data byte)
                self.lastcmd = value;
            }
            0xE1 => {
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(4);
                self.put_readbuf(5);
                self.lastcmd = 0;
                return;
            }
            0xE3 => {
                // Copyright string read (flush existing data, then queue string + NUL terminator)
                self.readbuf.clear();
                self.readlen = 0;
                for &b in COPYRIGHT.iter() {
                    self.put_readbuf(b);
                }
                self.put_readbuf(0x00);
                self.lastcmd = 0;
                return;
            }
            0xE2 => {
                // DMA identification write
                self.lastcmd = value;
            }
            0xE4 => {
                // write test register
                self.lastcmd = value;
            }
            0xE8 => {
                // read test register
                let testreg = self.testreg;
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(testreg);
                self.lastcmd = 0;
                return;
            }
            0xF2 => {
                // trigger 8-bit IRQ
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0xAA);
                response.do_irq = true;
                self.set_irq_pending(false);
                self.lastcmd = 0;
                return;
            }
            0xF3 => {
                // trigger 16-bit IRQ
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0xAA);
                response.do_irq = true;
                self.set_irq_pending(true);
                self.lastcmd = 0;
                return;
            }
            0xF8 => {
                // Undocumented
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0);
                self.lastcmd = 0;
                return;
            }
            0xF9 => {
                self.lastcmd = value;
            }
            0xFA => {
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0x00);
                self.lastcmd = 0;
                return;
            }
            0xFC => {
                self.readbuf.clear();
                self.readlen = 0;
                self.put_readbuf(0x00);
                self.lastcmd = 0;
                return;
            }
            _ => {
                self.lastcmd = 0;
                return;
            }
        }
    }

    fn get_readbuf(&mut self) -> u8 {
        if self.readlen > 0 {
            self.readlen -= 1;
        }
        let val = self.readbuf.pop_front().unwrap_or(self.last_read_byte);
        self.last_read_byte = val;
        val
    }

    fn set_irq_pending(&mut self, is_16bit: bool) {
        if is_16bit {
            self.irq_pending_16bit = true;
            self.mixer_regs[0x82] |= 0x02;
        } else {
            self.irq_pending_8bit = true;
            self.mixer_regs[0x82] |= 0x01;
        }
    }

    fn irq_to_magic(irq: u8) -> u8 {
        match irq {
            2 | 9 => 1,
            5 => 2,
            7 => 4,
            10 => 8,
            _ => 2,
        }
    }
}

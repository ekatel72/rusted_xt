#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::machine::{
    ports::{PortsCalleeId, PortsPair},
    timing::Timing,
};
use crate::types::{Timer, TimerCalleeId, TimerRequest};
use crate::types::{WIN_HEIGHT, WIN_WIDTH};

use core::cmp::{max, min};
use core::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VGAError {
    NotInitialized,
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum VgaMode {
    Text = 0,
    Graphics_8bpp = 1,
    Graphics_4bpp = 2,
    Graphics_2bpp = 3,
    Graphics_1bpp = 4,
}

const BUFFER_SIZE_X: usize = WIN_WIDTH as usize;
const BUFFER_SIZE_Y: usize = WIN_HEIGHT as usize;
const VGA_DAC_MODE_READ: u32 = 0;
const VGA_DAC_MODE_WRITE: u32 = 3;
const VGA_REG_DATA_CURSOR_BEGIN: u32 = 10;
const VGA_REG_DATA_CURSOR_END: u32 = 11;
const NUM_PORTS: usize = 39;
const VGA_FONTBASES: [u32; 8] = [
    0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000,
];

#[derive(Debug)]
pub struct VgaTimingRequest {
    pub interval_update_vals: [(u32, u64); 2usize],
    pub timer_requests: [TimerRequest; 2usize],
    pub intervalfreq_update_val: Option<(u32, f64)>,
}

#[derive(Debug)]
struct VGADAC_t {
    state: u8,
    index: u8,
    step: u8,
    pal: [[u8; 3usize]; 256usize],
}

pub struct Vga {
    lockFPS: f64,
    palette: [[u8; 3usize]; 256usize],
    DAC: VGADAC_t,
    framebuffer: &'static mut [u32],
    dots: u32,
    w: u32,
    h: u32,
    membase: u32,
    memmask: u32,
    dbl: u8,
    crtci: u8,
    crtcd: [u8; 0x19],
    attri: u8,
    attrd: [u8; 0x15],
    attrflipflop: u8,
    attrpal: u8,
    egapal: [u8; 16],
    attr_changed: bool,
    dac_mask: u8,
    subsystem_enable: u8,
    gfxi: u8,
    gfxd: [u8; 0x09],
    seqi: u8,
    seqd: [u8; 0x05],
    misc: u8,
    status1: u8,
    fcr: u8,
    dispon: bool,
    cursor_blink_state: u8,
    wmode: u8,
    rmode: u8,
    shiftmode: u8,
    rotate: u8,
    logicop: u8,
    enableplane: u8,
    readmap: u8,
    chain2_write: u8,
    chain2_read: u8,
    charseta: u8,
    charsetb: u8,
    scandbl: u8,
    latch: [u8; 4],
    RAM: &'static mut [[u8; 65536]; 4],
    hblankstart: u64,
    hblankend: u64,
    hblanklen: u64,
    dispinterval: u64,
    hblankinterval: u64,
    htotal: u64,
    vblankstart: u64,
    vblankend: u64,
    vblanklen: u64,
    vblankinterval: u64,
    frameinterval: u64,
    doRender: bool,
    doBlit: bool,
    targetFPS: f64,
    hblankTimer: u32,
    hblankEndTimer: u32,
    drawTimer: u32,
    curScanline: u16,
    lastw: u32,
    lasth: u32,
    lastFPS: f64,
}

impl Vga {
    pub fn new() -> Vga {
        let framebuffer = vec![0u32; BUFFER_SIZE_Y * BUFFER_SIZE_X];
        let framebuffer: &'static mut [u32] = Box::leak(framebuffer.into_boxed_slice());
        let RAM: &mut [[u8; 65536]; 4] = Box::leak(Box::new([[0; 65536]; 4])); //4 planes
        Vga {
            lockFPS: 0.0,
            palette: [[0; 3usize]; 256usize],
            DAC: VGADAC_t {
                state: 0,
                index: 0,
                step: 0,
                pal: [[0; 3]; 256],
            },
            framebuffer: framebuffer,
            dots: 8,
            w: WIN_WIDTH,
            h: WIN_HEIGHT,
            membase: 0,
            memmask: 0,
            dbl: 0,
            crtci: 0,
            crtcd: [0; 0x19],
            attri: 0,
            attrd: [0; 0x15],
            attrflipflop: 0,
            attrpal: 0x20,
            egapal: [0; 16],
            attr_changed: false,
            dac_mask: 0xFF,
            subsystem_enable: 1,
            gfxi: 0,
            gfxd: [0; 0x09],
            seqi: 0,
            seqd: [0; 0x05],
            misc: 0,
            status1: 0,
            fcr: 0,
            dispon: true,
            cursor_blink_state: 0,
            wmode: 0,
            rmode: 0,
            shiftmode: 0,
            rotate: 0,
            logicop: 0,
            enableplane: 0,
            readmap: 0,
            chain2_write: 0,
            chain2_read: 0,
            charseta: 0,
            charsetb: 0,
            scandbl: 0,
            latch: [0; 4],
            RAM,
            hblankstart: 0,
            hblankend: 0,
            hblanklen: 0,
            dispinterval: 0,
            hblankinterval: 0,
            htotal: 0,
            vblankstart: 0,
            vblankend: 0,
            vblanklen: 0,
            vblankinterval: 0,
            frameinterval: 0,
            doRender: false,
            doBlit: false,
            targetFPS: 60.0,
            hblankTimer: 0,
            hblankEndTimer: 0,
            drawTimer: 0,
            curScanline: 0,
            lastw: 0,
            lasth: 0,
            lastFPS: 0.0,
        }
    }

    pub fn port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = 0x3B4;
        let range = start..(start + NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::VgaReadPort);
        let write8_pair: PortsPair = (range, PortsCalleeId::VgaWritePort);
        (read8_pair, write8_pair)
    }

    pub fn init(&mut self, timing: &mut Timing) {
        {
            let color = self.color(0);
            for y in 0..WIN_HEIGHT as usize {
                for x in 0..WIN_WIDTH as usize {
                    let idx = y * BUFFER_SIZE_X + x;
                    self.framebuffer[idx] = color;
                }
            }
        }

        let lockFPS = self.lockFPS;
        if lockFPS >= 1.0 {
            self.targetFPS = lockFPS;
        }
        let targetFPS = self.targetFPS;
        let timer = Timer {
            interval: 4,
            previous: 0,
            callee_id: TimerCalleeId::VgaBlink,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
        let timer = Timer {
            interval: targetFPS as u64,
            previous: 0,
            callee_id: TimerCalleeId::VgaDraw,
            enabled: true,
            hz: 0,
        };
        let drawTimer = timing.add_timer(timer);
        let timer = Timer {
            interval: 10000,
            previous: 0,
            callee_id: TimerCalleeId::VgaHBlink,
            enabled: true,
            hz: 0,
        }; //nonsense frequency values to begin with is fine
        let hblankTimer = timing.add_timer(timer);
        let timer = Timer {
            interval: 100,
            previous: 0,
            callee_id: TimerCalleeId::VgaHBlinkEnd,
            enabled: true,
            hz: 0,
        }; //same here
        let hblankEndTimer = timing.add_timer(timer);
        {
            self.drawTimer = drawTimer;
            self.hblankTimer = hblankTimer;
            self.hblankEndTimer = hblankEndTimer;
            self.curScanline = 0;
        }
    }

    pub fn set_lockFPS(&mut self, fps: f64) {
        self.lockFPS = fps;
    }

    pub fn render(&mut self) {
        let doRender = self.doRender;
        let w = self.w;
        let h = self.h;
        if doRender || self.attr_changed {
            if w == 0 || h == 0 {
                self.doRender = false;
                self.attr_changed = false;
                return;
            }
            let end_x = w.wrapping_sub(1);
            let end_y = h.wrapping_sub(1);
            self.update(0, 0, end_x, end_y);
            self.doRender = false;
            self.attr_changed = false;
        }
    }

    pub fn texture_data(&mut self) -> Option<(&[u32], usize, u32, u32)> {
        let doBlit = self.doBlit;
        if doBlit {
            self.doBlit = false;
            let pixels = &self.framebuffer;
            let w = self.w;
            let h = self.h;
            if w == 0 || h == 0 {
                return None;
            }
            return Some((pixels, (BUFFER_SIZE_X * size_of::<u32>()) as usize, w, h));
        }
        None
    }

    pub fn writeport(
        &mut self,
        timing_freq: f64,
        portnum: u16,
        value: u8,
    ) -> Option<VgaTimingRequest> {
        let misc = self.misc;
        let mut req: Option<VgaTimingRequest> = None;
        match portnum {
            0x3B4 => {
                if (misc & 1) == 0 {
                    self.writecrtci(value);
                }
            }
            0x3B5 => {
                if (misc & 1) == 0 {
                    req = self.writecrtcd(timing_freq, value);
                }
            }
            0x3C0 | 0x3C1 => {
                if self.attrflipflop == 0 {
                    self.attri = value & 0x1F;
                    self.attrpal = value & 0x20;
                } else {
                    let attri = self.attri as usize;
                    if attri < self.attrd.len() {
                        let old_value = self.attrd[attri];
                        if old_value != value {
                            self.attrd[attri] = value;
                            match attri {
                                0x00..=0x0F | 0x14 => {
                                    self.recalc_egapal();
                                }
                                0x10 => {
                                    // Mode Control: affects palette resolution AND timing
                                    self.recalc_egapal();
                                    req = Some(self.updateScanlineTiming(timing_freq));
                                }
                                0x11..=0x13 => {
                                    // Overscan / Color Plane Enable / Horizontal Pixel Pan
                                    self.attr_changed = true;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                self.attrflipflop ^= 1;
            }
            0x3C3 => {
                self.subsystem_enable = value & 1;
            }
            0x3C6 => {
                self.dac_mask = value;
            }
            0x3C7 => {
                self.DAC.state = VGA_DAC_MODE_READ as u8;
                self.DAC.index = value & self.dac_mask;
                self.DAC.step = 0;
            }
            0x3C8 => {
                self.DAC.state = VGA_DAC_MODE_WRITE as u8;
                self.DAC.index = value & self.dac_mask;
                self.DAC.step = 0;
            }
            0x3C9 => {
                let idx = self.DAC.index as usize;
                let step = self.DAC.step as usize;
                let p_len = self.DAC.pal.len();
                let p0_len = self.DAC.pal[0].len();
                if idx < p_len && step < p0_len {
                    self.DAC.pal[idx][step] = value & 0x3f;
                }
                self.DAC.step += 1;
                let step = self.DAC.step;
                if step == 3 {
                    let p0 = self.DAC.pal[idx][0];
                    let p1 = self.DAC.pal[idx][1];
                    let p2 = self.DAC.pal[idx][2];
                    self.palette[idx][0] = Self::calc_6to8(p0);
                    self.palette[idx][1] = Self::calc_6to8(p1);
                    self.palette[idx][2] = Self::calc_6to8(p2);
                    self.DAC.step = 0;
                    let idx1 = self.DAC.index.wrapping_add(1);
                    self.DAC.index = idx1;
                }
            }
            0x3C2 => {
                let old_misc = self.misc;
                self.misc = value;
                if (old_misc & 0x04) != (value & 0x04) {
                    req = Some(self.updateScanlineTiming(timing_freq));
                }
            }
            0x3C4 => {
                self.seqi = value & 0x1F;
            }
            0x3C5 => {
                let seqi = self.seqi as usize;
                if seqi < 0x05 {
                    self.seqd[seqi] = value;
                    match seqi {
                        0x01 => {
                            self.dots = if (value & 0x01) != 0 { 8 } else { 9 };
                            self.dbl = if (value & 0x08) != 0 { 1 } else { 0 };
                            req = Some(self.calcscreensize(timing_freq));
                        }
                        0x02 => self.enableplane = value & 0x0F,
                        0x03 => {
                            self.charseta = (value & 0x03) | ((value & 0x10) >> 2);
                            self.charsetb = ((value & 0x0C) >> 2) | ((value & 0x20) >> 3);
                        }
                        0x04 => self.chain2_write = if (value & 0x04) == 0 { 1 } else { 0 },
                        _ => {}
                    }
                }
            }
            0x3CE => {
                self.gfxi = value & 0x1F;
            }
            0x3CF => {
                let gfxi = self.gfxi as usize;
                if gfxi < 0x09 {
                    self.gfxd[gfxi] = value;
                    match gfxi {
                        0x02 => self.gfxd[2] = value, //colorcompare
                        0x03 => {
                            self.rotate = value & 7;
                            self.logicop = (value >> 3) & 3;
                        }
                        0x04 => {
                            self.readmap = value & 3;
                        }
                        0x05 => {
                            self.wmode = value & 3;
                            self.rmode = (value >> 3) & 1;
                            self.shiftmode = (value >> 5) & 3;
                            self.chain2_read = value & 0x10;
                        }
                        0x06 => {
                            self.calcmemorymap();
                        }
                        0x07 => self.gfxd[7] = value, //colournocare
                        _ => {}
                    }
                }
            }
            0x3D4 => {
                if (misc & 1) == 1 {
                    self.writecrtci(value);
                }
            }
            0x3D5 => {
                if (misc & 1) == 1 {
                    req = self.writecrtcd(timing_freq, value);
                }
            }
            0x3DA => self.fcr = value,
            _ => {}
        }
        req
    }

    pub fn readport(&mut self, portnum: u16) -> u8 {
        let misc = self.misc;
        let ret = match portnum {
            0x3B4 => {
                if (misc & 1) == 0 {
                    return self.readcrtci();
                }
                0xFF
            }
            0x3B5 => {
                if (misc & 1) == 0 {
                    return self.readcrtcd();
                }
                0xFF
            }
            0x3C0 => self.attri | self.attrpal,
            0x3C1 => {
                let attri = self.attri;
                if attri < 0x15 {
                    return self.attrd[attri as usize];
                }
                0xFF
            }
            0x3C2 => {
                let r = self.palette[0][0] as u16;
                let g = self.palette[0][1] as u16;
                let b = self.palette[0][2] as u16;
                if (r + g + b) >= 0x4e {
                    0
                } else {
                    0x10
                }
            }
            0x3C3 => return self.subsystem_enable,
            0x3C4 => return self.seqi,
            0x3C6 => return self.dac_mask,
            0x3C5 => {
                let seqi = self.seqi as usize;
                if seqi < 0x05 {
                    return self.seqd[seqi];
                }
                0xFF
            }
            0x3C7 => return self.DAC.state,
            0x3C8 => return self.DAC.index,
            0x3C9 => {
                let idx = min(255, self.DAC.index as usize);
                let stp = min(2, self.DAC.step as usize);

                let value = self.DAC.pal[idx][stp];
                self.DAC.step += 1;
                let step = self.DAC.step;
                if step >= 3 {
                    self.DAC.step = 0;
                    let index1 = self.DAC.index.wrapping_add(1);
                    self.DAC.index = index1;
                }
                value
            }
            0x3CA => return self.fcr,
            0x3CC => return misc,
            0x3CE => return self.gfxi,
            0x3CF => {
                let gfxi = self.gfxi as usize;
                match gfxi {
                    0xF8 => self.latch[0],
                    0xF9 => self.latch[1],
                    0xFA => self.latch[2],
                    0xFB => self.latch[3],
                    _ => {
                        let idx = min(gfxi & 0xF, self.gfxd.len() - 1);
                        return self.gfxd[idx];
                    }
                }
            }
            0x3D4 => {
                if (misc & 1) == 1 {
                    return self.readcrtci();
                }
                0xFF
            }
            0x3D5 => {
                if (misc & 1) == 1 {
                    return self.readcrtcd();
                }
                0xFF
            }
            0x3DA => {
                self.attrflipflop = 0; //because VGA is weird
                if (self.status1 & 0x01) != 0 {
                    self.status1 &= !0x30;
                } else {
                    self.status1 ^= 0x30;
                }
                if (self.fcr & 0x08) != 0 && self.dispon {
                    self.status1 | 0x08
                } else {
                    self.status1
                }
            }
            _ => 0xFF,
        };
        ret
    }

    pub fn writememory(&mut self, addr: u32, value: u8) -> Result<(), VGAError> {
        if (self.misc & 0x02) == 0 {
            return Err(VGAError::NotInitialized); //RAM writes are disabled
        }

        let mut addr = (addr as usize).wrapping_sub(0xA0000);
        let membase = self.membase as usize;
        let memmask = self.memmask as usize;
        addr = addr.wrapping_sub(membase) & memmask;
        let gfxd05 = self.gfxd[0x05];
        if (gfxd05 & 0x10) != 0 {
            //host odd/even mode (text)
            self.RAM[addr & 1][addr >> 1] = value;
            return Ok(());
        }
        let seqd04 = self.seqd[0x04];
        if (seqd04 & 0x08) != 0 {
            //chain-4
            self.RAM[addr & 3][addr >> 2] = value;
            return Ok(());
        }
        let mut enableplane = self.enableplane;
        if self.chain2_write != 0 {
            // chain2 (odd/even write addressing via sequencer)
            // Adjust plane mask based on address parity and transform address
            enableplane &= (0x05u8 << (addr & 1)) as u8;
            addr = (addr & !1usize) >> 1;
        }

        let wmode = self.wmode;
        match wmode {
            0 => {
                for plane in 0..4 {
                    if (enableplane & (1 << plane)) != 0 {
                        //are we allowed to write to this plane?
                        let gfxd00 = self.gfxd[0x00];
                        let gfxd01 = self.gfxd[0x01];
                        let gfxd08 = self.gfxd[0x08];
                        let temp = if (gfxd01 & (1 << plane)) != 0 {
                            //test enable set/reset bit for plane
                            if (gfxd00 & (1 << plane)) != 0 {
                                0xFF
                            } else {
                                0x00
                            } //set/reset expansion as source data
                        } else {
                            //host data as source
                            self.dorotate(value)
                        };

                        let latch = self.latch[plane as usize];
                        let temp = self.dologic(temp, latch);
                        let temp = (temp & gfxd08) | (latch & (!gfxd08));
                        self.RAM[plane as usize][addr] = temp;
                    }
                }
            }
            1 => {
                for plane in 0..4 {
                    if (enableplane & (1 << plane)) != 0 {
                        let latch = self.latch[plane as usize];
                        self.RAM[plane as usize][addr as usize] = latch;
                    }
                }
            }
            2 => {
                for plane in 0..4 {
                    if (enableplane & (1 << plane)) != 0 {
                        let temp = if (value & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let latch = self.latch[plane as usize];
                        let gfxd08 = self.gfxd[0x08];
                        let temp = self.dologic(temp, latch);
                        let temp = (temp & gfxd08) | (latch & (!gfxd08));
                        self.RAM[plane as usize][addr as usize] = temp;
                    }
                }
            }
            3 => {
                for plane in 0..4 {
                    if (enableplane & (1 << plane)) != 0 {
                        let gfxd00 = self.gfxd[0x00];
                        let gfxd08 = self.gfxd[0x08];
                        let temp = if (gfxd00 & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let temp = (self.dorotate(value) & gfxd08) | (temp & (!gfxd08)); //bit mask logic
                        self.RAM[plane as usize][addr as usize] = temp;
                    }
                }
            }
            _ => {}
        }
        return Ok(());
    }

    pub fn readmemory(&mut self, addr: u32) -> u8 {
        let mut addr = (addr as usize).wrapping_sub(0xA0000);
        let membase = self.membase as usize;
        let memmask = self.memmask as usize;
        addr = addr.wrapping_sub(membase) & memmask;

        let seqd04 = self.seqd[0x04];
        if (seqd04 & 0x08) != 0 {
            //chain-4
            return self.RAM[addr & 3][addr >> 2];
        }
        if self.chain2_read != 0 {
            //host odd/even mode (text)
            return self.RAM[addr & 1][addr >> 1];
        }

        let r0 = self.RAM[0][addr];
        let r1 = self.RAM[1][addr];
        let r2 = self.RAM[2][addr];
        let r3 = self.RAM[3][addr];
        self.latch[0] = r0;
        self.latch[1] = r1;
        self.latch[2] = r2;
        self.latch[3] = r3;

        let rmode = self.rmode;
        if rmode == 0 {
            let readmap = self.readmap as usize;
            let rlen = self.RAM.len();
            if readmap < rlen {
                return self.RAM[readmap][addr];
            }
        }

        let gfxd02 = self.gfxd[0x02];
        let gfxd07 = self.gfxd[0x07];
        let mut ret: u8 = 0;
        for plane in 0..4 {
            if (gfxd07 & (1 << plane)) != 0 {
                //color don't care bit check
                if (self.RAM[plane as usize][addr] & 0x0F) == (gfxd02 & 0x0F) {
                    //compare RAM value with color compare register
                    ret |= 1 << plane; //set bit if true
                }
            }
        }
        ret
    }

    pub fn blinkCallback(&mut self) {
        self.cursor_blink_state ^= 1;
    }

    pub fn hblankCallback(&mut self) -> Option<TimerRequest> {
        self.status1 |= 0x01;
        let curScanline1 = self.curScanline.wrapping_add(1);
        self.curScanline = curScanline1;
        let curScanline = self.curScanline as u64;
        let vblankstart = self.vblankstart;
        let vblankend = self.vblankend;
        if curScanline == vblankstart {
            self.status1 |= 0x08;
            self.dispon = false;
        } else if curScanline == vblankend {
            self.curScanline = 0;
            self.status1 &= 0xF7;
            self.dispon = true;
        }
        let hblankEndTimer = self.hblankEndTimer;
        Some(TimerRequest {
            enabled: true,
            id: hblankEndTimer,
        })
    }

    pub fn hblankEndCallback(&mut self) -> Option<TimerRequest> {
        self.status1 &= 0xFE;
        let hblankEndTimer = self.hblankEndTimer;
        Some(TimerRequest {
            enabled: false,
            id: hblankEndTimer,
        })
    }

    pub fn drawCallback(&mut self) {
        self.doRender = true;
        self.doBlit = true;
    }

    fn updateScanlineTiming(&mut self, timing_freq: f64) -> VgaTimingRequest {
        let pixelclock: f64;
        let (misc, crtcd00, crtcd02, crtcd03, crtcd06, crtcd07, crtcd10, dots) = {
            let misc = self.misc;
            let crtcd00 = self.crtcd[0x00] as u64;
            let crtcd02 = self.crtcd[0x02] as u64;
            let crtcd03 = self.crtcd[0x03] as u64;
            let crtcd06 = self.crtcd[0x06] as u64;
            let crtcd07 = self.crtcd[0x07] as u64;
            let crtcd10 = self.crtcd[0x10] as u64;
            let dots = self.dots as u64;
            (
                misc, crtcd00, crtcd02, crtcd03, crtcd06, crtcd07, crtcd10, dots,
            )
        };
        if (misc & 0x04) != 0 {
            //pixel clock select
            pixelclock = 28322000.0;
        } else {
            pixelclock = 25175000.0;
        }
        let (hblankstart, hblankend) = {
            self.hblankstart = crtcd02 * dots;
            self.hblankend = (crtcd02 * dots) + (((crtcd03 & 0x1F) + 1) * dots);
            let hblankstart = self.hblankstart;
            let hblankend = self.hblankend;
            (hblankstart, hblankend)
        };
        let (vblankend, vblankstart) = {
            self.hblanklen = hblankend.wrapping_sub(hblankstart);
            self.vblankstart = crtcd10 | (crtcd07 & 0x04) << 6 | (crtcd07 & 0x80) << 2;
            self.vblankend = crtcd06 | (crtcd07 & 0x01) << 8 | (crtcd07 & 0x20) << 4;
            let vblankstart = self.vblankstart;
            let vblankend = self.vblankend;
            (vblankend, vblankstart)
        };
        let (vblanklen, hblanklen, htotal) = {
            self.vblanklen = vblankend.wrapping_sub(vblankstart);
            self.htotal = crtcd00;
            self.targetFPS = pixelclock / ((crtcd00 as f64 + 5.0) * dots as f64 * vblankend as f64);
            let hblanklen = self.hblanklen;
            (vblankend.wrapping_sub(vblankstart), hblanklen, crtcd00)
        };

        let pixelclock_ratio = timing_freq / pixelclock; //get ratio of pixel clock vs our timer frequency for interval calculations
        {
            self.dispinterval = ((htotal as f64 + 5.0) * dots as f64 * pixelclock_ratio) as u64;
            self.hblankinterval = (hblanklen as f64 * pixelclock_ratio) as u64;
            self.vblankinterval = (hblankend as f64 * vblanklen as f64 * pixelclock_ratio) as u64;
            self.frameinterval = (hblankend as f64 * vblankend as f64 * pixelclock_ratio) as u64;

            let lastw = self.lastw;
            let w = self.w;
            let lasth = self.lasth;
            let h = self.h;
            let lastFPS = self.lastFPS;
            let targetFPS = self.targetFPS;
            if (lastw != w) || (lasth != h) || (lastFPS != targetFPS) {
                self.lastw = w;
                self.lasth = h;
                self.lastFPS = targetFPS;
            }
        }

        let mut req = VgaTimingRequest {
            interval_update_vals: [
                (self.hblankTimer, self.dispinterval),
                (self.hblankEndTimer, self.hblankinterval),
            ],
            intervalfreq_update_val: None,
            timer_requests: [
                TimerRequest {
                    enabled: true,
                    id: self.hblankTimer,
                },
                TimerRequest {
                    enabled: false,
                    id: self.hblankEndTimer,
                },
            ],
        };
        if self.lockFPS == 0.0 {
            req.intervalfreq_update_val = Some((self.drawTimer, self.targetFPS));
        }
        req
    }

    fn writecrtcd(&mut self, timing_freq: f64, value: u8) -> Option<VgaTimingRequest> {
        let crtci = self.crtci as usize;
        let mut req: Option<VgaTimingRequest> = None;
        if crtci > 0x18 {
            return req;
        }
        self.crtcd[crtci] = value;

        match crtci {
            0x01 | 0x12 | 0x07 => {
                req = Some(self.calcscreensize(timing_freq));
            }
            // 0x09 => {
            //    self.scandbl = value & 0x1F; //(value & 0x80) ? 1 : 0;
            //    self.calcscreensize(timing_freq);
            // },
            _ => {}
        }
        req
    }

    fn calcscreensize(&mut self, timing_freq: f64) -> VgaTimingRequest {
        let (crtcd01, crtcd05, crtcd07, crtcd12, dots) = {
            let crtcd01 = self.crtcd[0x01] as u32;
            let crtcd05 = self.crtcd[0x05] as u32;
            let crtcd07 = self.crtcd[0x07] as u32;
            let crtcd12 = self.crtcd[0x12] as u32;
            let dots = self.dots;
            (crtcd01, crtcd05, crtcd07, crtcd12, dots)
        };
        {
            self.w = (1u32)
                .wrapping_add(crtcd01)
                .wrapping_sub((crtcd05 & 0x60) >> 5)
                .wrapping_mul(dots);
            self.h = (1 + crtcd12)
                | (if (crtcd07 & 2) != 0 { 0x100 } else { 0 })
                | (if (crtcd07 & 64) != 0 { 0x200 } else { 0 });
        }

        let (shiftmode, seqd01) = {
            let shiftmode = self.shiftmode;
            let seqd01 = self.seqd[0x01];
            (shiftmode, seqd01)
        };
        if ((shiftmode & 0x20) == 0) && (seqd01 & 0x08) != 0 {
            self.w <<= 1;
        }
        self.updateScanlineTiming(timing_freq)
    }

    fn color(&self, c: u32) -> u32 {
        if c >= 256 {
            return 0;
        }
        let r = (self.palette[c as usize][0] as u32) << 24;
        let g = (self.palette[c as usize][1] as u32) << 16;
        let b = (self.palette[c as usize][2] as u32) << 8;
        r | g | b | 0xFF
    }

    fn recalc_egapal(&mut self) {
        let attrd10 = self.attrd[0x10];
        let attrd14 = self.attrd[0x14];
        for i in 0..16 {
            let mut color = self.attrd[i];
            if (attrd10 & 0x80) != 0 {
                // Palette Address Source bit7: P5,P4 replacement mode
                color = (color & 0xCF) | ((attrd14 & 3) << 4);
            } else {
                color |= attrd14 << 4;
            }
            self.egapal[i] = color;
        }
        self.attr_changed = true;
    }

    fn dorotate(&self, v: u8) -> u8 {
        let v = v as u32;
        let rot = self.rotate;
        ((v >> rot) | (v << (8 - rot))) as u8
    }

    fn calcmemorymap(&mut self) {
        let gfxd06 = self.gfxd[0x06];
        match gfxd06 & 0x0C {
            0x00 => {
                //0xA0000 - 0xBFFFF (128 KB)
                self.membase = 0x00000;
                self.memmask = 0x1FFFF; // 128KB mask
            }
            0x04 => {
                //0xA0000 - 0xAFFFF (64 KB)
                self.membase = 0x00000;
                self.memmask = 0xFFFF;
            }
            0x08 => {
                //0xB0000 - 0xB7FFF (32 KB)
                self.membase = 0x10000;
                self.memmask = 0x7FFF;
            }
            0x0C => {
                //0xB8000 - 0xBFFFF (32 KB)
                self.membase = 0x18000;
                self.memmask = 0x7FFF;
            }
            _ => {}
        }
    }

    fn readcrtci(&self) -> u8 {
        self.crtci
    }

    fn readcrtcd(&self) -> u8 {
        if self.crtci < 0x19 {
            self.crtcd[self.crtci as usize]
        } else {
            0xFF
        }
    }

    fn writecrtci(&mut self, value: u8) {
        self.crtci = value & 0x1F;
    }

    fn dologic(&self, value: u8, latch: u8) -> u8 {
        match self.logicop {
            0 => value,
            1 => value & latch,
            2 => value | latch,
            _ => value ^ latch,
        }
    }

    fn textmode_update(&mut self, start_x: u32, end_x: u32, start_y: u32, end_y: u32) {
        let dbl = self.dbl;
        let dots = self.dots;
        let crtcd0A = self.crtcd[0x0A];
        let hchars = if dbl != 0 { 40 } else { 80 };
        let divx = max(1, if dbl != 0 { dots * 2 } else { dots });
        let cursorenable = if (crtcd0A & 0x20) != 0 { 0 } else { 1 };
        let fontbase_a = VGA_FONTBASES[(self.charseta as usize) & 0x07];
        let fontbase_b = VGA_FONTBASES[(self.charsetb as usize) & 0x07];
        // let dup9 = if (self.attrd[0x10] & 0x04) != 0 { 0 } else { 1 };
        let dup9 = 1;
        self.scandbl = 0;

        let crtcd0E = self.crtcd[0x0E] as u32;
        let crtcd0F = self.crtcd[0x0F] as u32;
        let cursorloc = (crtcd0E << 8) | crtcd0F;

        let crtcd0C = self.crtcd[0x0C] as u32;
        let crtcd0D = self.crtcd[0x0D] as u32;
        let startaddr = (crtcd0C << 8) | crtcd0D;

        let crtcd09 = self.crtcd[0x09] as u32;
        let cursor_x = cursorloc % hchars;
        let cursor_y = cursorloc / hchars;
        for scy in start_y..=end_y {
            let maxscan: u32 = (crtcd09 & 0x1F) + 1;
            let y = scy / maxscan;
            for scx in start_x..=end_x {
                let x = scx / divx;
                let addr = startaddr + (y * hchars) + x;
                let cc = self.RAM[0][addr as usize];
                let attr = self.RAM[1][addr as usize];
                let blink = (attr & 0x80) != 0;
                let fontbase = if (attr & 0x08) != 0 {
                    fontbase_b
                } else {
                    fontbase_a
                };
                let mut fontdata =
                    self.RAM[2][fontbase as usize + (cc as usize * 32) + (scy % maxscan) as usize];
                let dots = max(1, dots);
                let mut charcolumn: u32 = (scx >> (if dbl != 0 { 1 } else { 0 })) % dots;
                if dup9 != 0 && (charcolumn == 0) && (cc >= 0xC0) && (cc <= 0xDF) {
                    charcolumn = 1;
                }
                fontdata = (fontdata.wrapping_shr((dots - 1) - charcolumn)) & 1;
                let begin = self.crtcd[VGA_REG_DATA_CURSOR_BEGIN as usize];
                let end = self.crtcd[VGA_REG_DATA_CURSOR_END as usize];
                let b_state = self.cursor_blink_state;
                if (y == cursor_y)
                    && (x == cursor_x)
                    && ((scy % 16) as u8 >= (begin & 31))
                    && ((scy % 16) as u8 <= (end & 31))
                    && b_state != 0
                    && cursorenable != 0
                {
                    let fg_idx = (attr as usize) & 0x0F;
                    let mut color32: u32 = self.egapal[fg_idx] as u32;
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        self.framebuffer[idx] = color32;
                    }
                } else {
                    if blink && self.cursor_blink_state == 0 {
                        fontdata = 0; //all pixels in character get background color if blink attribute set and blink visible state is false
                    }
                    let pal_idx = if fontdata != 0 {
                        (attr as usize) & 0x0F
                    } else {
                        (attr as usize >> 4) & 0x0F
                    };
                    let mut color32: u32 = self.egapal[pal_idx] as u32;
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        self.framebuffer[idx] = color32;
                    }
                }
            }
        }
    }

    fn update(&mut self, start_x: u32, start_y: u32, end_x: u32, end_y: u32) {
        if (self.attrd[0x10] & 1) == 0 {
            //graphics mode disable
            self.textmode_update(start_x, end_x, start_y, end_y);
            return;
        }

        let shiftmode = self.shiftmode;
        let crtcd09 = self.crtcd[0x09];
        let (xscanpixels, yscanpixels) = if (shiftmode & 0x02) != 0 {
            (2, (crtcd09 as u32 & 0x1F) + 1)
        } else {
            (
                if (self.seqd[0x01] & 0x08) != 0 { 2 } else { 1 },
                if (crtcd09 & 0x80) != 0 { 2 } else { 1 },
            )
        };
        let (mode, pixelsperbyte): (VgaMode, u32) = match shiftmode {
            0x00 => {
                if (self.attrd[0x12] & 0x0F) == 0x01 {
                    (VgaMode::Graphics_1bpp, 8)
                } else {
                    (VgaMode::Graphics_4bpp, 8)
                }
            }
            0x01 => (VgaMode::Graphics_2bpp, 4),
            0x02 | 0x03 => (VgaMode::Graphics_8bpp, 1),
            _ => (VgaMode::Text, 1),
        };
        let xstride = (self.w / xscanpixels) / pixelsperbyte;
        let crtcd0C = self.crtcd[0x0C] as u32;
        let crtcd0D = self.crtcd[0x0D] as u32;
        let startaddr = (crtcd0C << 8) | crtcd0D;
        match mode {
            VgaMode::Graphics_8bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let y = scy / yscanpixels;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr = ((y * xstride) + x) & 0xFFFF;
                        let plane = (addr & 3) as usize;
                        addr = (addr >> 2) + startaddr;
                        let cc = self.RAM[plane][(addr & 0xFFFF) as usize];
                        let color32 = self.color(cc as u32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.framebuffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_4bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let y = scy / yscanpixels;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr = ((y * xstride) + (x / 8)) & 0xFFFF;
                        addr = addr + startaddr;
                        let shift = 7 - (x & 7);
                        let cnt = (addr & 0xFFFF) as usize;
                        let mut cc = (self.RAM[0][cnt] >> shift) & 1;
                        cc |= ((self.RAM[1][cnt] >> shift) & 1) << 1;
                        cc |= ((self.RAM[2][cnt] >> shift) & 1) << 2;
                        cc |= ((self.RAM[3][cnt] >> shift) & 1) << 3;
                        let color32 = self.color(self.egapal[(cc & 0x0F) as usize] as u32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.framebuffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_2bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let mut y = scy / yscanpixels;
                    let isodd = y & 1;
                    y >>= 1;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr =
                            ((8192 * isodd) + (y * xstride) + (x / pixelsperbyte)) & 0xFFFF;
                        addr = addr + startaddr;
                        let shift = (3 - (x & 3)) << 1;
                        let cc = (self.RAM[(addr & 1) as usize][(addr >> 1) as usize] >> shift) & 3;
                        let color32 = self.color(self.egapal[(cc & 0x0F) as usize] as u32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.framebuffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_1bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let mut y = scy / yscanpixels;
                    let isodd = y & 1;
                    y >>= 1;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr =
                            ((8192 * isodd) + (y * xstride) + (x / pixelsperbyte)) & 0xFFFF;
                        addr = addr + startaddr;
                        let shift = 7 - (x & 7);
                        let cc = (self.RAM[0][addr as usize] >> shift) & 1;
                        let color32: u32 = if cc != 0 { 0xFFFFFFFF } else { 0x00000000 };
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.framebuffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn calc_6to8(val: u8) -> u8 {
        (val << 2) | (val >> 4)
    }
}

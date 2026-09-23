use crate::machine::{
    ports::{PortsCalleeId, PortsPair},
    timing::Timing,
};
use crate::types::{Timer, TimerCalleeId, TimerRequest};
use crate::types::{WIN_HEIGHT, WIN_WIDTH};

use core::cmp::{max, min};
use core::mem::size_of;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VgaError {
    NotInitialized,
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum VgaMode {
    Text = 0,
    Graphics8Bpp = 1,
    Graphics4Bpp = 2,
    Graphics2Bpp = 3,
    Graphics1Bpp = 4,
}

const BUFFER_SIZE_X: usize = WIN_WIDTH as usize;
const BUFFER_SIZE_Y: usize = WIN_HEIGHT as usize;
const VGA_DAC_MODE_READ: u32 = 0;
const VGA_DAC_MODE_WRITE: u32 = 3;
const VGA_REG_DATA_CURSOR_BEGIN: u32 = 10;
const VGA_REG_DATA_CURSOR_END: u32 = 11;
const NUM_PORTS: usize = 39;
const FONT_BASES: [u32; 8] = [
    0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000,
];

#[derive(Debug)]
pub struct VgaTimingRequest {
    pub interval_update_values: [(u32, u64); 2usize],
    pub timer_requests: [TimerRequest; 2usize],
    pub interval_freq_update_value: Option<(u32, f64)>,
}

#[derive(Debug)]
struct VgaDac {
    state: u8,
    index: u8,
    step: u8,
    palette: [[u8; 3usize]; 256usize],
}

pub struct Vga {
    fps_lock: f64,
    palette: [[u8; 3usize]; 256usize],
    dac: VgaDac,
    frame_buffer: &'static mut [u32],
    dots: u32,
    width: u32,
    height: u32,
    membase: u32,
    memmask: u32,
    double_width: u8,
    crtc_index: u8,
    crtc_data: [u8; 0x19],
    attr_index: u8,
    attr_data: [u8; 0x15],
    attr_flip_flop: u8,
    attr_palette: u8,
    ega_palette: [u8; 16],
    attr_changed: bool,
    dac_mask: u8,
    subsystem_enabled: u8,
    gfx_index: u8,
    gfx_data: [u8; 0x09],
    seq_index: u8,
    seq_data: [u8; 0x05],
    misc: u8,
    status1: u8,
    fcr: u8,
    display_enabled: bool,
    cursor_blink_state: u8,
    write_mode: u8,
    read_mode: u8,
    shift_mode: u8,
    rotate: u8,
    logic_op: u8,
    enabled_plane_mask: u8,
    read_plane: u8,
    chain2_write: u8,
    chain2_read: u8,
    charset_a: u8,
    charset_b: u8,
    scan_double: u8,
    latch: [u8; 4],
    ram: &'static mut [[u8; 65536]; 4],
    hblank_start: u64,
    hblank_end: u64,
    hblank_len: u64,
    disp_interval: u64,
    hblank_interval: u64,
    h_total: u64,
    vblank_start: u64,
    vblank_end: u64,
    vblank_len: u64,
    vblank_interval: u64,
    frame_interval: u64,
    should_render: bool,
    should_blit: bool,
    target_fps: f64,
    hblank_timer: u32,
    hblank_end_timer: u32,
    draw_timer: u32,
    curr_scan_line: u16,
    last_w: u32,
    last_h: u32,
    last_fps: f64,
}

impl Vga {
    pub fn new() -> Vga {
        let frame_buffer = vec![0u32; BUFFER_SIZE_Y * BUFFER_SIZE_X];
        let frame_buffer: &'static mut [u32] = Box::leak(frame_buffer.into_boxed_slice());
        let ram: &mut [[u8; 65536]; 4] = Box::leak(Box::new([[0; 65536]; 4])); //4 planes
        Vga {
            fps_lock: 0.0,
            palette: [[0; 3usize]; 256usize],
            dac: VgaDac {
                state: 0,
                index: 0,
                step: 0,
                palette: [[0; 3]; 256],
            },
            frame_buffer,
            dots: 8,
            width: WIN_WIDTH,
            height: WIN_HEIGHT,
            membase: 0,
            memmask: 0,
            double_width: 0,
            crtc_index: 0,
            crtc_data: [0; 0x19],
            attr_index: 0,
            attr_data: [0; 0x15],
            attr_flip_flop: 0,
            attr_palette: 0x20,
            ega_palette: [0; 16],
            attr_changed: false,
            dac_mask: 0xFF,
            subsystem_enabled: 1,
            gfx_index: 0,
            gfx_data: [0; 0x09],
            seq_index: 0,
            seq_data: [0; 0x05],
            misc: 0,
            status1: 0,
            fcr: 0,
            display_enabled: true,
            cursor_blink_state: 0,
            write_mode: 0,
            read_mode: 0,
            shift_mode: 0,
            rotate: 0,
            logic_op: 0,
            enabled_plane_mask: 0,
            read_plane: 0,
            chain2_write: 0,
            chain2_read: 0,
            charset_a: 0,
            charset_b: 0,
            scan_double: 0,
            latch: [0; 4],
            ram,
            hblank_start: 0,
            hblank_end: 0,
            hblank_len: 0,
            disp_interval: 0,
            hblank_interval: 0,
            h_total: 0,
            vblank_start: 0,
            vblank_end: 0,
            vblank_len: 0,
            vblank_interval: 0,
            frame_interval: 0,
            should_render: false,
            should_blit: false,
            target_fps: 60.0,
            hblank_timer: 0,
            hblank_end_timer: 0,
            draw_timer: 0,
            curr_scan_line: 0,
            last_w: 0,
            last_h: 0,
            last_fps: 0.0,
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
                    self.frame_buffer[idx] = color;
                }
            }
        }

        let lock_fps = self.fps_lock;
        if lock_fps >= 1.0 {
            self.target_fps = lock_fps;
        }
        let target_fps = self.target_fps;
        let timer = Timer {
            interval: 4,
            previous: 0,
            callee_id: TimerCalleeId::VgaBlink,
            enabled: true,
            hz: 0,
        };
        timing.add_timer(timer);
        let timer = Timer {
            interval: target_fps as u64,
            previous: 0,
            callee_id: TimerCalleeId::VgaDraw,
            enabled: true,
            hz: 0,
        };
        let draw_timer = timing.add_timer(timer);
        let timer = Timer {
            interval: 10000,
            previous: 0,
            callee_id: TimerCalleeId::VgaHBlink,
            enabled: true,
            hz: 0,
        }; //nonsense frequency values to begin with is fine
        let hblank_timer = timing.add_timer(timer);
        let timer = Timer {
            interval: 100,
            previous: 0,
            callee_id: TimerCalleeId::VgaHBlinkEnd,
            enabled: true,
            hz: 0,
        }; //same here
        let hblank_end_timer = timing.add_timer(timer);
        {
            self.draw_timer = draw_timer;
            self.hblank_timer = hblank_timer;
            self.hblank_end_timer = hblank_end_timer;
            self.curr_scan_line = 0;
        }
    }

    pub fn set_lock_fps(&mut self, fps: f64) {
        self.fps_lock = fps;
    }

    pub fn render(&mut self) {
        let do_render = self.should_render;
        let w = self.width;
        let h = self.height;
        if do_render || self.attr_changed {
            if w == 0 || h == 0 {
                self.should_render = false;
                self.attr_changed = false;
                return;
            }
            let end_x = w.wrapping_sub(1);
            let end_y = h.wrapping_sub(1);
            self.update(0, 0, end_x, end_y);
            self.should_render = false;
            self.attr_changed = false;
        }
    }

    pub fn texture_data(&mut self) -> Option<(&[u32], usize, u32, u32)> {
        let do_blit = self.should_blit;
        if do_blit {
            self.should_blit = false;
            let pixels = &self.frame_buffer;
            let w = self.width;
            let h = self.height;
            if w == 0 || h == 0 {
                return None;
            }
            return Some((pixels, (BUFFER_SIZE_X * size_of::<u32>()) as usize, w, h));
        }
        None
    }

    pub fn write_port(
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
                    self.write_crtc_index(value);
                }
            }
            0x3B5 => {
                if (misc & 1) == 0 {
                    req = self.write_crtc_data(timing_freq, value);
                }
            }
            0x3C0 | 0x3C1 => {
                if self.attr_flip_flop == 0 {
                    self.attr_index = value & 0x1F;
                    self.attr_palette = value & 0x20;
                } else {
                    let attr_index = self.attr_index as usize;
                    if attr_index < self.attr_data.len() {
                        let old_value = self.attr_data[attr_index];
                        if old_value != value {
                            self.attr_data[attr_index] = value;
                            match attr_index {
                                0x00..=0x0F | 0x14 => {
                                    self.recalculate_ega_palette();
                                }
                                0x10 => {
                                    // Mode Control: affects palette resolution AND timing
                                    self.recalculate_ega_palette();
                                    req = Some(self.update_scanline_timing(timing_freq));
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
                self.attr_flip_flop ^= 1;
            }
            0x3C3 => {
                self.subsystem_enabled = value & 1;
            }
            0x3C6 => {
                self.dac_mask = value;
            }
            0x3C7 => {
                self.dac.state = VGA_DAC_MODE_READ as u8;
                self.dac.index = value & self.dac_mask;
                self.dac.step = 0;
            }
            0x3C8 => {
                self.dac.state = VGA_DAC_MODE_WRITE as u8;
                self.dac.index = value & self.dac_mask;
                self.dac.step = 0;
            }
            0x3C9 => {
                let idx = self.dac.index as usize;
                let step = self.dac.step as usize;
                let p_len = self.dac.palette.len();
                let p0_len = self.dac.palette[0].len();
                if idx < p_len && step < p0_len {
                    self.dac.palette[idx][step] = value & 0x3f;
                }
                self.dac.step += 1;
                let step = self.dac.step;
                if step == 3 {
                    let p0 = self.dac.palette[idx][0];
                    let p1 = self.dac.palette[idx][1];
                    let p2 = self.dac.palette[idx][2];
                    self.palette[idx][0] = Self::expand_6bit_to_8bit(p0);
                    self.palette[idx][1] = Self::expand_6bit_to_8bit(p1);
                    self.palette[idx][2] = Self::expand_6bit_to_8bit(p2);
                    self.dac.step = 0;
                    let idx1 = self.dac.index.wrapping_add(1);
                    self.dac.index = idx1;
                }
            }
            0x3C2 => {
                let old_misc = self.misc;
                self.misc = value;
                if (old_misc & 0x04) != (value & 0x04) {
                    req = Some(self.update_scanline_timing(timing_freq));
                }
            }
            0x3C4 => {
                self.seq_index = value & 0x1F;
            }
            0x3C5 => {
                let seq_idx = self.seq_index as usize;
                if seq_idx < 0x05 {
                    self.seq_data[seq_idx] = value;
                    match seq_idx {
                        0x01 => {
                            self.dots = if (value & 0x01) != 0 { 8 } else { 9 };
                            self.double_width = if (value & 0x08) != 0 { 1 } else { 0 };
                            req = Some(self.calculate_screen_size(timing_freq));
                        }
                        0x02 => self.enabled_plane_mask = value & 0x0F,
                        0x03 => {
                            self.charset_a = (value & 0x03) | ((value & 0x10) >> 2);
                            self.charset_b = ((value & 0x0C) >> 2) | ((value & 0x20) >> 3);
                        }
                        0x04 => self.chain2_write = if (value & 0x04) == 0 { 1 } else { 0 },
                        _ => {}
                    }
                }
            }
            0x3CE => {
                self.gfx_index = value & 0x1F;
            }
            0x3CF => {
                let gfx_idx = self.gfx_index as usize;
                if gfx_idx < 0x09 {
                    self.gfx_data[gfx_idx] = value;
                    match gfx_idx {
                        0x02 => self.gfx_data[2] = value, //colorcompare
                        0x03 => {
                            self.rotate = value & 7;
                            self.logic_op = (value >> 3) & 3;
                        }
                        0x04 => {
                            self.read_plane = value & 3;
                        }
                        0x05 => {
                            self.write_mode = value & 3;
                            self.read_mode = (value >> 3) & 1;
                            self.shift_mode = (value >> 5) & 3;
                            self.chain2_read = value & 0x10;
                        }
                        0x06 => {
                            self.calculate_memory_map();
                        }
                        0x07 => self.gfx_data[7] = value, //colournocare
                        _ => {}
                    }
                }
            }
            0x3D4 => {
                if (misc & 1) == 1 {
                    self.write_crtc_index(value);
                }
            }
            0x3D5 => {
                if (misc & 1) == 1 {
                    req = self.write_crtc_data(timing_freq, value);
                }
            }
            0x3DA => self.fcr = value,
            _ => {}
        }
        req
    }

    pub fn read_port(&mut self, portnum: u16) -> u8 {
        let misc = self.misc;
        let ret = match portnum {
            0x3B4 => {
                if (misc & 1) == 0 {
                    return self.read_crtc_index();
                }
                0xFF
            }
            0x3B5 => {
                if (misc & 1) == 0 {
                    return self.read_crtc_data();
                }
                0xFF
            }
            0x3C0 => self.attr_index | self.attr_palette,
            0x3C1 => {
                let attr_index = self.attr_index;
                if attr_index < 0x15 {
                    return self.attr_data[attr_index as usize];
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
            0x3C3 => return self.subsystem_enabled,
            0x3C4 => return self.seq_index,
            0x3C6 => return self.dac_mask,
            0x3C5 => {
                let seq_idx = self.seq_index as usize;
                if seq_idx < 0x05 {
                    return self.seq_data[seq_idx];
                }
                0xFF
            }
            0x3C7 => return self.dac.state,
            0x3C8 => return self.dac.index,
            0x3C9 => {
                let idx = min(255, self.dac.index as usize);
                let stp = min(2, self.dac.step as usize);

                let value = self.dac.palette[idx][stp];
                self.dac.step += 1;
                let step = self.dac.step;
                if step >= 3 {
                    self.dac.step = 0;
                    let index1 = self.dac.index.wrapping_add(1);
                    self.dac.index = index1;
                }
                value
            }
            0x3CA => return self.fcr,
            0x3CC => return misc,
            0x3CE => return self.gfx_index,
            0x3CF => {
                let gfx_idx = self.gfx_index as usize;
                match gfx_idx {
                    0xF8 => self.latch[0],
                    0xF9 => self.latch[1],
                    0xFA => self.latch[2],
                    0xFB => self.latch[3],
                    _ => {
                        let idx = min(gfx_idx & 0xF, self.gfx_data.len() - 1);
                        return self.gfx_data[idx];
                    }
                }
            }
            0x3D4 => {
                if (misc & 1) == 1 {
                    return self.read_crtc_index();
                }
                0xFF
            }
            0x3D5 => {
                if (misc & 1) == 1 {
                    return self.read_crtc_data();
                }
                0xFF
            }
            0x3DA => {
                self.attr_flip_flop = 0; //because VGA is weird
                if (self.status1 & 0x01) != 0 {
                    self.status1 &= !0x30;
                } else {
                    self.status1 ^= 0x30;
                }
                if (self.fcr & 0x08) != 0 && self.display_enabled {
                    self.status1 | 0x08
                } else {
                    self.status1
                }
            }
            _ => 0xFF,
        };
        ret
    }

    pub fn write_memory(&mut self, addr: u32, value: u8) -> Result<(), VgaError> {
        if (self.misc & 0x02) == 0 {
            return Err(VgaError::NotInitialized); //RAM writes are disabled
        }

        let mut addr = (addr as usize).wrapping_sub(0xA0000);
        let membase = self.membase as usize;
        let memmask = self.memmask as usize;
        addr = addr.wrapping_sub(membase) & memmask;
        let gfxd05 = self.gfx_data[0x05];
        if (gfxd05 & 0x10) != 0 {
            //host odd/even mode (text)
            self.ram[addr & 1][addr >> 1] = value;
            return Ok(());
        }
        let seqd04 = self.seq_data[0x04];
        if (seqd04 & 0x08) != 0 {
            //chain-4
            self.ram[addr & 3][addr >> 2] = value;
            return Ok(());
        }
        let mut enabled_plane_mask = self.enabled_plane_mask;
        if self.chain2_write != 0 {
            // chain2 (odd/even write addressing via sequencer)
            // Adjust plane mask based on address parity and transform address
            enabled_plane_mask &= (0x05u8 << (addr & 1)) as u8;
            addr = (addr & !1usize) >> 1;
        }

        let wmode = self.write_mode;
        match wmode {
            0 => {
                for plane in 0..4 {
                    if (enabled_plane_mask & (1 << plane)) != 0 {
                        //are we allowed to write to this plane?
                        let gfxd00 = self.gfx_data[0x00];
                        let gfxd01 = self.gfx_data[0x01];
                        let gfxd08 = self.gfx_data[0x08];
                        let temp = if (gfxd01 & (1 << plane)) != 0 {
                            //test enable set/reset bit for plane
                            if (gfxd00 & (1 << plane)) != 0 {
                                0xFF
                            } else {
                                0x00
                            } //set/reset expansion as source data
                        } else {
                            //host data as source
                            self.rotate_value(value)
                        };

                        let latch = self.latch[plane as usize];
                        let temp = self.apply_logic(temp, latch);
                        let temp = (temp & gfxd08) | (latch & (!gfxd08));
                        self.ram[plane as usize][addr] = temp;
                    }
                }
            }
            1 => {
                for plane in 0..4 {
                    if (enabled_plane_mask & (1 << plane)) != 0 {
                        let latch = self.latch[plane as usize];
                        self.ram[plane as usize][addr as usize] = latch;
                    }
                }
            }
            2 => {
                for plane in 0..4 {
                    if (enabled_plane_mask & (1 << plane)) != 0 {
                        let temp = if (value & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let latch = self.latch[plane as usize];
                        let gfxd08 = self.gfx_data[0x08];
                        let temp = self.apply_logic(temp, latch);
                        let temp = (temp & gfxd08) | (latch & (!gfxd08));
                        self.ram[plane as usize][addr as usize] = temp;
                    }
                }
            }
            3 => {
                for plane in 0..4 {
                    if (enabled_plane_mask & (1 << plane)) != 0 {
                        let gfxd00 = self.gfx_data[0x00];
                        let gfxd08 = self.gfx_data[0x08];
                        let temp = if (gfxd00 & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let temp = (self.rotate_value(value) & gfxd08) | (temp & (!gfxd08)); //bit mask logic
                        self.ram[plane as usize][addr as usize] = temp;
                    }
                }
            }
            _ => {}
        }
        return Ok(());
    }

    pub fn read_memory(&mut self, addr: u32) -> u8 {
        let mut addr = (addr as usize).wrapping_sub(0xA0000);
        let membase = self.membase as usize;
        let memmask = self.memmask as usize;
        addr = addr.wrapping_sub(membase) & memmask;

        let seqd04 = self.seq_data[0x04];
        if (seqd04 & 0x08) != 0 {
            //chain-4
            return self.ram[addr & 3][addr >> 2];
        }
        if self.chain2_read != 0 {
            //host odd/even mode (text)
            return self.ram[addr & 1][addr >> 1];
        }

        let r0 = self.ram[0][addr];
        let r1 = self.ram[1][addr];
        let r2 = self.ram[2][addr];
        let r3 = self.ram[3][addr];
        self.latch[0] = r0;
        self.latch[1] = r1;
        self.latch[2] = r2;
        self.latch[3] = r3;

        let rmode = self.read_mode;
        if rmode == 0 {
            let readmap = self.read_plane as usize;
            let rlen = self.ram.len();
            if readmap < rlen {
                return self.ram[readmap][addr];
            }
        }

        let gfxd02 = self.gfx_data[0x02];
        let gfxd07 = self.gfx_data[0x07];
        let mut ret: u8 = 0;
        for plane in 0..4 {
            if (gfxd07 & (1 << plane)) != 0 {
                //color don't care bit check
                if (self.ram[plane as usize][addr] & 0x0F) == (gfxd02 & 0x0F) {
                    //compare RAM value with color compare register
                    ret |= 1 << plane; //set bit if true
                }
            }
        }
        ret
    }

    pub fn blink_callback(&mut self) {
        self.cursor_blink_state ^= 1;
    }

    pub fn hblank_callback(&mut self) -> Option<TimerRequest> {
        self.status1 |= 0x01;
        let curr_scan_line_next = self.curr_scan_line.wrapping_add(1);
        self.curr_scan_line = curr_scan_line_next;
        let curr_scan_line = self.curr_scan_line as u64;
        let vblank_start = self.vblank_start;
        let vblank_end = self.vblank_end;
        if curr_scan_line == vblank_start {
            self.status1 |= 0x08;
            self.display_enabled = false;
        } else if curr_scan_line == vblank_end {
            self.curr_scan_line = 0;
            self.status1 &= 0xF7;
            self.display_enabled = true;
        }
        let hblank_end_timer = self.hblank_end_timer;
        Some(TimerRequest {
            enabled: true,
            id: hblank_end_timer,
        })
    }

    pub fn hblank_end_callback(&mut self) -> Option<TimerRequest> {
        self.status1 &= 0xFE;
        let hblank_end_timer = self.hblank_end_timer;
        Some(TimerRequest {
            enabled: false,
            id: hblank_end_timer,
        })
    }

    pub fn draw_callback(&mut self) {
        self.should_render = true;
        self.should_blit = true;
    }

    fn update_scanline_timing(&mut self, timing_freq: f64) -> VgaTimingRequest {
        let pixel_clock: f64;
        let (misc, crtc_d00, crtc_d02, crtc_d03, crtc_d06, crtc_d07, crtc_d10, dots) = {
            let misc = self.misc;
            let crtc_d00 = self.crtc_data[0x00] as u64;
            let crtc_d02 = self.crtc_data[0x02] as u64;
            let crtc_d03 = self.crtc_data[0x03] as u64;
            let crtc_d06 = self.crtc_data[0x06] as u64;
            let crtc_d07 = self.crtc_data[0x07] as u64;
            let crtc_d10 = self.crtc_data[0x10] as u64;
            let dots = self.dots as u64;
            (
                misc, crtc_d00, crtc_d02, crtc_d03, crtc_d06, crtc_d07, crtc_d10, dots,
            )
        };
        if (misc & 0x04) != 0 {
            //pixel clock select
            pixel_clock = 28322000.0;
        } else {
            pixel_clock = 25175000.0;
        }
        let (hblank_start, hblank_end) = {
            self.hblank_start = crtc_d02 * dots;
            self.hblank_end = (crtc_d02 * dots) + (((crtc_d03 & 0x1F) + 1) * dots);
            let hblank_start = self.hblank_start;
            let hblank_end = self.hblank_end;
            (hblank_start, hblank_end)
        };
        let (vblank_end, vblank_start) = {
            self.hblank_len = hblank_end.wrapping_sub(hblank_start);
            self.vblank_start = crtc_d10 | (crtc_d07 & 0x04) << 6 | (crtc_d07 & 0x80) << 2;
            self.vblank_end = crtc_d06 | (crtc_d07 & 0x01) << 8 | (crtc_d07 & 0x20) << 4;
            let vblank_start = self.vblank_start;
            let vblank_end = self.vblank_end;
            (vblank_end, vblank_start)
        };
        let (vblank_len, hblank_len, htotal) = {
            self.vblank_len = vblank_end.wrapping_sub(vblank_start);
            self.h_total = crtc_d00;
            let denominator = (crtc_d00 as f64 + 5.0) * dots as f64 * vblank_end as f64;
            if denominator == 0.0 {
                self.target_fps = 60.0;
            } else {
                self.target_fps = pixel_clock / denominator;
            }
            let hblank_len = self.hblank_len;
            (vblank_end.wrapping_sub(vblank_start), hblank_len, crtc_d00)
        };

        let pixel_clock_ratio = timing_freq / pixel_clock; //get ratio of pixel clock vs our timer frequency for interval calculations
        {
            self.disp_interval = ((htotal as f64 + 5.0) * dots as f64 * pixel_clock_ratio) as u64;
            self.hblank_interval = (hblank_len as f64 * pixel_clock_ratio) as u64;
            self.vblank_interval =
                (hblank_end as f64 * vblank_len as f64 * pixel_clock_ratio) as u64;
            self.frame_interval =
                (hblank_end as f64 * vblank_end as f64 * pixel_clock_ratio) as u64;

            let lastw = self.last_w;
            let w = self.width;
            let lasth = self.last_h;
            let h = self.height;
            let last_fps = self.last_fps;
            let target_fps = self.target_fps;
            if (lastw != w) || (lasth != h) || (last_fps != target_fps) {
                self.last_w = w;
                self.last_h = h;
                self.last_fps = target_fps;
            }
        }

        let mut req = VgaTimingRequest {
            interval_update_values: [
                (self.hblank_timer, self.disp_interval),
                (self.hblank_end_timer, self.hblank_interval),
            ],
            interval_freq_update_value: None,
            timer_requests: [
                TimerRequest {
                    enabled: true,
                    id: self.hblank_timer,
                },
                TimerRequest {
                    enabled: false,
                    id: self.hblank_end_timer,
                },
            ],
        };
        if self.fps_lock == 0.0 {
            req.interval_freq_update_value = Some((self.draw_timer, self.target_fps));
        }
        req
    }

    fn write_crtc_data(&mut self, timing_freq: f64, value: u8) -> Option<VgaTimingRequest> {
        let crtc_index = self.crtc_index as usize;
        let mut req: Option<VgaTimingRequest> = None;
        if crtc_index > 0x18 {
            return req;
        }
        self.crtc_data[crtc_index] = value;

        match crtc_index {
            0x01 | 0x12 | 0x07 => {
                req = Some(self.calculate_screen_size(timing_freq));
            }
            // 0x09 => {
            //    self.scan_double = value & 0x1F; //(value & 0x80) ? 1 : 0;
            //    self.calculate_screen_size(timing_freq);
            // },
            _ => {}
        }
        req
    }

    fn calculate_screen_size(&mut self, timing_freq: f64) -> VgaTimingRequest {
        let (crtc_d01, crtc_d05, crtc_d07, crtc_d12, dots) = {
            let crtc_d01 = self.crtc_data[0x01] as u32;
            let crtc_d05 = self.crtc_data[0x05] as u32;
            let crtc_d07 = self.crtc_data[0x07] as u32;
            let crtc_d12 = self.crtc_data[0x12] as u32;
            let dots = self.dots;
            (crtc_d01, crtc_d05, crtc_d07, crtc_d12, dots)
        };
        {
            self.width = (1u32)
                .wrapping_add(crtc_d01)
                .wrapping_sub((crtc_d05 & 0x60) >> 5)
                .wrapping_mul(dots);
            self.height = (1 + crtc_d12)
                | (if (crtc_d07 & 2) != 0 { 0x100 } else { 0 })
                | (if (crtc_d07 & 64) != 0 { 0x200 } else { 0 });
        }

        let (shift_mode, seqd01) = {
            let shift_mode = self.shift_mode;
            let seqd01 = self.seq_data[0x01];
            (shift_mode, seqd01)
        };
        if ((shift_mode & 0x20) == 0) && (seqd01 & 0x08) != 0 {
            self.width <<= 1;
        }
        self.update_scanline_timing(timing_freq)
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

    fn recalculate_ega_palette(&mut self) {
        let attrd10 = self.attr_data[0x10];
        let attrd14 = self.attr_data[0x14];
        for i in 0..16 {
            let mut color = self.attr_data[i];
            if (attrd10 & 0x80) != 0 {
                // Palette Address Source bit7: P5,P4 replacement mode
                color = (color & 0xCF) | ((attrd14 & 3) << 4);
            } else {
                color |= attrd14 << 4;
            }
            self.ega_palette[i] = color;
        }
        self.attr_changed = true;
    }

    fn rotate_value(&self, v: u8) -> u8 {
        let v = v as u32;
        let rot = self.rotate;
        ((v >> rot) | (v << (8 - rot))) as u8
    }

    fn calculate_memory_map(&mut self) {
        let gfxd06 = self.gfx_data[0x06];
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

    fn read_crtc_index(&self) -> u8 {
        self.crtc_index
    }

    fn read_crtc_data(&self) -> u8 {
        if self.crtc_index < 0x19 {
            self.crtc_data[self.crtc_index as usize]
        } else {
            0xFF
        }
    }

    fn write_crtc_index(&mut self, value: u8) {
        self.crtc_index = value & 0x1F;
    }

    fn apply_logic(&self, value: u8, latch: u8) -> u8 {
        match self.logic_op {
            0 => value,
            1 => value & latch,
            2 => value | latch,
            _ => value ^ latch,
        }
    }

    fn text_mode_update(&mut self, start_x: u32, end_x: u32, start_y: u32, end_y: u32) {
        let dbl = self.double_width;
        let dots = self.dots;
        let crtc_d0a = self.crtc_data[0x0A];
        let hchars = if dbl != 0 { 40 } else { 80 };
        let div_x = max(1, if dbl != 0 { dots * 2 } else { dots });
        let cursor_enable = if (crtc_d0a & 0x20) != 0 { 0 } else { 1 };
        let font_base_a = FONT_BASES[(self.charset_a as usize) & 0x07];
        let font_base_b = FONT_BASES[(self.charset_b as usize) & 0x07];
        // let dup9 = if (self.attrd[0x10] & 0x04) != 0 { 0 } else { 1 };
        let dup9 = 1;
        self.scan_double = 0;

        let crtc_d0e = self.crtc_data[0x0E] as u32;
        let crtc_d0f = self.crtc_data[0x0F] as u32;
        let cursor_loc = (crtc_d0e << 8) | crtc_d0f;

        let crtc_d0c = self.crtc_data[0x0C] as u32;
        let crtc_d0d = self.crtc_data[0x0D] as u32;
        let startaddr = (crtc_d0c << 8) | crtc_d0d;

        let crtc_d09 = self.crtc_data[0x09] as u32;
        let cursor_x = cursor_loc % hchars;
        let cursor_y = cursor_loc / hchars;
        for scy in start_y..=end_y {
            let max_scan: u32 = (crtc_d09 & 0x1F) + 1;
            let y = scy / max_scan;
            for scx in start_x..=end_x {
                let x = scx / div_x;
                let addr = startaddr + (y * hchars) + x;
                let cc = self.ram[0][addr as usize];
                let attr = self.ram[1][addr as usize];
                let blink = (attr & 0x80) != 0;
                let font_base = if (attr & 0x08) != 0 {
                    font_base_b
                } else {
                    font_base_a
                };
                let mut font_data = self.ram[2]
                    [font_base as usize + (cc as usize * 32) + (scy % max_scan) as usize];
                let dots = max(1, dots);
                let mut char_column: u32 = (scx >> (if dbl != 0 { 1 } else { 0 })) % dots;
                if dup9 != 0 && (char_column == 0) && (cc >= 0xC0) && (cc <= 0xDF) {
                    char_column = 1;
                }
                font_data = (font_data.wrapping_shr((dots - 1) - char_column)) & 1;
                let begin = self.crtc_data[VGA_REG_DATA_CURSOR_BEGIN as usize];
                let end = self.crtc_data[VGA_REG_DATA_CURSOR_END as usize];
                let blink_state = self.cursor_blink_state;
                if (y == cursor_y)
                    && (x == cursor_x)
                    && ((scy % 16) as u8 >= (begin & 31))
                    && ((scy % 16) as u8 <= (end & 31))
                    && blink_state != 0
                    && cursor_enable != 0
                {
                    let fg_idx = (attr as usize) & 0x0F;
                    let mut color32: u32 = self.ega_palette[fg_idx] as u32;
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        self.frame_buffer[idx] = color32;
                    }
                } else {
                    if blink && self.cursor_blink_state == 0 {
                        font_data = 0; //all pixels in character get background color if blink attribute set and blink visible state is false
                    }
                    let pal_idx = if font_data != 0 {
                        (attr as usize) & 0x0F
                    } else {
                        (attr as usize >> 4) & 0x0F
                    };
                    let mut color32: u32 = self.ega_palette[pal_idx] as u32;
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        self.frame_buffer[idx] = color32;
                    }
                }
            }
        }
    }

    fn update(&mut self, start_x: u32, start_y: u32, end_x: u32, end_y: u32) {
        if (self.attr_data[0x10] & 1) == 0 {
            //graphics mode disable
            self.text_mode_update(start_x, end_x, start_y, end_y);
            return;
        }

        let shift_mode = self.shift_mode;
        let crtc_d09 = self.crtc_data[0x09];
        let (x_scan_pixels, y_scan_pixels) = if (shift_mode & 0x02) != 0 {
            (2, (crtc_d09 as u32 & 0x1F) + 1)
        } else {
            (
                if (self.seq_data[0x01] & 0x08) != 0 {
                    2
                } else {
                    1
                },
                if (crtc_d09 & 0x80) != 0 { 2 } else { 1 },
            )
        };
        let (mode, pixels_per_byte): (VgaMode, u32) = match shift_mode {
            0x00 => {
                if (self.attr_data[0x12] & 0x0F) == 0x01 {
                    (VgaMode::Graphics1Bpp, 8)
                } else {
                    (VgaMode::Graphics4Bpp, 8)
                }
            }
            0x01 => (VgaMode::Graphics2Bpp, 4),
            0x02 | 0x03 => (VgaMode::Graphics8Bpp, 1),
            _ => (VgaMode::Text, 1),
        };
        let x_stride = (self.width / x_scan_pixels) / pixels_per_byte;
        let crtc_d0c = self.crtc_data[0x0C] as u32;
        let crtc_d0d = self.crtc_data[0x0D] as u32;
        let start_addr = (crtc_d0c << 8) | crtc_d0d;
        match mode {
            VgaMode::Graphics8Bpp => {
                for scy in (start_y..=end_y).step_by(y_scan_pixels as usize) {
                    let y = scy / y_scan_pixels;
                    for scx in (start_x..=end_x).step_by(x_scan_pixels as usize) {
                        let x = scx / x_scan_pixels;
                        let mut addr = ((y * x_stride) + x) & 0xFFFF;
                        let plane = (addr & 3) as usize;
                        addr = (addr >> 2) + start_addr;
                        let cc = self.ram[plane][(addr & 0xFFFF) as usize];
                        let color32 = self.color(cc as u32);
                        for yadd in 0..y_scan_pixels {
                            for xadd in 0..x_scan_pixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.frame_buffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics4Bpp => {
                for scy in (start_y..=end_y).step_by(y_scan_pixels as usize) {
                    let y = scy / y_scan_pixels;
                    for scx in (start_x..=end_x).step_by(x_scan_pixels as usize) {
                        let x = scx / x_scan_pixels;
                        let mut addr = ((y * x_stride) + (x / 8)) & 0xFFFF;
                        addr = addr + start_addr;
                        let shift = 7 - (x & 7);
                        let count = (addr & 0xFFFF) as usize;
                        let mut cc = (self.ram[0][count] >> shift) & 1;
                        cc |= ((self.ram[1][count] >> shift) & 1) << 1;
                        cc |= ((self.ram[2][count] >> shift) & 1) << 2;
                        cc |= ((self.ram[3][count] >> shift) & 1) << 3;
                        let color32 = self.color(self.ega_palette[(cc & 0x0F) as usize] as u32);
                        for yadd in 0..y_scan_pixels {
                            for xadd in 0..x_scan_pixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.frame_buffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics2Bpp => {
                for scy in (start_y..=end_y).step_by(y_scan_pixels as usize) {
                    let mut y = scy / y_scan_pixels;
                    let is_odd = y & 1;
                    y >>= 1;
                    for scx in (start_x..=end_x).step_by(x_scan_pixels as usize) {
                        let x = scx / x_scan_pixels;
                        let mut addr =
                            ((8192 * is_odd) + (y * x_stride) + (x / pixels_per_byte)) & 0xFFFF;
                        addr = addr + start_addr;
                        let shift = (3 - (x & 3)) << 1;
                        let cc = (self.ram[(addr & 1) as usize][(addr >> 1) as usize] >> shift) & 3;
                        let color32 = self.color(self.ega_palette[(cc & 0x0F) as usize] as u32);
                        for y_add in 0..y_scan_pixels {
                            for x_add in 0..x_scan_pixels {
                                let a = (scy + y_add) as usize;
                                let b = (scx + x_add) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.frame_buffer[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics1Bpp => {
                for scy in (start_y..=end_y).step_by(y_scan_pixels as usize) {
                    let mut y = scy / y_scan_pixels;
                    let is_odd = y & 1;
                    y >>= 1;
                    for scx in (start_x..=end_x).step_by(x_scan_pixels as usize) {
                        let x = scx / x_scan_pixels;
                        let mut addr =
                            ((8192 * is_odd) + (y * x_stride) + (x / pixels_per_byte)) & 0xFFFF;
                        addr = addr + start_addr;
                        let shift = 7 - (x & 7);
                        let cc = (self.ram[0][addr as usize] >> shift) & 1;
                        let color32: u32 = if cc != 0 { 0xFFFFFFFF } else { 0x00000000 };
                        for y_add in 0..y_scan_pixels {
                            for x_add in 0..x_scan_pixels {
                                let a = (scy + y_add) as usize;
                                let b = (scx + x_add) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    self.frame_buffer[idx] = color32;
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
    fn expand_6bit_to_8bit(val: u8) -> u8 {
        (val << 2) | (val >> 4)
    }
}

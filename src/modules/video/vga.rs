#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::cpu::types::CPU_t;
use crate::machine_types::MACHINE_t;
use crate::memory_map::MemoryMap;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::timing::{TimerCallBack, TimerRequest, Timing};
use crate::types::{ReadB, WriteB};
use core::cmp::{max, min};
use core::mem::size_of;
use core::ptr::null_mut;
use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Copy, Clone)]
pub struct VGADAC_t {
    pub state: u8,
    pub index: u8,
    pub step: u8,
    pub pal: [[u8; 3usize]; 256usize],
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum VgaMode {
    Text = 0,
    Graphics_8bpp = 1,
    Graphics_4bpp = 2,
    Graphics_2bpp = 3,
    Graphics_1bpp = 4,
}

const VGA_DAC_MODE_READ: u32 = 0;
const VGA_DAC_MODE_WRITE: u32 = 3;
const VGA_REG_DATA_CURSOR_BEGIN: u32 = 10;
const VGA_REG_DATA_CURSOR_END: u32 = 11;
const NUM_PORTS: usize = 39;

pub static mut vga_lockFPS: f64 = 0.0;

static vga_fontbases: [u32; 8] = [
    0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000,
];
// const vga_fontbases: [u32; 8] = [ 0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000 ];

static mut vga_palette: [[u8; 3usize]; 256usize] = [[0; 3usize]; 256usize];
static mut VBIOS: Vec<u8> = Vec::new();

static mut vga_DAC: VGADAC_t = VGADAC_t {
    state: 0,
    index: 0,
    step: 0,
    pal: [[0; 3]; 256],
};
static mut vga_framebuffer: [[u32; 1024]; 1024] = [[0; 1024]; 1024];
static mut vga_dots: u32 = 8;
static mut vga_w: u32 = 640;
static mut vga_h: u32 = 400;
static mut vga_membase: u32 = 0;
static mut vga_memmask: u32 = 0;
// static mut vga_cursorloc: u16 = 0;
static mut vga_dbl: u8 = 0;
static mut vga_crtci: u8 = 0;
static mut vga_crtcd: [u8; 0x19] = [0; 0x19];
static mut vga_attri: u8 = 0;
static mut vga_attrd: [u8; 0x15] = [0; 0x15];
static mut vga_attrflipflop: u8 = 0;
static mut vga_attrpal: u8 = 0x20;
static mut vga_gfxi: u8 = 0;
static mut vga_gfxd: [u8; 0x09] = [0; 0x09];
static mut vga_seqi: u8 = 0;
static mut vga_seqd: [u8; 0x05] = [0; 0x05];
static mut vga_misc: u8 = 0;
// static mut vga_status0: u8 = 0;
static mut vga_status1: u8 = 0;
static mut vga_cursor_blink_state: u8 = 0;
static mut vga_wmode: u8 = 0;
static mut vga_rmode: u8 = 0;
static mut vga_shiftmode: u8 = 0;
static mut vga_rotate: u8 = 0;
static mut vga_logicop: u8 = 0;
static mut vga_enableplane: u8 = 0;
static mut vga_readmap: u8 = 0;
static mut vga_scandbl: u8 = 0;
// static mut vga_hdbl: u8 = 0;
// static mut vga_bpp: u8 = 0;
static mut vga_latch: [u8; 4] = [0; 4];
static mut vga_RAM: [[u8; 65536]; 4] = [[0; 65536]; 4]; //4 planes

static mut vga_hblankstart: u64 = 0;
static mut vga_hblankend: u64 = 0;
static mut vga_hblanklen: u64 = 0;
static mut vga_dispinterval: u64 = 0;
static mut vga_hblankinterval: u64 = 0;
static mut vga_htotal: u64 = 0;
static mut vga_vblankstart: u64 = 0;
static mut vga_vblankend: u64 = 0;
static mut vga_vblanklen: u64 = 0;
static mut vga_vblankinterval: u64 = 0;
static mut vga_frameinterval: u64 = 0;
static mut vga_doRender: bool = false;
static mut vga_doBlit: bool = false;
static mut vga_targetFPS: f64 = 60.0;

static mut vga_hblankTimer: u32 = 0;
static mut vga_hblankEndTimer: u32 = 0;
static mut vga_drawTimer: u32 = 0;
static mut vga_curScanline: u16 = 0;
static mut sdl_console: OnceLock<Arc<Mutex<SdlConsole>>> = OnceLock::new();
static mut vga_timing: OnceCell<Timing> = OnceCell::new();
static mut vga_memmap: OnceCell<MemoryMap> = OnceCell::new();

fn vga_color(c: u32) -> u32 {
    unsafe {
        if c >= 256 {
            return 0;
        }
        vga_palette[c as usize][2] as u32
            | ((vga_palette[c as usize][1] as u32) << 8)
            | ((vga_palette[c as usize][0] as u32) << 16)
    }
}

fn vga_dorotate(v: u8) -> u8 {
    unsafe {
        let v = v as u32;
        ((v >> vga_rotate) | (v << (8 - vga_rotate))) as u8
    }
}

fn vga_calcmemorymap() {
    unsafe {
        match vga_gfxd[0x06] & 0x0C {
            0x00 => {
                //0xA0000 - 0xBFFFF (128 KB)
                vga_membase = 0x00000;
                vga_memmask = 0xFFFF;
            }
            0x04 => {
                //0xA0000 - 0xAFFFF (64 KB)
                vga_membase = 0x00000;
                vga_memmask = 0xFFFF;
            }
            0x08 => {
                //0xB0000 - 0xB7FFF (32 KB)
                vga_membase = 0x10000;
                vga_memmask = 0x7FFF;
            }
            0x0C => {
                //0xB8000 - 0xBFFFF (32 KB)
                vga_membase = 0x18000;
                vga_memmask = 0x7FFF;
            }
            _ => {}
        }
    }
}

fn vga_calcscreensize() {
    unsafe {
        vga_w = (1 + vga_crtcd[0x01] as u32 - (((vga_crtcd[0x05] & 0x60) as u32) >> 5)) * vga_dots;
        vga_h = (1 + vga_crtcd[0x12] as u32)
            | (if (vga_crtcd[0x07] & 2) != 0 { 0x100 } else { 0 })
            | (if (vga_crtcd[0x07] & 64) != 0 {
                0x200
            } else {
                0
            });

        if ((vga_shiftmode & 0x20) == 0) && (vga_seqd[0x01] & 0x08) != 0 {
            vga_w <<= 1;
        }
        vga_updateScanlineTiming();
    }
}

fn vga_readcrtci() -> u8 {
    unsafe {
        return vga_crtci;
    }
}

fn vga_readcrtcd() -> u8 {
    unsafe {
        if vga_crtci < 0x19 {
            vga_crtcd[vga_crtci as usize]
        } else {
            0xFF
        }
    }
}

fn vga_writecrtci(value: u8) {
    unsafe {
        vga_crtci = value & 0x1F;
    }
}

fn vga_writecrtcd(value: u8) {
    unsafe {
        if vga_crtci > 0x18 {
            return;
        }
        vga_crtcd[vga_crtci as usize] = value;

        match vga_crtci {
            0x01 | 0x12 | 0x07 => {
                vga_calcscreensize();
            }
            //0x09 => {
            //    vga_scandbl = value & 0x1F; //(value & 0x80) ? 1 : 0;
            //    vga_calcscreensize();
            //},
            _ => {}
        }
    }
}

fn vga_dologic(value: u8, latch: u8) -> u8 {
    unsafe {
        match vga_logicop {
            0 => value,
            1 => value & latch,
            2 => value | latch,
            _ => value ^ latch,
        }
    }
}

pub fn vga_init(machine: *mut MACHINE_t) {
    unsafe {
        let cpu: *mut CPU_t = &mut (*machine).CPU;
        let memmap = (*cpu).memmap.clone();
        let _ = vga_memmap.set(memmap);
        let mut timing = (*machine).timing.clone();
        let console = (*machine).console.get_mut().unwrap().clone();
        let running = (*machine).running.clone();
        if let Err(_) = sdl_console.set(console.clone()) {
            panic!("OnceLock.set() failed.");
        }
        let _ = vga_timing.set(timing.clone());
        for y in 0..400 {
            for x in 0..640 {
                vga_framebuffer[y][x] = vga_color(0);
            }
        }
        console.lock().unwrap().blit(
            vga_framebuffer.as_mut_ptr() as *mut u32,
            640,
            400,
            1024 * size_of::<u32>() as i32,
        );

        if vga_lockFPS >= 1.0 {
            vga_targetFPS = vga_lockFPS;
        }
        timing.addTimer(vga_blinkCallback(), 3.75, true);
        vga_drawTimer = timing.addTimer(vga_drawCallback(), vga_targetFPS, true);
        vga_hblankTimer = timing.addTimer(vga_hblankCallback(), 10000.0, true); //nonsense frequency values to begin with is fine
        vga_hblankEndTimer = timing.addTimer(vga_hblankEndCallback(), 100.0, true); //same here
        vga_curScanline = 0;

        thread::spawn(renderer(running));

        let mut read_bs = VecDeque::new();
        let mut read_ws = VecDeque::new();
        let mut write_bs = VecDeque::new();
        let mut write_ws = VecDeque::new();
        for _ in 0..NUM_PORTS {
            read_bs.push_back(Some(vga_readport()));
            read_ws.push_back(None);
            write_bs.push_back(Some(vga_writeport()));
            write_ws.push_back(None);
        }
        (*cpu).register_ports_cbs(0x3B4, read_bs, read_ws, write_bs, write_ws);

        (*cpu)
            .memmap
            .register_callback(vga_readmemory(), vga_writememory());

        if let Ok(buf) = fs::read("roms/video/et4000.bin") {
            if buf.len() == 32768 {
                VBIOS = buf;
                (*cpu)
                    .memmap
                    .register_memories(0xC0000, 32768, VBIOS.as_mut_ptr(), null_mut());
                return;
            }
            panic!("VBIOS size mismatched: {}", buf.len());
        }
        panic!("Reading VBIOS failed")
    }
}

pub fn vga_updateScanlineTiming() {
    unsafe {
        let pixelclock: f64;
        static mut lastw: u32 = 0;
        static mut lasth: u32 = 0;
        static mut lastFPS: f64 = 0.0;

        if (vga_misc & 0x04) != 0 {
            //pixel clock select
            pixelclock = 28322000.0;
        } else {
            pixelclock = 25175000.0;
        }

        vga_hblankstart = vga_crtcd[0x02] as u64 * vga_dots as u64;
        vga_hblankend = (vga_crtcd[0x02] as u64 * vga_dots as u64)
            + (((vga_crtcd[0x03] & 0x1F) as u64 + 1) * vga_dots as u64);
        vga_hblanklen = vga_hblankend - vga_hblankstart;
        vga_vblankstart = vga_crtcd[0x10] as u64
            | ((vga_crtcd[0x07] & 0x04) as u64) << 6
            | ((vga_crtcd[0x07] & 0x80) as u64) << 2;
        vga_vblankend = vga_crtcd[0x06] as u64
            | ((vga_crtcd[0x07] & 0x01) as u64) << 8
            | ((vga_crtcd[0x07] & 0x20) as u64) << 4;
        vga_vblanklen = vga_vblankend - vga_vblankstart;
        vga_htotal = vga_crtcd[0x00] as u64;
        vga_targetFPS =
            pixelclock / ((vga_htotal as f64 + 5.0) * vga_dots as f64 * vga_vblankend as f64);

        let vga_timing_mut = vga_timing.get_mut().unwrap();
        let pixelclock_ratio = vga_timing_mut.getFreq() as f64 / pixelclock; //get ratio of pixel clock vs our timer frequency for interval calculations
        vga_dispinterval = ((vga_htotal as f64 + 5.0) * vga_dots as f64 * pixelclock_ratio) as u64;
        vga_hblankinterval = (vga_hblanklen as f64 * pixelclock_ratio) as u64;
        vga_vblankinterval =
            (vga_hblankend as f64 * vga_vblanklen as f64 * pixelclock_ratio) as u64;
        vga_frameinterval = (vga_hblankend as f64 * vga_vblankend as f64 * pixelclock_ratio) as u64;

        if (lastw != vga_w) || (lasth != vga_h) || (lastFPS != vga_targetFPS) {
            lastw = vga_w;
            lasth = vga_h;
            lastFPS = vga_targetFPS;
        }

        vga_timing_mut.updateInterval(vga_hblankTimer, vga_dispinterval);
        vga_timing_mut.updateInterval(vga_hblankEndTimer, vga_hblankinterval);
        vga_timing_mut.timerEnable(vga_hblankTimer);
        vga_timing_mut.timerDisable(vga_hblankEndTimer);
        if vga_lockFPS == 0.0 {
            vga_timing_mut.updateIntervalFreq(vga_drawTimer, vga_targetFPS);
        }
    }
}

fn vga_textmode_update(start_x: u32, end_x: u32, start_y: u32, end_y: u32) {
    unsafe {
        let hchars = if vga_dbl != 0 { 40 } else { 80 };
        let divx = max(1, if vga_dbl != 0 { vga_dots * 2 } else { vga_dots });
        let cursorenable = if (vga_crtcd[0x0A] & 0x20) != 0 { 0 } else { 1 };
        let idx = min(7, vga_seqd[0x03 as usize] as usize);
        let fontbase = vga_fontbases[idx];
        // let dup9 = if (vga_attrd[0x10] & 0x04) != 0 {0} else {1};
        let dup9 = 1;
        vga_scandbl = 0;

        let cursorloc = ((vga_crtcd[0xE] as u32) << 8) | vga_crtcd[0xF] as u32;

        let startaddr = ((vga_crtcd[0xC] as u32) << 8) | vga_crtcd[0xD] as u32;
        let cursor_x = cursorloc % hchars;
        let cursor_y = cursorloc / hchars;
        for scy in start_y..=end_y {
            let maxscan: u32 = (vga_crtcd[0x09] as u32 & 0x1F) + 1;
            let y = scy / maxscan;
            for scx in start_x..=end_x {
                let x = scx / divx;
                let addr = startaddr + (y * hchars) + x;
                let cc = vga_RAM[0][addr as usize];
                let attr = vga_RAM[1][addr as usize];
                let blink = (attr & 0x80) != 0;
                let mut fontdata =
                    vga_RAM[2][fontbase as usize + (cc as usize * 32) + (scy % maxscan) as usize];
                let dots = max(1, vga_dots);
                let mut charcolumn: u32 = (scx >> (if vga_dbl != 0 { 1 } else { 0 })) % dots;
                if dup9 != 0 && (charcolumn == 0) && (cc >= 0xC0) && (cc <= 0xDF) {
                    charcolumn = 1;
                }
                fontdata = (fontdata.wrapping_shr((vga_dots - 1) - charcolumn)) & 1;
                if (y == cursor_y)
                    && (x == cursor_x)
                    && ((scy % 16) as u8 >= (vga_crtcd[VGA_REG_DATA_CURSOR_BEGIN as usize] & 31))
                    && ((scy % 16) as u8 <= (vga_crtcd[VGA_REG_DATA_CURSOR_END as usize] & 31))
                    && vga_cursor_blink_state != 0
                    && cursorenable != 0
                {
                    //cursor should be displayed
                    let mut color32: u32 =
                        vga_attrd[attr as usize & 0x0F] as u32 | (vga_attrd[0x14] << 4) as u32;
                    if (vga_attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as u32;
                    }
                    color32 = vga_color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < vga_framebuffer.len() && b < vga_framebuffer[0].len() {
                        vga_framebuffer[a][b] = color32;
                    }
                } else {
                    if blink && vga_cursor_blink_state == 0 {
                        fontdata = 0; //all pixels in character get background color if blink attribute set and blink visible state is false
                    }
                    //determine index into actual DAC palette
                    let idx = min(
                        if fontdata != 0 {
                            attr as usize & 0x0F
                        } else {
                            attr as usize >> 4
                        },
                        vga_attrd.len() - 1,
                    );
                    let mut color32: u32 = vga_attrd[idx] as u32 | (vga_attrd[0x14] << 4) as u32;
                    if (vga_attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as u32;
                    }
                    color32 = vga_color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < vga_framebuffer.len() && b < vga_framebuffer[0].len() {
                        vga_framebuffer[a][b] = color32;
                    }
                }
            }
        }
    }
}

pub fn vga_update(start_x: u32, start_y: u32, end_x: u32, end_y: u32) {
    unsafe {
        if (vga_attrd[0x10] & 1) == 0 {
            //graphics mode disable
            vga_textmode_update(start_x, end_x, start_y, end_y);
            return;
        }

        let (xscanpixels, yscanpixels) = if (vga_shiftmode & 0x02) != 0 {
            (2, (vga_crtcd[0x09] as u32 & 0x1F) + 1)
        } else {
            (
                if (vga_seqd[0x01] & 0x08) != 0 { 2 } else { 1 },
                if (vga_crtcd[0x09] & 0x80) != 0 { 2 } else { 1 },
            )
        };
        let (mode, pixelsperbyte): (VgaMode, u32) = match vga_shiftmode {
            0x00 => {
                if (vga_attrd[0x12] & 0x0F) == 0x01 {
                    (VgaMode::Graphics_1bpp, 8)
                } else {
                    (VgaMode::Graphics_4bpp, 8)
                }
            }
            0x01 => (VgaMode::Graphics_2bpp, 4),
            0x02 | 0x03 => (VgaMode::Graphics_8bpp, 1),
            _ => (VgaMode::Text, 1),
        };
        let xstride = (vga_w / xscanpixels) / pixelsperbyte;
        let startaddr = ((vga_crtcd[0xC] as u32) << 8) | vga_crtcd[0xD] as u32;
        match mode {
            VgaMode::Graphics_8bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let y = scy / yscanpixels;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr = ((y * xstride) + x) & 0xFFFF;
                        let plane = (addr & 3) as usize;
                        addr = (addr >> 2) + startaddr;
                        let cc = vga_RAM[plane][(addr & 0xFFFF) as usize];
                        let color32 = vga_color(cc as u32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < 1024 && b < 1024 {
                                    vga_framebuffer[a][b] = color32;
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
                        let mut cc = (vga_RAM[0][cnt] >> shift) & 1;
                        cc |= ((vga_RAM[1][cnt] >> shift) & 1) << 1;
                        cc |= ((vga_RAM[2][cnt] >> shift) & 1) << 2;
                        cc |= ((vga_RAM[3][cnt] >> shift) & 1) << 3;
                        //determine index into actual DAC palette
                        let mut color32: u32 =
                            vga_attrd[cc as usize] as u32 | (vga_attrd[0x14] as u32) << 4;
                        if (vga_attrd[0x10] & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((vga_attrd[0x14] as u32 & 3) << 4);
                        }
                        color32 = vga_color(color32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < 1024 && b < 1024 {
                                    vga_framebuffer[a][b] = color32;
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
                        let cc = (vga_RAM[(addr & 1) as usize][(addr >> 1) as usize] >> shift) & 3;
                        //determine index into actual DAC palette
                        let mut color32 =
                            vga_attrd[cc as usize] as u32 | (vga_attrd[0x14] << 4) as u32;
                        if (vga_attrd[0x10] & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as u32;
                        }
                        color32 = vga_color(color32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < 1024 && b < 1024 {
                                    vga_framebuffer[a][b] = color32;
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
                        let cc = (vga_RAM[0][addr as usize] >> shift) & 1;
                        let color32: u32 = if cc != 0 { 0xFFFFFFFF } else { 0x00000000 };
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < 1024 && b < 1024 {
                                    vga_framebuffer[a][b] = color32;
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn vga_writeport() -> WriteB {
    Rc::new(RefCell::new(move |port, value| unsafe {
        match port {
            0x3B4 => {
                if (vga_misc & 1) == 0 {
                    vga_writecrtci(value);
                }
            }
            0x3B5 => {
                if (vga_misc & 1) == 0 {
                    vga_writecrtcd(value);
                }
            }
            0x3C0 | 0x3C1 => {
                if vga_attrflipflop == 0 {
                    vga_attri = value & 0x1F;
                    vga_attrpal = value & 0x20;
                } else if vga_attri < 0x15 {
                    vga_attrd[vga_attri as usize] = value;
                }
                vga_attrflipflop ^= 1;
            }
            0x3C7 => {
                vga_DAC.state = VGA_DAC_MODE_READ as u8;
                vga_DAC.index = value;
                vga_DAC.step = 0;
            }
            0x3C8 => {
                vga_DAC.state = VGA_DAC_MODE_WRITE as u8;
                vga_DAC.index = value;
                vga_DAC.step = 0;
            }
            0x3C9 => {
                let a = vga_DAC.index as usize;
                let b = vga_DAC.step as usize;
                if a < vga_DAC.pal.len() && b < vga_DAC.pal[0].len() {
                    vga_DAC.pal[a][b] = value & 0x3F;
                }
                vga_DAC.step += 1;
                if vga_DAC.step == 3 {
                    let idx = vga_DAC.index as usize;
                    vga_palette[idx][0] = vga_DAC.pal[idx][0] << 2;
                    vga_palette[idx][1] = vga_DAC.pal[idx][1] << 2;
                    vga_palette[idx][2] = vga_DAC.pal[idx][2] << 2;
                    vga_DAC.step = 0;
                    vga_DAC.index = vga_DAC.index.wrapping_add(1);
                }
            }
            0x3C2 => {
                vga_misc = value;
            }
            0x3C4 => {
                vga_seqi = value & 0x1F;
            }
            0x3C5 => {
                if vga_seqi < 0x05 {
                    vga_seqd[vga_seqi as usize] = value;
                    match vga_seqi {
                        0x01 => {
                            vga_dots = if (value & 0x01) != 0 { 8 } else { 9 };
                            vga_dbl = if (value & 0x08) != 0 { 1 } else { 0 };
                            vga_calcscreensize();
                        }
                        0x02 => {
                            vga_enableplane = value & 0x0F;
                        }
                        _ => {}
                    }
                }
            }
            0x3CE => {
                vga_gfxi = value & 0x1F;
            }
            0x3CF => {
                if vga_gfxi < 0x09 {
                    vga_gfxd[vga_gfxi as usize] = value;
                    match vga_gfxi {
                        0x03 => {
                            vga_rotate = value & 7;
                            vga_logicop = (value >> 3) & 3;
                        }
                        0x04 => {
                            vga_readmap = value & 3;
                        }
                        0x05 => {
                            vga_wmode = value & 3;
                            vga_rmode = (value >> 3) & 1;
                            vga_shiftmode = (value >> 5) & 3;
                        }
                        0x06 => {
                            vga_calcmemorymap();
                        }
                        _ => {}
                    }
                }
            }
            0x3D4 => {
                if (vga_misc & 1) == 1 {
                    vga_writecrtci(value);
                }
            }
            0x3D5 => {
                if (vga_misc & 1) == 1 {
                    vga_writecrtcd(value);
                }
            }
            _ => {}
        }
    }))
}

pub fn vga_readport() -> ReadB {
    Rc::new(RefCell::new(move |port| unsafe {
        let ret = match port {
            0x3B4 => {
                if (vga_misc & 1) == 0 {
                    return vga_readcrtci();
                }
                0xFF
            }
            0x3B5 => {
                if (vga_misc & 1) == 0 {
                    return vga_readcrtcd();
                }
                0xFF
            }
            0x3C0 => {
                if vga_attrflipflop == 0 {
                    vga_attri | vga_attrpal
                } else if vga_attri < 0x15 {
                    vga_attrd[vga_attri as usize]
                } else {
                    0xFF
                }
            }
            0x3C1 => {
                if vga_attri < 0x15 {
                    return vga_attrd[vga_attri as usize];
                }
                0xFF
            }
            0x3C4 => return vga_seqi,
            0x3C5 => {
                if vga_seqi < 0x05 {
                    return vga_seqd[vga_seqi as usize];
                }
                0xFF
            }
            0x3C7 => return vga_DAC.state,
            0x3C8 => return vga_DAC.index,
            0x3C9 => {
                let idx = min(255, vga_DAC.index as usize);
                let stp = min(2, vga_DAC.step as usize);

                let value = vga_DAC.pal[idx][stp];
                vga_DAC.step += 1;
                if vga_DAC.step >= 3 {
                    vga_DAC.step = 0;
                    vga_DAC.index = vga_DAC.index.wrapping_add(1);
                }
                value
            }
            0x3CC => return vga_misc,
            0x3CE => return vga_gfxi,
            0x3CF => {
                if vga_gfxi < 0x09 {
                    return vga_gfxd[vga_gfxi as usize];
                }
                0xFF
            }
            0x3D4 => {
                if (vga_misc & 1) == 1 {
                    return vga_readcrtci();
                }
                0xFF
            }
            0x3D5 => {
                if (vga_misc & 1) == 1 {
                    return vga_readcrtcd();
                }
                0xFF
            }
            0x3DA => {
                vga_attrflipflop = 0; //because VGA is weird
                return vga_status1;
            }
            _ => 0xFF,
        };
        ret
    }))
}

pub fn vga_blinkCallback() -> TimerCallBack {
    Box::new(|| -> Option<TimerRequest> {
        unsafe {
            vga_cursor_blink_state ^= 1;
            None
        }
    })
}

pub fn vga_hblankCallback() -> TimerCallBack {
    Box::new(|| -> Option<TimerRequest> {
        unsafe {
            // vga_timing.get_mut().unwrap().timerEnable(vga_hblankEndTimer);
            vga_status1 |= 0x01;
            vga_curScanline = vga_curScanline.wrapping_add(1);
            if vga_curScanline as u64 == vga_vblankstart {
                vga_status1 |= 0x08;
            } else if vga_curScanline as u64 == vga_vblankend {
                vga_curScanline = 0;
                vga_status1 &= 0xF7;
            }
            Some(TimerRequest {
                enabled: true,
                id: vga_hblankEndTimer,
            })
        }
    })
}

pub fn vga_hblankEndCallback() -> TimerCallBack {
    Box::new(|| -> Option<TimerRequest> {
        unsafe {
            // vga_timing.get_mut().unwrap().timerDisable(vga_hblankEndTimer);
            vga_status1 &= 0xFE;
            Some(TimerRequest {
                enabled: false,
                id: vga_hblankEndTimer,
            })
        }
    })
}

pub fn vga_drawCallback() -> TimerCallBack {
    Box::new(|| -> Option<TimerRequest> {
        unsafe {
            vga_doRender = true;
            vga_doBlit = true;
            None
        }
    })
}

fn renderer(running: Arc<Mutex<bool>>) -> impl FnMut() {
    move || unsafe {
        while *running.lock().unwrap() {
            if vga_doRender {
                vga_update(0, 0, vga_w - 1, vga_h - 1);
                vga_doRender = false;
            }

            if vga_doBlit {
                let con = sdl_console.get_mut().unwrap();
                con.lock().unwrap().blit(
                    vga_framebuffer.as_mut_ptr() as *mut u32,
                    vga_w as i32,
                    vga_h as i32,
                    (1024 * size_of::<u32>()) as i32,
                );
                vga_doBlit = false;
            } else {
                thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

pub fn vga_writememory() -> WriteB {
    Rc::new(RefCell::new(|addr, value| unsafe {
        if (vga_misc & 0x02) == 0 {
            return; //RAM writes are disabled
        }

        let mut addr = addr as usize - 0xA0000;
        addr = (addr - vga_membase as usize) & vga_memmask as usize;

        if (vga_gfxd[0x05] & 0x10) != 0 {
            //host odd/even mode (text)
            vga_RAM[addr & 1][addr >> 1] = value;
            return;
        }

        if (vga_seqd[0x04] & 0x08) != 0 {
            //chain-4
            vga_RAM[addr & 3][addr >> 2] = value;
            return;
        }

        match vga_wmode {
            0 => {
                for plane in 0..4 {
                    if (vga_enableplane & (1 << plane)) != 0 {
                        //are we allowed to write to this plane?
                        let temp = if (vga_gfxd[0x01] & (1 << plane)) != 0 {
                            //test enable set/reset bit for plane
                            if (vga_gfxd[0x00] & (1 << plane)) != 0 {
                                0xFF
                            } else {
                                0x00
                            } //set/reset expansion as source data
                        } else {
                            //host data as source
                            vga_dorotate(value)
                        };

                        let temp = vga_dologic(temp, vga_latch[plane as usize]);
                        let temp = (temp & vga_gfxd[0x08])
                            | (vga_latch[plane as usize] & (!vga_gfxd[0x08]));
                        vga_RAM[plane as usize][addr] = temp;
                    }
                }
            }
            1 => {
                for plane in 0..4 {
                    if (vga_enableplane & (1 << plane)) != 0 {
                        vga_RAM[plane as usize][addr as usize] = vga_latch[plane as usize];
                    }
                }
            }
            2 => {
                for plane in 0..4 {
                    if (vga_enableplane & (1 << plane)) != 0 {
                        let temp = if (value & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let temp = vga_dologic(temp, vga_latch[plane as usize]);
                        let temp = (temp & vga_gfxd[0x08])
                            | (vga_latch[plane as usize] & (!vga_gfxd[0x08]));
                        vga_RAM[plane as usize][addr as usize] = temp;
                    }
                }
            }
            3 => {
                for plane in 0..4 {
                    if (vga_enableplane & (1 << plane)) != 0 {
                        let temp = if (vga_gfxd[0x00] & (1 << plane)) != 0 {
                            0xFF
                        } else {
                            0x00
                        };
                        let temp =
                            (vga_dorotate(value) & vga_gfxd[0x08]) | (temp & (!vga_gfxd[0x08])); //bit mask logic
                        vga_RAM[plane as usize][addr as usize] = temp;
                    }
                }
            }
            _ => {}
        }
    }))
}

pub fn vga_readmemory() -> ReadB {
    Rc::new(RefCell::new(|addr| unsafe {
        let mut addr = addr as usize - 0xA0000;
        addr = (addr - vga_membase as usize) & vga_memmask as usize;

        if (vga_gfxd[0x05] & 0x10) != 0 {
            //host odd/even mode (text)
            return vga_RAM[addr & 1][addr >> 1];
        }

        if (vga_seqd[0x04] & 0x08) != 0 {
            //chain-4
            return vga_RAM[addr & 3][addr >> 2];
        }

        vga_latch[0] = vga_RAM[0][addr];
        vga_latch[1] = vga_RAM[1][addr];
        vga_latch[2] = vga_RAM[2][addr];
        vga_latch[3] = vga_RAM[3][addr];

        if vga_rmode == 0 {
            if (vga_readmap as usize) < vga_RAM.len() {
                return vga_RAM[vga_readmap as usize][addr];
            }
        }
        let mut ret: u8 = 0;
        for plane in 0..4 {
            if (vga_gfxd[0x07] & (1 << plane)) != 0 {
                //color don't care bit check
                if (vga_RAM[plane as usize][addr] & 0x0F) == (vga_gfxd[0x02] & 0x0F) {
                    //compare RAM value with color compare register
                    ret |= 1 << plane; //set bit if true
                }
            }
        }
        ret
    }))
}

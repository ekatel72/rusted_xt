#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

use crate::modules::video::sdlconsole::{sdlconsole_blit, timing_getFreq};
use crate::timing::{
    TIMING_ENABLED, timing_addTimer, timing_timerDisable, timing_timerEnable,
    timing_updateInterval, timing_updateIntervalFreq,
};
use crate::types::{
    ReadB, StartRoutine, WriteB, free, malloc, pthread_create, pthread_exit, pthread_t, running,
};

use crate::memory::{memory_mapCallbackRegister, memory_mapRegister};
use crate::ports::ports_cbRegister;
use crate::utility::{utility_loadFile, utility_sleep};
use core::cmp::{max, min};
use core::ffi::{CStr, c_double, c_int, c_uchar, c_uint, c_ulong, c_ushort, c_void};
use core::mem::size_of;
use core::ptr::null_mut;
// use core::slice::from_raw_parts_mut;

#[repr(C)]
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

#[unsafe(no_mangle)]
pub static mut vga_lockFPS: f64 = 0.0;

static mut vga_renderThreadID: pthread_t = 0;

static vga_fontbases: [c_uint; 8] = [
    0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000,
];
// const vga_fontbases: [c_uint; 8] = [ 0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000 ];

static mut vga_palette: [[c_uchar; 3usize]; 256usize] = [[0; 3usize]; 256usize];
static mut VBIOS: [c_uchar; 32768] = [0; 32768];

static mut vga_DAC: VGADAC_t = VGADAC_t {
    state: 0,
    index: 0,
    step: 0,
    pal: [[0; 3]; 256],
};
static mut vga_framebuffer: [[c_uint; 1024]; 1024] = [[0; 1024]; 1024];
static mut vga_dots: c_uint = 8;
static mut vga_w: c_uint = 640;
static mut vga_h: c_uint = 400;
static mut vga_membase: c_uint = 0;
static mut vga_memmask: c_uint = 0;
// static mut vga_cursorloc: c_ushort = 0;
static mut vga_dbl: c_uchar = 0;
static mut vga_crtci: c_uchar = 0;
static mut vga_crtcd: [c_uchar; 0x19] = [0; 0x19];
static mut vga_attri: c_uchar = 0;
static mut vga_attrd: [c_uchar; 0x15] = [0; 0x15];
static mut vga_attrflipflop: c_uchar = 0;
static mut vga_attrpal: c_uchar = 0x20;
static mut vga_gfxi: c_uchar = 0;
static mut vga_gfxd: [c_uchar; 0x09] = [0; 0x09];
static mut vga_seqi: c_uchar = 0;
static mut vga_seqd: [c_uchar; 0x05] = [0; 0x05];
static mut vga_misc: c_uchar = 0;
// static mut vga_status0: c_uchar = 0;
static mut vga_status1: c_uchar = 0;
static mut vga_cursor_blink_state: c_uchar = 0;
static mut vga_wmode: c_uchar = 0;
static mut vga_rmode: c_uchar = 0;
static mut vga_shiftmode: c_uchar = 0;
static mut vga_rotate: c_uchar = 0;
static mut vga_logicop: c_uchar = 0;
static mut vga_enableplane: c_uchar = 0;
static mut vga_readmap: c_uchar = 0;
static mut vga_scandbl: c_uchar = 0;
// static mut vga_hdbl: c_uchar = 0;
// static mut vga_bpp: c_uchar = 0;
static mut vga_latch: [c_uchar; 4] = [0; 4];
static mut vga_RAM: [*mut c_uchar; 4] = [null_mut(); 4]; //4 planes

static mut vga_hblankstart: c_ulong = 0;
static mut vga_hblankend: c_ulong = 0;
static mut vga_hblanklen: c_ulong = 0;
static mut vga_dispinterval: c_ulong = 0;
static mut vga_hblankinterval: c_ulong = 0;
static mut vga_htotal: c_ulong = 0;
static mut vga_vblankstart: c_ulong = 0;
static mut vga_vblankend: c_ulong = 0;
static mut vga_vblanklen: c_ulong = 0;
static mut vga_vblankinterval: c_ulong = 0;
static mut vga_frameinterval: c_ulong = 0;
static mut vga_doRender: c_uchar = 0;
static mut vga_doBlit: c_uchar = 0;
static mut vga_targetFPS: c_double = 60.0;

static mut vga_hblankTimer: c_uint = 0;
static mut vga_hblankEndTimer: c_uint = 0;
static mut vga_drawTimer: c_uint = 0;
static mut vga_curScanline: c_ushort = 0;

fn vga_color(c: c_uint) -> c_uint {
    unsafe {
        if c >= 256 {
            return 0;
        }
        vga_palette[c as usize][2] as c_uint
            | ((vga_palette[c as usize][1] as c_uint) << 8)
            | ((vga_palette[c as usize][0] as c_uint) << 16)
    }
}

fn vga_dorotate(v: c_uchar) -> c_uchar {
    unsafe { ((v >> vga_rotate) | (v << (8 - vga_rotate))) as c_uchar }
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
        vga_w = (1 + vga_crtcd[0x01] as c_uint - (((vga_crtcd[0x05] & 0x60) as c_uint) >> 5))
            * vga_dots;
        vga_h = (1 + vga_crtcd[0x12] as c_uint)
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

fn vga_readcrtci() -> c_uchar {
    unsafe {
        return vga_crtci;
    }
}

fn vga_readcrtcd() -> c_uchar {
    unsafe {
        if vga_crtci < 0x19 {
            vga_crtcd[vga_crtci as usize]
        } else {
            0xFF
        }
    }
}

fn vga_writecrtci(value: c_uchar) {
    unsafe {
        vga_crtci = value & 0x1F;
    }
}

fn vga_writecrtcd(value: c_uchar) {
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

fn vga_dologic(value: c_uchar, latch: c_uchar) -> c_uchar {
    unsafe {
        match vga_logicop {
            0 => value,
            1 => value & latch,
            2 => value | latch,
            _ => value ^ latch,
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_init() -> c_int {
    unsafe {
        for y in 0..400 {
            for x in 0..640 {
                vga_framebuffer[y][x] = vga_color(0);
            }
        }
        sdlconsole_blit(
            vga_framebuffer.as_mut_ptr() as *mut c_uint,
            640,
            400,
            1024 * size_of::<c_uint>() as c_int,
        );

        if vga_lockFPS >= 1.0 {
            vga_targetFPS = vga_lockFPS;
        }
        timing_addTimer(
            vga_blinkCallback as *mut c_void,
            null_mut(),
            3.75,
            TIMING_ENABLED,
        );
        vga_drawTimer = timing_addTimer(
            vga_drawCallback as *mut c_void,
            null_mut(),
            vga_targetFPS,
            TIMING_ENABLED,
        );
        vga_hblankTimer = timing_addTimer(
            vga_hblankCallback as *mut c_void,
            null_mut(),
            10000.0,
            TIMING_ENABLED,
        ); //nonsense frequency values to begin with is fine
        vga_hblankEndTimer = timing_addTimer(
            vga_hblankEndCallback as *mut c_void,
            null_mut(),
            100.0,
            TIMING_ENABLED,
        ); //same here
        vga_curScanline = 0;

        let mut i: c_int = 0;
        while i < 4 {
            //4 planes of 64 KB (It's actually 64K addresses on a 32-bit data bus on real VGA hardware)
            vga_RAM[i as usize] = malloc(65536) as *mut c_uchar;
            if vga_RAM[i as usize].is_null() {
                break;
            }
            i += 1;
        }

        if i < 4 {
            //If there was an allocation error
            i -= 1;
            while i >= 0 {
                //step back through any successfully allocated chunks
                free(vga_RAM[i as usize] as *mut c_void); //and free them
                i -= 1;
            }
            return -1;
        }

        pthread_create(
            &mut vga_renderThreadID,
            null_mut(),
            vga_renderThread as *mut StartRoutine,
            null_mut(),
        );

        ports_cbRegister(
            0x3B4,
            39,
            vga_readport as *mut ReadB,
            null_mut(),
            vga_writeport as *mut WriteB,
            null_mut(),
            null_mut(),
        );
        memory_mapCallbackRegister(
            0xA0000,
            0x20000,
            vga_readmemory as *mut ReadB,
            vga_writememory as *mut WriteB,
            null_mut(),
        );

        let cs: &CStr = c"roms/video/et4000.bin";
        if utility_loadFile(VBIOS.as_mut_ptr(), 32768, cs.as_ptr() as *mut c_uchar) != 0 {
            return -1;
        }
        memory_mapRegister(0xC0000, 32768, VBIOS.as_mut_ptr(), null_mut());

        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_updateScanlineTiming() {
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

        let pixelclock_ratio = timing_getFreq() as f64 / pixelclock; //get ratio of pixel clock vs our timer frequency for interval calculations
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

        timing_updateInterval(vga_hblankTimer, vga_dispinterval);
        timing_updateInterval(vga_hblankEndTimer, vga_hblankinterval);
        timing_timerEnable(vga_hblankTimer);
        timing_timerDisable(vga_hblankEndTimer);
        if vga_lockFPS == 0.0 {
            timing_updateIntervalFreq(vga_drawTimer, vga_targetFPS);
        }
    }
}

fn vga_textmode_update(start_x: c_uint, end_x: c_uint, start_y: c_uint, end_y: c_uint) {
    unsafe {
        let hchars = if vga_dbl != 0 { 40 } else { 80 };
        let divx = max(1, if vga_dbl != 0 { vga_dots * 2 } else { vga_dots });
        let cursorenable = if (vga_crtcd[0x0A] & 0x20) != 0 { 0 } else { 1 };
        let idx = min(7, vga_seqd[0x03 as usize] as usize);
        let fontbase = vga_fontbases[idx];
        // let dup9 = if (vga_attrd[0x10] & 0x04) != 0 {0} else {1};
        let dup9 = 1;
        vga_scandbl = 0;

        let cursorloc = ((vga_crtcd[0xE] as c_uint) << 8) | vga_crtcd[0xF] as c_uint;

        let startaddr = ((vga_crtcd[0xC] as c_uint) << 8) | vga_crtcd[0xD] as c_uint;
        let cursor_x = cursorloc % hchars;
        let cursor_y = cursorloc / hchars;
        for scy in start_y..=end_y {
            let maxscan: c_uint = (vga_crtcd[0x09] as c_uint & 0x1F) + 1;
            let y = scy / maxscan;
            for scx in start_x..=end_x {
                let x = scx / divx;
                let addr = startaddr + (y * hchars) + x;
                let cc = *vga_RAM[0].offset(addr as isize);
                let attr = *vga_RAM[1].offset(addr as isize);
                let blink = (attr & 0x80) != 0;
                let mut fontdata = *vga_RAM[2]
                    .offset(fontbase as isize + (cc as isize * 32) + (scy % maxscan) as isize);
                let dots = max(1, vga_dots);
                let mut charcolumn: c_uint = (scx >> (if vga_dbl != 0 { 1 } else { 0 })) % dots;
                if dup9 != 0 && (charcolumn == 0) && (cc >= 0xC0) && (cc <= 0xDF) {
                    charcolumn = 1;
                }
                fontdata = (fontdata >> ((vga_dots - 1) - charcolumn)) & 1;
                if (y == cursor_y)
                    && (x == cursor_x)
                    && ((scy % 16) as c_uchar
                        >= (vga_crtcd[VGA_REG_DATA_CURSOR_BEGIN as usize] & 31))
                    && ((scy % 16) as c_uchar <= (vga_crtcd[VGA_REG_DATA_CURSOR_END as usize] & 31))
                    && vga_cursor_blink_state != 0
                    && cursorenable != 0
                {
                    //cursor should be displayed
                    let mut color32: c_uint = vga_attrd[attr as usize & 0x0F] as c_uint
                        | (vga_attrd[0x14] << 4) as c_uint;
                    if (vga_attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as c_uint;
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
                    let mut color32: c_uint =
                        vga_attrd[idx] as c_uint | (vga_attrd[0x14] << 4) as c_uint;
                    if (vga_attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as c_uint;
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_update(
    start_x: c_uint,
    start_y: c_uint,
    end_x: c_uint,
    end_y: c_uint,
) {
    unsafe {
        if (vga_attrd[0x10] & 1) == 0 {
            //graphics mode disable
            vga_textmode_update(start_x, end_x, start_y, end_y);
            return;
        }

        let (xscanpixels, yscanpixels) = if (vga_shiftmode & 0x02) != 0 {
            (2, (vga_crtcd[0x09] as c_uint & 0x1F) + 1)
        } else {
            (
                if (vga_seqd[0x01] & 0x08) != 0 { 2 } else { 1 },
                if (vga_crtcd[0x09] & 0x80) != 0 { 2 } else { 1 },
            )
        };
        let (mode, pixelsperbyte): (VgaMode, c_uint) = match vga_shiftmode {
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
        let startaddr = ((vga_crtcd[0xC] as c_uint) << 8) | vga_crtcd[0xD] as c_uint;
        match mode {
            VgaMode::Graphics_8bpp => {
                for scy in (start_y..=end_y).step_by(yscanpixels as usize) {
                    let y = scy / yscanpixels;
                    for scx in (start_x..=end_x).step_by(xscanpixels as usize) {
                        let x = scx / xscanpixels;
                        let mut addr = ((y * xstride) + x) & 0xFFFF;
                        let plane = (addr & 3) as usize;
                        addr = (addr >> 2) + startaddr;
                        let cc = *vga_RAM[plane].offset((addr & 0xFFFF) as isize);
                        let color32 = vga_color(cc as c_uint);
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
                        let cnt = (addr & 0xFFFF) as isize;
                        let mut cc = (*vga_RAM[0].offset(cnt) >> shift) & 1;
                        cc |= ((*vga_RAM[1].offset(cnt) >> shift) & 1) << 1;
                        cc |= ((*vga_RAM[2].offset(cnt) >> shift) & 1) << 2;
                        cc |= ((*vga_RAM[3].offset(cnt) >> shift) & 1) << 3;
                        //determine index into actual DAC palette
                        let mut color32: c_uint =
                            vga_attrd[cc as usize] as c_uint | (vga_attrd[0x14] as c_uint) << 4;
                        if (vga_attrd[0x10] & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((vga_attrd[0x14] as c_uint & 3) << 4);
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
                        let cc = (*vga_RAM[(addr & 1) as usize].offset((addr >> 1) as isize)
                            >> shift)
                            & 3;
                        //determine index into actual DAC palette
                        let mut color32 =
                            vga_attrd[cc as usize] as c_uint | (vga_attrd[0x14] << 4) as c_uint;
                        if (vga_attrd[0x10] & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((vga_attrd[0x14] & 3) << 4) as c_uint;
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
                        let cc = (*vga_RAM[0].offset(addr as isize) >> shift) & 1;
                        let color32: c_uint = if cc != 0 { 0xFFFFFFFF } else { 0x00000000 };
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_writeport(_: *mut c_void, port: c_ushort, value: c_uchar) {
    unsafe {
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
                vga_DAC.state = VGA_DAC_MODE_READ as c_uchar;
                vga_DAC.index = value;
                vga_DAC.step = 0;
            }
            0x3C8 => {
                vga_DAC.state = VGA_DAC_MODE_WRITE as c_uchar;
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
                    vga_palette[vga_DAC.index as usize][0] =
                        vga_DAC.pal[vga_DAC.index as usize][0] << 2;
                    vga_palette[vga_DAC.index as usize][1] =
                        vga_DAC.pal[vga_DAC.index as usize][1] << 2;
                    vga_palette[vga_DAC.index as usize][2] =
                        vga_DAC.pal[vga_DAC.index as usize][2] << 2;
                    vga_DAC.step = 0;
                    vga_DAC.index += 1;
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
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_readport(_: *mut c_void, port: c_ushort) -> c_uchar {
    unsafe {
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
                    vga_DAC.index += 1;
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
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_blinkCallback(_: *mut c_void) {
    unsafe {
        vga_cursor_blink_state ^= 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_hblankCallback(_: *mut c_void) {
    unsafe {
        timing_timerEnable(vga_hblankEndTimer);
        vga_status1 |= 0x01;
        vga_curScanline += 1;
        if vga_curScanline as c_ulong == vga_vblankstart {
            vga_status1 |= 0x08;
        } else if vga_curScanline as c_ulong == vga_vblankend {
            vga_curScanline = 0;
            vga_status1 &= 0xF7;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_hblankEndCallback(_: *mut c_void) {
    unsafe {
        timing_timerDisable(vga_hblankEndTimer);
        vga_status1 &= 0xFE;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_drawCallback(_: *mut c_void) {
    unsafe {
        vga_doRender = 1;
        vga_doBlit = 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_renderThread(_cpu: *mut c_void) -> *mut c_void {
    unsafe {
        while running != 0 {
            if vga_doRender == 1 {
                vga_update(0, 0, vga_w - 1, vga_h - 1);
                vga_doRender = 0;
            }

            if vga_doBlit == 1 {
                sdlconsole_blit(
                    vga_framebuffer.as_mut_ptr() as *mut c_uint,
                    vga_w as c_int,
                    vga_h as c_int,
                    (1024 * size_of::<c_uint>()) as c_int,
                );
                vga_doBlit = 0;
            } else {
                utility_sleep(1);
            }
        }
        pthread_exit(null_mut())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_writememory(_: *mut c_void, mut addr: c_uint, value: c_uchar) {
    unsafe {
        if (vga_misc & 0x02) == 0 {
            return; //RAM writes are disabled
        }

        addr -= 0xA0000;
        addr = (addr - vga_membase) & vga_memmask;

        if (vga_gfxd[0x05] & 0x10) != 0 {
            //host odd/even mode (text)
            (*vga_RAM[(addr & 1) as usize].offset((addr >> 1) as isize)) = value;
            return;
        }

        if (vga_seqd[0x04] & 0x08) != 0 {
            //chain-4
            (*vga_RAM[(addr & 3) as usize].offset((addr >> 2) as isize)) = value;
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
                        (*vga_RAM[plane as usize].offset(addr as isize)) = temp;
                    }
                }
            }
            1 => {
                for plane in 0..4 {
                    if (vga_enableplane & (1 << plane)) != 0 {
                        (*vga_RAM[plane as usize].offset(addr as isize)) =
                            vga_latch[plane as usize];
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
                        (*vga_RAM[plane as usize].offset(addr as isize)) = temp;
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
                        (*vga_RAM[plane as usize].offset(addr as isize)) = temp;
                    }
                }
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_readmemory(_: *mut c_void, mut addr: c_uint) -> c_uchar {
    unsafe {
        addr -= 0xA0000;
        addr = (addr - vga_membase) & vga_memmask;

        if (vga_gfxd[0x05] & 0x10) != 0 {
            //host odd/even mode (text)
            return *vga_RAM[(addr & 1) as usize].offset((addr >> 1) as isize);
        }

        if (vga_seqd[0x04] & 0x08) != 0 {
            //chain-4
            return *vga_RAM[(addr & 3) as usize].offset((addr >> 2) as isize);
        }

        vga_latch[0] = *vga_RAM[0].offset(addr as isize);
        vga_latch[1] = *vga_RAM[1].offset(addr as isize);
        vga_latch[2] = *vga_RAM[2].offset(addr as isize);
        vga_latch[3] = *vga_RAM[3].offset(addr as isize);

        if vga_rmode == 0 {
            if (vga_readmap as usize) < vga_RAM.len() {
                return *vga_RAM[vga_readmap as usize].offset(addr as isize);
            }
        }
        let mut ret: c_uchar = 0;
        for plane in 0..4 {
            if (vga_gfxd[0x07] & (1 << plane)) != 0 {
                //color don't care bit check
                if (*vga_RAM[plane as usize].offset(addr as isize) & 0x0F)
                    == (vga_gfxd[0x02] & 0x0F)
                {
                    //compare RAM value with color compare register
                    ret |= 1 << plane; //set bit if true
                }
            }
        }
        ret
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn vga_dumpregs() {}

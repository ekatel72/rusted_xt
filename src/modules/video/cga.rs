#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

use crate::modules::video::sdlconsole::sdlconsole_blit;
use crate::types::{
    ReadB, StartRoutine, TIMING_ENABLED, WriteB, malloc, memory_mapCallbackRegister,
    ports_cbRegister, pthread_create, pthread_t, running, timing_addTimer, utility_loadFile,
    utility_sleep,
};

use core::cmp::min;
use core::ffi::{CStr, c_int, c_uchar, c_uint, c_ulong, c_ushort, c_void};
use core::mem::size_of;
use core::ptr::null_mut;
use core::slice::from_raw_parts_mut;

pub const CGA_BLACK: c_uchar = 0;
// pub const CGA_BLUE: c_uchar = 1;
// pub const CGA_GREEN: c_uchar = 2;
// pub const CGA_CYAN: c_uchar = 3;
// pub const CGA_RED: c_uchar = 4;
// pub const CGA_MAGENTA: c_uchar = 5;
// pub const CGA_BROWN: c_uchar = 6;
// pub const CGA_LIGHT_GRAY: c_uchar = 7;
// pub const CGA_DARK_GRAY: c_uchar = 8;
// pub const CGA_LIGHT_BLUE: c_uchar = 9;
// pub const CGA_LIGHT_GREEN: c_uchar = 10;
// pub const CGA_LIGHT_CYAN: c_uchar = 11;
// pub const CGA_LIGHT_RED: c_uchar = 12;
// pub const CGA_LIGHT_MAGENTA: c_uchar = 13;
// pub const CGA_YELLOW: c_uchar = 14;
// pub const CGA_WHITE: c_uchar = 15;
pub const CGA_REG_DATA_CURSOR_BEGIN: c_uint = 10;
pub const CGA_REG_DATA_CURSOR_END: c_uint = 11;
pub const CGA_MODE_TEXT_40X25: c_uint = 0;
pub const CGA_MODE_TEXT_80X25: c_uint = 1;
pub const CGA_MODE_GRAPHICS_LO: c_uint = 2;
pub const CGA_MODE_GRAPHICS_HI: c_uint = 3;

const CGA_VRAM_SIZE: c_uint = 16384;
const HEIGHT_2: c_uint = 400;
const WIDTH: c_uint = 640;

pub const cga_palette: [[c_uchar; 3usize]; 16usize] = [
    [0x00, 0x00, 0x00], //black
    [0x00, 0x00, 0xAA], //blue
    [0x00, 0xAA, 0x00], //green
    [0x00, 0xAA, 0xAA], //cyan
    [0xAA, 0x00, 0x00], //red
    [0xAA, 0x00, 0xAA], //magenta
    [0xAA, 0x55, 0x00], //brown
    [0xAA, 0xAA, 0xAA], //light gray
    [0x55, 0x55, 0x55], //dark gray
    [0x55, 0x55, 0xFF], //light blue
    [0x55, 0xFF, 0x55], //light green
    [0x55, 0xFF, 0xFF], //light cyan
    [0xFF, 0x55, 0x55], //light red
    [0xFF, 0x55, 0xFF], //light magenta
    [0xFF, 0xFF, 0x55], //yellow
    [0xFF, 0xFF, 0xFF], //white
];

const cga_gfxpal: [[[c_uchar; 4]; 2]; 2] = [
    //palettes for 320x200 graphics mode
    [
        [0, 2, 4, 6], //normal palettes
        [0, 3, 5, 7],
    ],
    [
        [0, 10, 12, 14], //intense palettes
        [0, 11, 13, 15],
    ],
];

static mut cga_font: [c_uchar; 4096] = [0; 4096];
static mut cga_framebuffer: [[c_uint; HEIGHT_2 as usize]; WIDTH as usize] =
    [[0; HEIGHT_2 as usize]; WIDTH as usize];
static mut cga_indexreg: c_uchar = 0;
static mut cga_datareg: [c_uchar; 256] = [0; 256];
static mut cga_regs: [c_uchar; 16] = [0; 16];
static mut cga_cursor_blink_state: c_uchar = 0;
static mut cga_RAM: *mut c_uchar = null_mut();
static mut cga_doDraw: c_uchar = 1;
static mut cga_renderThreadID: pthread_t = 0;

unsafe extern "C" {
    pub fn pthread_exit(__retval: *mut c_void) -> !;
}

fn cga_color(c: c_uchar) -> c_uint {
    if c >= 16 {
        return 0;
    }
    cga_palette[c as usize][2] as c_uint
        | ((cga_palette[c as usize][1] as c_uint) << 8)
        | ((cga_palette[c as usize][0] as c_uint) << 16)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_init() -> c_int {
    unsafe {
        let cs: &CStr = c"roms/video/cgachar.bin";
        if utility_loadFile(cga_font.as_mut_ptr(), 4096, cs.as_ptr() as *mut c_uchar) != 0 {
            return -1;
        }

        for y in 0..min(cga_framebuffer.len(), HEIGHT_2 as usize) {
            for x in 0..min(cga_framebuffer[y].len(), WIDTH as usize) {
                cga_framebuffer[y][x] = cga_color(CGA_BLACK);
            }
        }
        sdlconsole_blit(
            cga_framebuffer.as_mut_ptr() as *mut c_uint,
            WIDTH as c_int,
            HEIGHT_2 as c_int,
            WIDTH as c_int * size_of::<c_uint>() as c_int,
        );

        timing_addTimer(
            cga_blinkCallback as *mut c_void,
            null_mut(),
            3.0,
            TIMING_ENABLED,
        );
        timing_addTimer(
            cga_scanlineCallback as *mut c_void,
            null_mut(),
            62800.0,
            TIMING_ENABLED,
        );
        timing_addTimer(
            cga_drawCallback as *mut c_void,
            null_mut(),
            60.0,
            TIMING_ENABLED,
        );
        /*
            NOTE: CGA scanlines are clocked at 15.7 KHz. We are breaking each scanline into
            four parts and using the last part as a very approximate horizontal retrace period.

            15700 x 4 = 62800

            See cga_scanlineCallback function for more details.
        */

        cga_RAM = malloc(CGA_VRAM_SIZE as c_ulong) as *mut c_uchar;
        if cga_RAM == null_mut() {
            return -1;
        }

        pthread_create(
            &mut cga_renderThreadID,
            null_mut(),
            cga_renderThread as *mut StartRoutine,
            null_mut(),
        );

        ports_cbRegister(
            0x3D0,
            16,
            cga_readport as *mut ReadB,
            null_mut(),
            cga_writeport as *mut WriteB,
            null_mut(),
            null_mut(),
        );
        memory_mapCallbackRegister(
            0xB8000,
            0x4000,
            cga_readmemory as *mut ReadB,
            cga_writememory as *mut WriteB,
            null_mut(),
        );

        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_update(
    start_x: c_uint,
    start_y: c_uint,
    end_x: c_uint,
    end_y: c_uint,
) {
    unsafe {
        let ram = from_raw_parts_mut(cga_RAM, CGA_VRAM_SIZE as usize);
        let (mode, colorset, intensity, blinkenable): (c_uchar, c_uchar, c_uchar, c_uchar) =
            if (cga_regs[0x8] & 0x02) != 0 {
                //graphics modes
                (
                    if (cga_regs[0x8] & 0x10) != 0 {
                        CGA_MODE_GRAPHICS_HI as c_uchar
                    } else {
                        CGA_MODE_GRAPHICS_LO as c_uchar
                    },
                    if (cga_regs[0x9] & 0x20) != 0 { 1 } else { 0 },
                    if (cga_regs[0x9] & 0x10) != 0 { 1 } else { 0 },
                    0,
                )
            } else {
                //text modes
                (
                    if (cga_regs[0x8] & 0x01) != 0 {
                        CGA_MODE_TEXT_80X25 as c_uchar
                    } else {
                        CGA_MODE_TEXT_40X25 as c_uchar
                    },
                    0,
                    0,
                    if (cga_regs[0x8] & 0x20) != 0 { 1 } else { 0 },
                )
            };
        let startaddr = ((cga_datareg[0x12] as c_uint & 0x3F) << 8) | cga_datareg[0x13] as c_uint;
        let cursorloc = (((cga_datareg[0xE] as c_uint) << 8) & 0xFF00) | cga_datareg[0xF] as c_uint;

        match mode as c_uint {
            CGA_MODE_TEXT_80X25 => {
                let cursor_x = cursorloc % 80;
                let cursor_y = cursorloc / 80;
                for scy in start_y..=end_y {
                    let y = scy / (((cga_datareg[0x09] as c_uint & 0x1F) + 1) * 2);
                    let scy = scy as usize;
                    for scx in start_x..=end_x {
                        let x = scx / 8;
                        let addr = min(CGA_VRAM_SIZE - 1, startaddr as c_uint + ((y * 80) + x) * 2);
                        let cc = ram[addr as usize];
                        let addr = min(CGA_VRAM_SIZE - 2, startaddr as c_uint + ((y * 80) + x) * 2);
                        let mut attr = ram[addr as usize + 1];
                        let blink = attr >> 7;
                        if blinkenable != 0 {
                            //enabling text mode blink attribute limits background color selection
                            attr &= 0x7F;
                        }
                        let fd_size =
                            min(4095, 2048 + (cc as usize * 8) + ((scy as usize % 16) / 2));
                        let mut fontdata = cga_font[fd_size];
                        fontdata = (fontdata >> (7 - (scx % 8))) & 1;
                        let scx = scx as usize;
                        if (y == cursor_y as c_uint)
                            && (x == cursor_x as c_uint)
                            && ((scy % 16) as c_uchar
                                >= (cga_datareg[CGA_REG_DATA_CURSOR_BEGIN as usize] & 31) * 2)
                            && ((scy % 16) as c_uchar
                                <= (cga_datareg[CGA_REG_DATA_CURSOR_END as usize] & 31) * 2)
                            && cga_cursor_blink_state != 0
                            && blinkenable != 0
                        {
                            //cursor should be displayed
                            if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                                cga_framebuffer[scy][scx] = cga_color(attr & 0x0F);
                            }
                        } else {
                            if blinkenable != 0 && blink != 0 && cga_cursor_blink_state == 0 {
                                fontdata = 0; //all pixels in character get background color if blink attribute set and blink visible state is false
                            }
                            if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                                cga_framebuffer[scy][scx] = cga_color(if fontdata != 0 {
                                    attr & 0x0F
                                } else {
                                    attr >> 4
                                });
                            }
                        }
                    }
                }
            }
            CGA_MODE_TEXT_40X25 => {
                let cursor_x = cursorloc % 40;
                let cursor_y = cursorloc / 40;
                for scy in start_y..=end_y {
                    let y = scy / 16;
                    for scx in (start_x..=end_x).step_by(2) {
                        let x = scx / 16;
                        let addr = min(CGA_VRAM_SIZE - 1, startaddr + ((y * 40) + x) * 2);
                        let cc = ram[addr as usize];
                        let addr = min(CGA_VRAM_SIZE - 2, startaddr + ((y * 40) + x) * 2);
                        let mut attr = ram[addr as usize + 1];
                        let blink = attr >> 7;
                        if blinkenable != 0 {
                            //enabling text mode blink attribute limits background color selection
                            attr &= 0x7F;
                        }
                        let fd_size =
                            min(4095, 2048 + (cc as usize * 8) + ((scy as usize % 16) / 2));
                        let mut fontdata = cga_font[fd_size];
                        fontdata = (fontdata >> (7 - ((scx / 2) % 8))) & 1;
                        let scx = scx as usize;
                        let scy = scy as usize;
                        if (y == cursor_y as c_uint)
                            && (x == cursor_x as c_uint)
                            && (((scy % 16) as c_uchar)
                                >= (cga_datareg[CGA_REG_DATA_CURSOR_BEGIN as usize] & 31) * 2)
                            && (((scy % 16) as c_uchar)
                                <= (cga_datareg[CGA_REG_DATA_CURSOR_END as usize] & 31) * 2)
                            && cga_cursor_blink_state != 0
                            && blinkenable != 0
                        {
                            if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                                cga_framebuffer[scy][scx] = cga_color(attr & 0x0F);
                            }
                        } else {
                            if blinkenable != 0 && blink != 0 && cga_cursor_blink_state == 0 {
                                fontdata = 0;
                            }
                            if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                                cga_framebuffer[scy][scx] = cga_color(if fontdata != 0 {
                                    attr & 0x0F
                                } else {
                                    attr >> 4
                                });
                            }
                        }
                        let scx = min(cga_framebuffer.len() - 2, scx as usize);
                        if scy < cga_framebuffer.len()
                            && (scx + 1) < cga_framebuffer[scy].len()
                            && scx < cga_framebuffer[scy].len()
                        {
                            cga_framebuffer[scy][scx + 1] = cga_framebuffer[scy][scx]; //double pixels horizontally
                        }
                    }
                }
            }
            CGA_MODE_GRAPHICS_LO => {
                for scy in (start_y..=end_y).step_by(2) {
                    let scy = scy as usize;
                    let isodd = scy & 2;
                    let y = scy >> 2;
                    for scx in (start_x..=end_x).step_by(2) {
                        let scx = scx as usize;
                        let x = scx >> 1;
                        let addr: usize = min(
                            (CGA_VRAM_SIZE - 1) as usize,
                            if isodd != 0 { 0x2000 } else { 0x0000 } + (y * 80) + (x >> 2),
                        );
                        let mut cc = ram[addr];
                        let it_idx = min(cga_gfxpal.len() - 1, intensity as usize);
                        let cs_idx = min(cga_gfxpal[it_idx].len() - 1, colorset as usize);
                        let cc_idx = (cc >> ((3 - (x & 3)) << 1)) & 3;
                        let cc_idx = min(cga_gfxpal[it_idx][cs_idx].len() - 1, cc_idx as usize);
                        let scx = scx as usize;
                        let scy = scy as usize;
                        cc = cga_gfxpal[it_idx][cs_idx][cc_idx];
                        if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                            cga_framebuffer[scy][scx] = cga_color(cc);
                        }
                        if scy < cga_framebuffer.len()
                            && scx < cga_framebuffer[scy].len()
                            && (scx + 1) < cga_framebuffer[scy].len()
                        {
                            cga_framebuffer[scy][scx + 1] = cga_framebuffer[scy][scx];
                        }
                        if (scy + 1) < cga_framebuffer.len()
                            && (scx + 1) < cga_framebuffer[scy + 1].len()
                            && scx < cga_framebuffer[scy].len()
                        {
                            cga_framebuffer[scy + 1][scx + 1] = cga_framebuffer[scy][scx];
                        }
                        if (scy + 1) < cga_framebuffer.len()
                            && scx < cga_framebuffer[scy + 1].len()
                            && scy < cga_framebuffer.len()
                            && scx < cga_framebuffer[scy].len()
                        {
                            cga_framebuffer[scy + 1][scx] = cga_framebuffer[scy][scx];
                        }
                    }
                }
            }
            CGA_MODE_GRAPHICS_HI => {
                // let cursor_x = cursorloc % 40;
                // let cursor_y = cursorloc / 40;
                for scy in (start_y..=end_y).step_by(2) {
                    let scy = scy as usize;
                    let isodd = scy & 2;
                    let y = scy >> 2;
                    for scx in start_x..=end_x {
                        let scx = scx as usize;
                        let x = scx;
                        let addr = min(
                            (CGA_VRAM_SIZE - 1) as usize,
                            if isodd != 0 { 0x2000 } else { 0x0000 } + (y * 80) + (x >> 3),
                        );
                        let mut cc = ram[addr];
                        cc = ((cc >> (7 - (x & 7))) & 1) * 15;
                        let scx = scx as usize;
                        let scy = scy as usize;
                        if scy < cga_framebuffer.len() && scx < cga_framebuffer[scy].len() {
                            cga_framebuffer[scy][scx] = cga_color(cc);
                        }
                        let scy = min(cga_framebuffer.len() - 2, scy as usize);
                        if (scy + 1) < cga_framebuffer.len()
                            && scx < cga_framebuffer[scy + 1].len()
                            && scy < cga_framebuffer.len()
                            && scx < cga_framebuffer[scy].len()
                        {
                            cga_framebuffer[scy + 1][scx] = cga_framebuffer[scy][scx];
                        }
                    }
                }
            }
            _ => {}
        }

        sdlconsole_blit(
            cga_framebuffer.as_mut_ptr() as *mut c_uint,
            WIDTH as c_int,
            HEIGHT_2 as c_int,
            WIDTH as c_int * (size_of::<c_uint>() as c_int),
        );
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_writeport(_: *mut c_void, port: c_uint, value: c_uchar) {
    unsafe {
        match port {
            0x3D4 => {
                cga_indexreg = value;
            }
            0x3D5 => {
                cga_datareg[min(cga_datareg.len() - 1, cga_indexreg as usize)] = value;
            }
            0x3DA => {}
            _ => {
                cga_regs[min(cga_regs.len() - 1, port as usize - 0x3D0)] = value;
            }
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_readport(_: *mut c_void, port: c_uint) -> c_uchar {
    unsafe {
        match port {
            0x3D4 => {
                return cga_indexreg;
            }
            0x3D5 => {
                return cga_datareg[min(CGA_VRAM_SIZE - 1, cga_indexreg as c_uint) as usize];
            }
            0x3DA => {
                return cga_regs[0xA]; //rand() & 0xF;
            }
            _ => {}
        }
        return cga_regs[min(15, port as usize - 0x3D0)]; //0xFF;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_blinkCallback(_: *mut c_void) {
    unsafe {
        cga_cursor_blink_state ^= 1;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_scanlineCallback(_: *mut c_void) {
    unsafe {
        /*
            NOTE: We are only doing very approximate CGA timing. Breaking the horizontal scan into
            four parts and setting the display inactive bit on 3DAh on the last quarter of it. Being
            more precise shouldn't be necessary and will take much more host CPU time.

            TODO: Look into whether this is true? So far, things are working fine.
        */
        static mut scanline: c_ushort = 0;
        static mut hpart: c_ushort = 0;

        cga_regs[0xA] = 6; //light pen bits always high
        cga_regs[0xA] |= if hpart == 3 { 1 } else { 0 };
        cga_regs[0xA] |= if scanline >= 224 { 8 } else { 0 };

        hpart += 1;
        if hpart == 4 {
            hpart = 0;
            scanline += 1;
        }
        if scanline == 256 {
            scanline = 0;
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_renderThread(_: *mut c_void) -> *mut c_void {
    unsafe {
        while running != 0 {
            if cga_doDraw == 1 {
                cga_update(0, 0, 639, 399);
                cga_doDraw = 0;
            } else {
                utility_sleep(1);
            }
        }
        pthread_exit(null_mut())
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_writememory(_: *mut c_void, addr: c_uint, value: c_uchar) {
    unsafe {
        let addr = addr - 0xB8000;
        if addr < CGA_VRAM_SIZE {
            let arr: &mut [c_uchar] = from_raw_parts_mut(cga_RAM, CGA_VRAM_SIZE as usize);
            arr[addr as usize] = value;
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_readmemory(_: *mut c_void, addr: c_uint) -> c_uchar {
    unsafe {
        let addr = addr - 0xB8000;
        let arr: &mut [c_uchar] = from_raw_parts_mut(cga_RAM, CGA_VRAM_SIZE as usize);
        if addr >= CGA_VRAM_SIZE {
            0xFF
        } else {
            arr[addr as usize]
        }
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cga_drawCallback(_: *mut c_void) {
    unsafe {
        cga_doDraw = 1;
    }
}

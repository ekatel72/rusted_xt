#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::cpu::types::CPU_t;
use crate::machine::{MACHINE_t, Machine};
use crate::modules::video::sdlconsole::{SdlConsole, WIN_HEIGHT, WIN_WIDTH};
use crate::timing::{TimerCallBack, TimerRequest};
use crate::types::{ReadB, WriteB};

use core::cmp::{max, min};
use core::mem::size_of;
use core::ptr::null_mut;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::rc::Rc;

#[derive(Copy, Clone, Debug, PartialEq)]
enum VgaMode {
    Text = 0,
    Graphics_8bpp = 1,
    Graphics_4bpp = 2,
    Graphics_2bpp = 3,
    Graphics_1bpp = 4,
}

const BUFFER_SIZE_X: usize = 640;
const BUFFER_SIZE_Y: usize = 400;
const VGA_DAC_MODE_READ: u32 = 0;
const VGA_DAC_MODE_WRITE: u32 = 3;
const VGA_REG_DATA_CURSOR_BEGIN: u32 = 10;
const VGA_REG_DATA_CURSOR_END: u32 = 11;
const NUM_PORTS: usize = 39;
const VGA_FONTBASES: [u32; 8] = [
    0x0000, 0x4000, 0x8000, 0xC000, 0x2000, 0x6000, 0xA000, 0xE000,
];

#[derive(Debug, Copy, Clone)]
struct VGADAC_t {
    state: u8,
    index: u8,
    step: u8,
    pal: [[u8; 3usize]; 256usize],
}

struct _Vga {
    lockFPS: f64,
    palette: [[u8; 3usize]; 256usize],
    VBIOS: Vec<u8>,
    DAC: VGADAC_t,
    framebuffer: Rc<RefCell<&'static mut [u32]>>,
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
    gfxi: u8,
    gfxd: [u8; 0x09],
    seqi: u8,
    seqd: [u8; 0x05],
    misc: u8,
    status1: u8,
    cursor_blink_state: u8,
    wmode: u8,
    rmode: u8,
    shiftmode: u8,
    rotate: u8,
    logicop: u8,
    enableplane: u8,
    readmap: u8,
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

#[derive(Clone)]
pub struct Vga(Rc<RefCell<_Vga>>);
impl Vga {
    pub fn new() -> Vga {
        let framebuffer = vec![0u32; BUFFER_SIZE_Y * BUFFER_SIZE_X];
        let framebuffer: &'static mut [u32] = Box::leak(framebuffer.into_boxed_slice());
        let RAM: &mut [[u8; 65536]; 4] = Box::leak(Box::new([[0; 65536]; 4])); //4 planes
        Vga(Rc::new(RefCell::new(_Vga {
            lockFPS: 0.0,
            palette: [[0; 3usize]; 256usize],
            VBIOS: Vec::new(),
            DAC: VGADAC_t {
                state: 0,
                index: 0,
                step: 0,
                pal: [[0; 3]; 256],
            },
            framebuffer: Rc::new(RefCell::new(framebuffer)),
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
            gfxi: 0,
            gfxd: [0; 0x09],
            seqi: 0,
            seqd: [0; 0x05],
            misc: 0,
            status1: 0,
            cursor_blink_state: 0,
            wmode: 0,
            rmode: 0,
            shiftmode: 0,
            rotate: 0,
            logicop: 0,
            enableplane: 0,
            readmap: 0,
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
        })))
    }

    pub fn init(&mut self, machine: &mut Machine, mut console: SdlConsole) {
        unsafe {
            let cpu: *mut CPU_t = machine.0.lock().unwrap().cpu_ptr();
            let mut timing = machine.timing_clone();
            {
                let ref_ = self.0.borrow();
                let color = ref_.color(0);
                for y in 0..WIN_HEIGHT as usize {
                    for x in 0..WIN_WIDTH as usize {
                        let idx = y * BUFFER_SIZE_X + x;
                        ref_.framebuffer.borrow_mut()[idx] = color;
                    }
                }
            }
            console.blit(
                self.0.borrow().framebuffer.clone(),
                WIN_WIDTH as usize * size_of::<u32>(),
            );

            let lockFPS = self.0.borrow().lockFPS;
            if lockFPS >= 1.0 {
                self.0.borrow_mut().targetFPS = lockFPS;
            }
            let targetFPS = self.0.borrow().targetFPS;
            timing.addTimer(self.blinkCallback(), 3.75, true);
            let drawTimer = timing.addTimer(self.drawCallback(), targetFPS, true);
            let hblankTimer = timing.addTimer(self.hblankCallback(), 10000.0, true); //nonsense frequency values to begin with is fine
            let hblankEndTimer = timing.addTimer(self.hblankEndCallback(), 100.0, true); //same here
            {
                let mut ref_mut = self.0.borrow_mut();
                ref_mut.drawTimer = drawTimer;
                ref_mut.hblankTimer = hblankTimer;
                ref_mut.hblankEndTimer = hblankEndTimer;
                ref_mut.curScanline = 0;
            }

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.readport()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.writeport()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x3B4, read_bs, read_ws, write_bs, write_ws);

            let rdmem_fn = self.readmemory();
            let wtmem_fn = self.writememory();
            (*cpu).memmap.register_callback(rdmem_fn, wtmem_fn);

            if let Ok(buf) = fs::read("roms/video/et4000.bin") {
                if buf.len() == 32768 {
                    let mut ref_mut = self.0.borrow_mut();
                    ref_mut.VBIOS = buf;
                    (*cpu).memmap.register_memories(
                        0xC0000,
                        32768,
                        ref_mut.VBIOS.as_mut_ptr(),
                        null_mut(),
                    );
                    return;
                }
                panic!("VBIOS size mismatched: {}", buf.len());
            }
            panic!("Reading VBIOS failed")
        }
    }

    pub fn set_lockFPS(&mut self, fps: f64) {
        self.0.borrow_mut().lockFPS = fps;
    }

    pub fn updateScanlineTiming(&mut self, machine: &mut MACHINE_t) {
        let pixelclock: f64;
        let (misc, crtcd00, crtcd02, crtcd03, crtcd06, crtcd07, crtcd10, dots) = {
            let ref_ = self.0.borrow();
            let misc = ref_.misc;
            let crtcd00 = ref_.crtcd[0x00] as u64;
            let crtcd02 = ref_.crtcd[0x02] as u64;
            let crtcd03 = ref_.crtcd[0x03] as u64;
            let crtcd06 = ref_.crtcd[0x06] as u64;
            let crtcd07 = ref_.crtcd[0x07] as u64;
            let crtcd10 = ref_.crtcd[0x10] as u64;
            let dots = ref_.dots as u64;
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
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.hblankstart = crtcd02 * dots;
            ref_mut.hblankend = (crtcd02 * dots) + (((crtcd03 & 0x1F) + 1) * dots);
            let hblankstart = ref_mut.hblankstart;
            let hblankend = ref_mut.hblankend;
            (hblankstart, hblankend)
        };
        let (vblankend, vblankstart) = {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.hblanklen = hblankend - hblankstart;
            ref_mut.vblankstart = crtcd10 | (crtcd07 & 0x04) << 6 | (crtcd07 & 0x80) << 2;
            ref_mut.vblankend = crtcd06 | (crtcd07 & 0x01) << 8 | (crtcd07 & 0x20) << 4;
            let vblankstart = ref_mut.vblankstart;
            let vblankend = ref_mut.vblankend;
            (vblankend, vblankstart)
        };
        let (vblanklen, hblanklen, htotal) = {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.vblanklen = vblankend - vblankstart;
            ref_mut.htotal = crtcd00;
            ref_mut.targetFPS =
                pixelclock / ((crtcd00 as f64 + 5.0) * dots as f64 * vblankend as f64);
            let hblanklen = ref_mut.hblanklen;
            (vblankend - vblankstart, hblanklen, crtcd00)
        };

        let timing = &mut machine.timing;
        let pixelclock_ratio = timing.freq() as f64 / pixelclock; //get ratio of pixel clock vs our timer frequency for interval calculations
        {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.dispinterval = ((htotal as f64 + 5.0) * dots as f64 * pixelclock_ratio) as u64;
            ref_mut.hblankinterval = (hblanklen as f64 * pixelclock_ratio) as u64;
            ref_mut.vblankinterval =
                (hblankend as f64 * vblanklen as f64 * pixelclock_ratio) as u64;
            ref_mut.frameinterval = (hblankend as f64 * vblankend as f64 * pixelclock_ratio) as u64;

            let lastw = ref_mut.lastw;
            let w = ref_mut.w;
            let lasth = ref_mut.lasth;
            let h = ref_mut.h;
            let lastFPS = ref_mut.lastFPS;
            let targetFPS = ref_mut.targetFPS;
            if (lastw != w) || (lasth != h) || (lastFPS != targetFPS) {
                ref_mut.lastw = w;
                ref_mut.lasth = h;
                ref_mut.lastFPS = targetFPS;
            }
        }
        let ref_ = self.0.borrow();
        timing.updateInterval(ref_.hblankTimer, ref_.dispinterval);
        timing.updateInterval(ref_.hblankEndTimer, ref_.hblankinterval);
        timing.timerEnable(ref_.hblankTimer);
        timing.timerDisable(ref_.hblankEndTimer);
        if ref_.lockFPS == 0.0 {
            timing.updateIntervalFreq(ref_.drawTimer, ref_.targetFPS);
        }
    }

    pub fn render(&mut self) {
        let mut ref_mut = self.0.borrow_mut();
        let doRender = ref_mut.doRender;
        let w = ref_mut.w;
        let h = ref_mut.h;
        if doRender {
            ref_mut.update(0, 0, w - 1, h - 1);
            ref_mut.doRender = false;
        }
    }

    pub fn texture_data(&mut self) -> Option<(Rc<RefCell<&'static mut [u32]>>, usize)> {
        let mut ref_mut = self.0.borrow_mut();
        let doBlit = ref_mut.doBlit;
        if doBlit {
            ref_mut.doBlit = false;
            let pixels = ref_mut.framebuffer.clone();
            return Some((pixels, (BUFFER_SIZE_X * size_of::<u32>()) as usize));
        }
        None
    }

    fn writecrtcd(&mut self, machine: &mut MACHINE_t, value: u8) {
        let crtci = self.0.borrow().crtci as usize;
        if crtci > 0x18 {
            return;
        }
        self.0.borrow_mut().crtcd[crtci] = value;

        match crtci {
            0x01 | 0x12 | 0x07 => {
                self.calcscreensize(machine);
            }
            //0x09 => {
            //    vga_scandbl = value & 0x1F; //(value & 0x80) ? 1 : 0;
            //    vga_calcscreensize();
            //},
            _ => {}
        }
    }

    fn calcscreensize(&mut self, machine: &mut MACHINE_t) {
        let (crtcd01, crtcd05, crtcd07, crtcd12, dots) = {
            let ref_ = self.0.borrow();
            let crtcd01 = ref_.crtcd[0x01] as u32;
            let crtcd05 = ref_.crtcd[0x05] as u32;
            let crtcd07 = ref_.crtcd[0x07] as u32;
            let crtcd12 = ref_.crtcd[0x12] as u32;
            let dots = ref_.dots;
            (crtcd01, crtcd05, crtcd07, crtcd12, dots)
        };
        {
            let mut ref_mut = self.0.borrow_mut();
            ref_mut.w = (1 + crtcd01 - ((crtcd05 & 0x60) >> 5)) * dots;
            ref_mut.h = (1 + crtcd12)
                | (if (crtcd07 & 2) != 0 { 0x100 } else { 0 })
                | (if (crtcd07 & 64) != 0 { 0x200 } else { 0 });
        }

        let (shiftmode, seqd01) = {
            let ref_ = self.0.borrow();
            let shiftmode = ref_.shiftmode;
            let seqd01 = ref_.seqd[0x01];
            (shiftmode, seqd01)
        };
        if ((shiftmode & 0x20) == 0) && (seqd01 & 0x08) != 0 {
            self.0.borrow_mut().w <<= 1;
        }
        self.updateScanlineTiming(machine);
    }

    fn writeport(&mut self) -> WriteB {
        let mut cloned = self.clone();
        Rc::new(RefCell::new(move |machine: &mut MACHINE_t, port, value| {
            let misc = cloned.0.borrow_mut().misc;
            match port {
                0x3B4 => {
                    if (misc & 1) == 0 {
                        cloned.0.borrow_mut().writecrtci(value);
                    }
                }
                0x3B5 => {
                    if (misc & 1) == 0 {
                        cloned.writecrtcd(machine, value);
                    }
                }
                0x3C0 | 0x3C1 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    if ref_mut.attrflipflop == 0 {
                        ref_mut.attri = value & 0x1F;
                        ref_mut.attrpal = value & 0x20;
                    } else if ref_mut.attri < 0x15 {
                        let attri = ref_mut.attri as usize;
                        ref_mut.attrd[attri] = value;
                    }
                    ref_mut.attrflipflop ^= 1;
                }
                0x3C7 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    ref_mut.DAC.state = VGA_DAC_MODE_READ as u8;
                    ref_mut.DAC.index = value;
                    ref_mut.DAC.step = 0;
                }
                0x3C8 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    ref_mut.DAC.state = VGA_DAC_MODE_WRITE as u8;
                    ref_mut.DAC.index = value;
                    ref_mut.DAC.step = 0;
                }
                0x3C9 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let a = ref_mut.DAC.index as usize;
                    let b = ref_mut.DAC.step as usize;
                    let p_len = ref_mut.DAC.pal.len();
                    let p0_len = ref_mut.DAC.pal[0].len();
                    if a < p_len && b < p0_len {
                        ref_mut.DAC.pal[a][b] = value & 0x3F;
                    }
                    ref_mut.DAC.step += 1;
                    let step = ref_mut.DAC.step;
                    if step == 3 {
                        let idx = ref_mut.DAC.index as usize;
                        let p0 = ref_mut.DAC.pal[idx][0] << 2;
                        let p1 = ref_mut.DAC.pal[idx][1] << 2;
                        let p2 = ref_mut.DAC.pal[idx][2] << 2;
                        ref_mut.palette[idx][0] = p0;
                        ref_mut.palette[idx][1] = p1;
                        ref_mut.palette[idx][2] = p2;
                        ref_mut.DAC.step = 0;
                        let idx1 = ref_mut.DAC.index.wrapping_add(1);
                        ref_mut.DAC.index = idx1;
                    }
                }
                0x3C2 => {
                    cloned.0.borrow_mut().misc = value;
                }
                0x3C4 => {
                    cloned.0.borrow_mut().seqi = value & 0x1F;
                }
                0x3C5 => {
                    let seqi = cloned.0.borrow().seqi as usize;
                    if seqi < 0x05 {
                        cloned.0.borrow_mut().seqd[seqi] = value;
                        match seqi {
                            0x01 => {
                                cloned.0.borrow_mut().dots =
                                    if (value & 0x01) != 0 { 8 } else { 9 };
                                cloned.0.borrow_mut().dbl = if (value & 0x08) != 0 { 1 } else { 0 };
                                cloned.calcscreensize(machine);
                            }
                            0x02 => {
                                cloned.0.borrow_mut().enableplane = value & 0x0F;
                            }
                            _ => {}
                        }
                    }
                }
                0x3CE => {
                    cloned.0.borrow_mut().gfxi = value & 0x1F;
                }
                0x3CF => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let gfxi = ref_mut.gfxi as usize;
                    if gfxi < 0x09 {
                        ref_mut.gfxd[gfxi] = value;
                        match gfxi {
                            0x03 => {
                                ref_mut.rotate = value & 7;
                                ref_mut.logicop = (value >> 3) & 3;
                            }
                            0x04 => {
                                ref_mut.readmap = value & 3;
                            }
                            0x05 => {
                                ref_mut.wmode = value & 3;
                                ref_mut.rmode = (value >> 3) & 1;
                                ref_mut.shiftmode = (value >> 5) & 3;
                            }
                            0x06 => {
                                ref_mut.calcmemorymap();
                            }
                            _ => {}
                        }
                    }
                }
                0x3D4 => {
                    if (misc & 1) == 1 {
                        cloned.0.borrow_mut().writecrtci(value);
                    }
                }
                0x3D5 => {
                    if (misc & 1) == 1 {
                        cloned.writecrtcd(machine, value);
                    }
                }
                _ => {}
            }
        }))
    }

    fn readport(&self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, port| {
            let misc = cloned.0.borrow().misc;
            let ret = match port {
                0x3B4 => {
                    if (misc & 1) == 0 {
                        return cloned.0.borrow().readcrtci();
                    }
                    0xFF
                }
                0x3B5 => {
                    if (misc & 1) == 0 {
                        return cloned.0.borrow().readcrtcd();
                    }
                    0xFF
                }
                0x3C0 => {
                    let ref_ = cloned.0.borrow();
                    let attrflipflop = ref_.attrflipflop;
                    let attri = ref_.attri;
                    let attrpal = ref_.attrpal;
                    if attrflipflop == 0 {
                        attri | attrpal
                    } else if attri < 0x15 {
                        ref_.attrd[attri as usize]
                    } else {
                        0xFF
                    }
                }
                0x3C1 => {
                    let ref_ = cloned.0.borrow();
                    let attri = ref_.attri;
                    if attri < 0x15 {
                        return ref_.attrd[attri as usize];
                    }
                    0xFF
                }
                0x3C4 => return cloned.0.borrow().seqi,
                0x3C5 => {
                    let ref_ = cloned.0.borrow();
                    let seqi = ref_.seqi as usize;
                    if seqi < 0x05 {
                        return ref_.seqd[seqi];
                    }
                    0xFF
                }
                0x3C7 => return cloned.0.borrow().DAC.state,
                0x3C8 => return cloned.0.borrow().DAC.index,
                0x3C9 => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    let idx = min(255, ref_mut.DAC.index as usize);
                    let stp = min(2, ref_mut.DAC.step as usize);

                    let value = ref_mut.DAC.pal[idx][stp];
                    ref_mut.DAC.step += 1;
                    let step = ref_mut.DAC.step;
                    if step >= 3 {
                        ref_mut.DAC.step = 0;
                        let index1 = ref_mut.DAC.index.wrapping_add(1);
                        ref_mut.DAC.index = index1;
                    }
                    value
                }
                0x3CC => return misc,
                0x3CE => return cloned.0.borrow().gfxi,
                0x3CF => {
                    let ref_ = cloned.0.borrow();
                    let gfxi = ref_.gfxi as usize;
                    if gfxi < 0x09 {
                        return ref_.gfxd[gfxi];
                    }
                    0xFF
                }
                0x3D4 => {
                    if (misc & 1) == 1 {
                        return cloned.0.borrow().readcrtci();
                    }
                    0xFF
                }
                0x3D5 => {
                    if (misc & 1) == 1 {
                        return cloned.0.borrow().readcrtcd();
                    }
                    0xFF
                }
                0x3DA => {
                    let mut ref_mut = cloned.0.borrow_mut();
                    ref_mut.attrflipflop = 0; //because VGA is weird
                    ref_mut.status1
                }
                _ => 0xFF,
            };
            ret
        }))
    }

    fn writememory(&mut self) -> WriteB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr, value| {
            let mut ref_mut = cloned.0.borrow_mut();
            if (ref_mut.misc & 0x02) == 0 {
                return; //RAM writes are disabled
            }

            let mut addr = addr as usize - 0xA0000;
            let membase = ref_mut.membase as usize;
            let memmask = ref_mut.memmask as usize;
            addr = (addr - membase) & memmask;
            let gfxd05 = ref_mut.gfxd[0x05];
            if (gfxd05 & 0x10) != 0 {
                //host odd/even mode (text)
                ref_mut.RAM[addr & 1][addr >> 1] = value;
                return;
            }
            let seqd04 = ref_mut.seqd[0x04];
            if (seqd04 & 0x08) != 0 {
                //chain-4
                ref_mut.RAM[addr & 3][addr >> 2] = value;
                return;
            }

            let wmode = ref_mut.wmode;
            let enableplane = ref_mut.enableplane;
            match wmode {
                0 => {
                    for plane in 0..4 {
                        if (enableplane & (1 << plane)) != 0 {
                            //are we allowed to write to this plane?
                            let gfxd00 = ref_mut.gfxd[0x00];
                            let gfxd01 = ref_mut.gfxd[0x01];
                            let gfxd08 = ref_mut.gfxd[0x08];
                            let temp = if (gfxd01 & (1 << plane)) != 0 {
                                //test enable set/reset bit for plane
                                if (gfxd00 & (1 << plane)) != 0 {
                                    0xFF
                                } else {
                                    0x00
                                } //set/reset expansion as source data
                            } else {
                                //host data as source
                                ref_mut.dorotate(value)
                            };

                            let latch = ref_mut.latch[plane as usize];
                            let temp = ref_mut.dologic(temp, latch);
                            let temp = (temp & gfxd08) | (latch & (!gfxd08));
                            ref_mut.RAM[plane as usize][addr] = temp;
                        }
                    }
                }
                1 => {
                    for plane in 0..4 {
                        if (enableplane & (1 << plane)) != 0 {
                            let latch = ref_mut.latch[plane as usize];
                            ref_mut.RAM[plane as usize][addr as usize] = latch;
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
                            let latch = ref_mut.latch[plane as usize];
                            let gfxd08 = ref_mut.gfxd[0x08];
                            let temp = ref_mut.dologic(temp, latch);
                            let temp = (temp & gfxd08) | (latch & (!gfxd08));
                            ref_mut.RAM[plane as usize][addr as usize] = temp;
                        }
                    }
                }
                3 => {
                    for plane in 0..4 {
                        if (enableplane & (1 << plane)) != 0 {
                            let gfxd00 = ref_mut.gfxd[0x00];
                            let gfxd08 = ref_mut.gfxd[0x08];
                            let temp = if (gfxd00 & (1 << plane)) != 0 {
                                0xFF
                            } else {
                                0x00
                            };
                            let temp = (ref_mut.dorotate(value) & gfxd08) | (temp & (!gfxd08)); //bit mask logic
                            ref_mut.RAM[plane as usize][addr as usize] = temp;
                        }
                    }
                }
                _ => {}
            }
        }))
    }

    pub fn readmemory(&mut self) -> ReadB {
        let cloned = self.clone();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, addr| {
            let mut addr = addr as usize - 0xA0000;
            let mut ref_mut = cloned.0.borrow_mut();
            let membase = ref_mut.membase as usize;
            let memmask = ref_mut.memmask as usize;
            addr = (addr - membase) & memmask;

            let gfxd05 = ref_mut.gfxd[0x05];
            if (gfxd05 & 0x10) != 0 {
                //host odd/even mode (text)
                return ref_mut.RAM[addr & 1][addr >> 1];
            }

            let seqd04 = ref_mut.seqd[0x04];
            if (seqd04 & 0x08) != 0 {
                //chain-4
                return ref_mut.RAM[addr & 3][addr >> 2];
            }

            let r0 = ref_mut.RAM[0][addr];
            let r1 = ref_mut.RAM[1][addr];
            let r2 = ref_mut.RAM[2][addr];
            let r3 = ref_mut.RAM[3][addr];
            ref_mut.latch[0] = r0;
            ref_mut.latch[1] = r1;
            ref_mut.latch[2] = r2;
            ref_mut.latch[3] = r3;

            let rmode = ref_mut.rmode;
            if rmode == 0 {
                let readmap = ref_mut.readmap as usize;
                let rlen = ref_mut.RAM.len();
                if readmap < rlen {
                    return ref_mut.RAM[readmap][addr];
                }
            }

            let gfxd02 = ref_mut.gfxd[0x02];
            let gfxd07 = ref_mut.gfxd[0x07];
            let mut ret: u8 = 0;
            for plane in 0..4 {
                if (gfxd07 & (1 << plane)) != 0 {
                    //color don't care bit check
                    if (ref_mut.RAM[plane as usize][addr] & 0x0F) == (gfxd02 & 0x0F) {
                        //compare RAM value with color compare register
                        ret |= 1 << plane; //set bit if true
                    }
                }
            }
            ret
        }))
    }

    fn blinkCallback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                cloned.0.borrow_mut().cursor_blink_state ^= 1;
                None
            },
        ))
    }

    fn hblankCallback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let mut ref_mut = cloned.0.borrow_mut();
                ref_mut.status1 |= 0x01;
                let curScanline1 = ref_mut.curScanline.wrapping_add(1);
                ref_mut.curScanline = curScanline1;
                let curScanline = ref_mut.curScanline as u64;
                let vblankstart = ref_mut.vblankstart;
                let vblankend = ref_mut.vblankend;
                if curScanline == vblankstart {
                    ref_mut.status1 |= 0x08;
                } else if curScanline == vblankend {
                    ref_mut.curScanline = 0;
                    ref_mut.status1 &= 0xF7;
                }
                let hblankEndTimer = ref_mut.hblankEndTimer;
                Some(TimerRequest {
                    enabled: true,
                    id: hblankEndTimer,
                })
            },
        ))
    }

    fn hblankEndCallback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let mut ref_mut = cloned.0.borrow_mut();
                ref_mut.status1 &= 0xFE;
                let hblankEndTimer = ref_mut.hblankEndTimer;
                Some(TimerRequest {
                    enabled: false,
                    id: hblankEndTimer,
                })
            },
        ))
    }

    fn drawCallback(&mut self) -> TimerCallBack {
        let cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t| -> Option<TimerRequest> {
                let mut ref_mut = cloned.0.borrow_mut();
                ref_mut.doRender = true;
                ref_mut.doBlit = true;
                None
            },
        ))
    }
}

impl _Vga {
    fn color(&self, c: u32) -> u32 {
        if c >= 256 {
            return 0;
        }
        let v1 = self.palette[c as usize][2] as u32;
        let v2 = (self.palette[c as usize][1] as u32) << 8;
        let v3 = (self.palette[c as usize][0] as u32) << 16;
        v1 | v2 | v3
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
                self.memmask = 0xFFFF;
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
        let seqd03 = self.seqd[0x03];
        let hchars = if dbl != 0 { 40 } else { 80 };
        let divx = max(1, if dbl != 0 { dots * 2 } else { dots });
        let cursorenable = if (crtcd0A & 0x20) != 0 { 0 } else { 1 };
        let idx = min(7, seqd03 as usize);
        let fontbase = VGA_FONTBASES[idx];
        // let dup9 = if (vga_attrd[0x10] & 0x04) != 0 {0} else {1};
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
        let mut buf_mut = self.framebuffer.borrow_mut();
        for scy in start_y..=end_y {
            let maxscan: u32 = (crtcd09 & 0x1F) + 1;
            let y = scy / maxscan;
            for scx in start_x..=end_x {
                let x = scx / divx;
                let addr = startaddr + (y * hchars) + x;
                let cc = self.RAM[0][addr as usize];
                let attr = self.RAM[1][addr as usize];
                let blink = (attr & 0x80) != 0;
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
                    //cursor should be displayed
                    let attrd0F = self.attrd[attr as usize & 0x0F] as u32;
                    let attrd14 = self.attrd[0x14] as u32;
                    let mut color32: u32 = attrd0F | attrd14 << 4;
                    if (self.attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((attrd14 & 3) << 4) as u32;
                    }
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        buf_mut[idx] = color32;
                    }
                } else {
                    if blink && self.cursor_blink_state == 0 {
                        fontdata = 0; //all pixels in character get background color if blink attribute set and blink visible state is false
                    }
                    //determine index into actual DAC palette
                    let idx = min(
                        if fontdata != 0 {
                            attr as usize & 0x0F
                        } else {
                            attr as usize >> 4
                        },
                        self.attrd.len() - 1,
                    );
                    let attrd_i = self.attrd[idx] as u32;
                    let attrd14 = self.attrd[0x14] as u32;
                    let mut color32: u32 = attrd_i | (attrd14 << 4) as u32;
                    if (self.attrd[0x10] & 0x80) != 0 {
                        //P5, P4 replace
                        color32 = (color32 & 0xCF) | ((attrd14 & 3) << 4) as u32;
                    }
                    color32 = self.color(color32);
                    let a = scy as usize;
                    let b = scx as usize;
                    if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                        let idx = a * BUFFER_SIZE_X + b;
                        buf_mut[idx] = color32;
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
                let mut buf_mut = self.framebuffer.borrow_mut();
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
                                    buf_mut[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_4bpp => {
                let mut buf_mut = self.framebuffer.borrow_mut();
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
                        //determine index into actual DAC palette
                        let attrd_cc = self.attrd[cc as usize] as u32;
                        let attrd14 = self.attrd[0x14] as u32;
                        let attrd10 = self.attrd[0x10] as u32;
                        let mut color32: u32 = attrd_cc | attrd14 << 4;
                        if (attrd10 & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((attrd14 & 3) << 4);
                        }
                        color32 = self.color(color32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    buf_mut[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_2bpp => {
                let mut buf_mut = self.framebuffer.borrow_mut();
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
                        //determine index into actual DAC palette
                        let attrd_cc = self.attrd[cc as usize] as u32;
                        let attrd14 = self.attrd[0x14] as u32;
                        let attrd10 = self.attrd[0x10] as u32;
                        let mut color32 = attrd_cc | attrd14 << 4;
                        if (attrd10 & 0x80) != 0 {
                            //P5, P4 replace
                            color32 = (color32 & 0xCF) | ((attrd14 & 3) << 4) as u32;
                        }
                        color32 = self.color(color32);
                        for yadd in 0..yscanpixels {
                            for xadd in 0..xscanpixels {
                                let a = (scy + yadd) as usize;
                                let b = (scx + xadd) as usize;
                                if a < BUFFER_SIZE_Y && b < BUFFER_SIZE_X {
                                    let idx = a * BUFFER_SIZE_X + b;
                                    buf_mut[idx] = color32;
                                }
                            }
                        }
                    }
                }
            }
            VgaMode::Graphics_1bpp => {
                let mut buf_mut = self.framebuffer.borrow_mut();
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
                                    buf_mut[idx] = color32;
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

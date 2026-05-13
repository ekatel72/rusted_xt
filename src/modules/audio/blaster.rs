#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237::I8237, i8259::I8259};
use crate::cpu::types::CPU_t;
use crate::machine::Machine;
use crate::timing::{TimerCallBack, TimerRequest, Timing};
use crate::types::{ReadB, WriteB};

use core::ffi::c_void;
use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::{ptr, ptr::write_bytes};

const cmd_E2_table: [i16; 9] = [0x01, -0x02, -0x04, 0x08, -0x10, 0x20, 0x40, -0x80, -106];
const NUM_PORTS: usize = 16;

#[derive(Clone)]
pub struct BLASTER_t {
    pub i8237: OnceCell<I8237>,
    pub i8259: OnceCell<I8259>,
    pub timing: OnceCell<Timing>,
    pub dspenable: u8,
    pub sample: i16,
    pub readbuf: [u8; 16usize],
    pub readlen: u8,
    pub timeconst: u8,
    pub samplerate: f64,
    pub timer: u32,
    pub dmalen: u32,
    pub dmachan: u8,
    pub irq: u8,
    pub lastcmd: u8,
    pub writehilo: u8,
    pub dmacount: u32,
    pub autoinit: u8,
    pub testreg: u8,
    pub silencedsp: u8,
    pub dorecord: u8,
    pub activedma: u8,
}

impl BLASTER_t {
    pub fn new() -> BLASTER_t {
        BLASTER_t {
            i8237: OnceCell::new(),
            i8259: OnceCell::new(),
            timing: OnceCell::new(),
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
            dorecord: 0,
            activedma: 0,
        }
    }

    pub fn init(
        cpu: *mut CPU_t,
        blaster: *mut BLASTER_t,
        i8237: I8237,
        i8259: I8259,
        timing: Timing,
        base: u16,
        dma: u8,
        irq: u8,
    ) {
        unsafe {
            write_bytes(blaster, 0, 1);
            let _ = (*blaster).i8237.set(i8237);
            let _ = (*blaster).i8259.set(i8259);
            let mut timing_mut = timing.clone();
            let _ = (*blaster).timing.set(timing);
            (*blaster).dmachan = dma;
            (*blaster).irq = irq;

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(Self::read(blaster)));
                read_ws.push_back(None);
                write_bs.push_back(Some(Self::write(blaster)));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(base as u32, read_bs, read_ws, write_bs, write_ws);
            (*blaster).timer = timing_mut.addTimer(Self::generateSample(blaster), 22050.0, false);
        }
    }

    fn putreadbuf(blaster: *mut BLASTER_t, value: u8) {
        unsafe {
            if (*blaster).readlen >= 16 {
                return;
            }

            let idx = (*blaster).readlen as usize;
            (*blaster).readlen += 1;
            (*blaster).readbuf[idx] = value;
        }
    }

    fn reset(blaster: *mut BLASTER_t) {
        unsafe {
            (*blaster).dspenable = 0;
            (*blaster).sample = 0;
            (*blaster).readlen = 0;
            Self::putreadbuf(blaster, 0xAA);
        }
    }

    fn writecmd(blaster: *mut BLASTER_t, value: u8) {
        unsafe {
            match (*blaster).lastcmd {
                0x10 => {
                    //direct DAC, 8-bit
                    (*blaster).sample = value as i16;
                    (*blaster).sample -= 128;
                    (*blaster).sample *= 256;
                    (*blaster).lastcmd = 0;
                    return;
                }
                0x14 | 0x24 => {
                    //DMA DAC, 8-bit
                    if (*blaster).writehilo == 0 {
                        (*blaster).dmalen = value as u32;
                        (*blaster).writehilo = 1;
                    } else {
                        (*blaster).dmalen |= (value as u32) << 8;
                        (*blaster).dmalen += 1;
                        (*blaster).lastcmd = 0;
                        (*blaster).dmacount = 0;
                        (*blaster).silencedsp = 0;
                        (*blaster).autoinit = 0;
                        (*blaster).dorecord = if (*blaster).lastcmd == 0x24 { 1 } else { 0 };
                        (*blaster).activedma = 1;
                        (*blaster)
                            .timing
                            .get_mut()
                            .unwrap()
                            .timerEnable((*blaster).timer);
                    }
                    return;
                }
                0x40 => {
                    //set time constant
                    (*blaster).timeconst = value;
                    (*blaster).samplerate = 1000000.0 / (256.0 - value as f64);
                    (*blaster)
                        .timing
                        .get_mut()
                        .unwrap()
                        .updateIntervalFreq((*blaster).timer, (*blaster).samplerate);
                    (*blaster).lastcmd = 0;
                    return;
                }
                0x48 => {
                    //set DMA block size
                    if (*blaster).writehilo == 0 {
                        (*blaster).dmalen = value as u32;
                        (*blaster).writehilo = 1;
                    } else {
                        (*blaster).dmalen |= (value as u32) << 8;
                        (*blaster).dmalen += 1;
                        (*blaster).lastcmd = 0;
                    }
                    return;
                }
                0x80 => {
                    //silence DAC
                    if (*blaster).writehilo == 0 {
                        (*blaster).dmalen = value as u32;
                        (*blaster).writehilo = 1;
                    } else {
                        (*blaster).dmalen |= (value as u32) << 8;
                        (*blaster).dmalen += 1;
                        (*blaster).lastcmd = 0;
                        (*blaster).dmacount = 0;
                        (*blaster).silencedsp = 1;
                        (*blaster).autoinit = 0;
                        (*blaster)
                            .timing
                            .get_mut()
                            .unwrap()
                            .timerEnable((*blaster).timer);
                    }
                    return;
                }
                0xE0 => {
                    //DSP identification (returns bitwise NOT of data byte)
                    Self::putreadbuf(blaster, !value);
                    (*blaster).lastcmd = 0;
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
                    (*blaster)
                        .i8237
                        .get_mut()
                        .unwrap()
                        .write((*blaster).dmachan, val as u8);
                    (*blaster).lastcmd = 0;
                    return;
                }
                0xE4 => {
                    //write test register
                    (*blaster).testreg = value;
                    (*blaster).lastcmd = 0;
                    return;
                }
                _ => {}
            }

            match value {
                0x10 => {}                               //direct DAC, 8-bit
                0x14 | 0x24 => (*blaster).writehilo = 0, //DMA DAC, 8-bit
                0x1C | 0x2C => {
                    //auto-initialize DMA DAC, 8-bit
                    (*blaster).dmacount = 0;
                    (*blaster).silencedsp = 0;
                    (*blaster).autoinit = 1;
                    (*blaster).dorecord = if value == 0x2C { 1 } else { 0 };
                    (*blaster).activedma = 1;
                    (*blaster)
                        .timing
                        .get_mut()
                        .unwrap()
                        .timerEnable((*blaster).timer);
                }
                0x20 => Self::putreadbuf(blaster, 128), //direct DAC, 8-bit record
                0x40 => {}                              //set time constant
                0x48 => {
                    //set DMA block size
                    (*blaster).writehilo = 0;
                }
                0x80 => (*blaster).writehilo = 0, //silence DAC
                0xD0 => {
                    //halt DMA operation, 8-bit
                    (*blaster).activedma = 0;
                    (*blaster)
                        .timing
                        .get_mut()
                        .unwrap()
                        .timerDisable((*blaster).timer);
                }
                0xD1 => {
                    //speaker on
                    (*blaster).dspenable = 1;
                }
                0xD3 => (*blaster).dspenable = 0, //speaker off
                0xD4 => {
                    //continue DMA operation, 8-bit
                    (*blaster).activedma = 1;
                    (*blaster)
                        .timing
                        .get_mut()
                        .unwrap()
                        .timerEnable((*blaster).timer);
                }
                0xDA => {
                    //exit auto-initialize DMA operation, 8-bit
                    (*blaster).activedma = 0;
                    (*blaster).autoinit = 0;
                }
                0xE0 => {} //DSP identification (returns bitwise NOT of data byte)
                0xE1 => {
                    //DSP version (SB 2.0 is DSP 2.01)
                    Self::putreadbuf(blaster, 2);
                    Self::putreadbuf(blaster, 1);
                }
                0xE2 => {} //DMA identification write
                0xE4 => {} //write test register
                0xE8 => Self::putreadbuf(blaster, (*blaster).testreg), //read test register
                0xF2 => (*blaster).i8259.get_mut().unwrap().doirq((*blaster).irq), //trigger 8-bit IRQ
                0xF8 => Self::putreadbuf(blaster, 0),                              //Undocumented
                _ => {}
            }
            (*blaster).lastcmd = value;
        }
    }

    fn getreadbuf(blaster: *mut BLASTER_t) -> u8 {
        unsafe {
            let ret = (*blaster).readbuf[0];
            if (*blaster).readlen > 0 {
                (*blaster).readlen -= 1;
            }
            let dst = (*blaster).readbuf.as_mut_ptr() as *mut c_void;
            let src = ((*blaster).readbuf.as_ptr() as *const c_void).add(1);
            ptr::copy(src, dst, 15);

            return ret;
        }
    }

    fn generateSample(blaster: *mut BLASTER_t) -> TimerCallBack {
        //for DMA mode
        Box::new(move |_: &mut Machine| -> Option<TimerRequest> {
            unsafe {
                if (*blaster).silencedsp == 0 {
                    if (*blaster).dorecord == 0 {
                        (*blaster).sample =
                            (*blaster).i8237.get_mut().unwrap().read((*blaster).dmachan) as i16;
                        (*blaster).sample -= 128;
                        (*blaster).sample *= 256;
                    } else {
                        (*blaster)
                            .i8237
                            .get_mut()
                            .unwrap()
                            .write((*blaster).dmachan, 128); //silence
                    }
                } else {
                    (*blaster).sample = 0;
                }

                (*blaster).dmacount += 1;
                if (*blaster).dmacount == (*blaster).dmalen {
                    (*blaster).dmacount = 0;
                    (*blaster).i8259.get_mut().unwrap().doirq((*blaster).irq);
                    if (*blaster).autoinit == 0 {
                        (*blaster).activedma = 0;
                        (*blaster)
                            .timing
                            .get_mut()
                            .unwrap()
                            .timerDisable((*blaster).timer);
                    }
                }

                if (*blaster).dspenable == 0 {
                    (*blaster).sample = 0;
                }
                None
            }
        })
    }

    fn write(blaster: *mut BLASTER_t) -> WriteB {
        Rc::new(RefCell::new(move |addr, value| match addr & 0x0F {
            0x06 => {
                if value == 0 {
                    Self::reset(blaster);
                }
            }
            0x0C => Self::writecmd(blaster, value), //DSP write (command/data)
            _ => {}
        }))
    }

    fn read(blaster: *mut BLASTER_t) -> ReadB {
        Rc::new(RefCell::new(move |addr| unsafe {
            match addr & 0x0F {
                0x0A => Self::getreadbuf(blaster),
                0x0C => 0x00,
                0x0E => {
                    if (*blaster).readlen > 0 {
                        0x80
                    } else {
                        0x00
                    }
                }
                _ => 0xFF,
            }
        }))
    }

    pub fn getSample(blaster: *mut BLASTER_t) -> i16 {
        unsafe { (*blaster).sample }
    }
}

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237, i8259};
use crate::ports::ports_cbRegister;
use crate::timing::{
    TIMING_DISABLED, timing_addTimer, timing_timerDisable, timing_timerEnable,
    timing_updateIntervalFreq,
};
use crate::types::{ReadB, WriteB, memmove, memset};

use core::ffi::{c_double, c_short, c_uchar, c_uint, c_ushort, c_void};
use core::mem::size_of;
use core::ptr::null_mut;

const cmd_E2_table: [c_short; 9] = [0x01, -0x02, -0x04, 0x08, -0x10, 0x20, 0x40, -0x80, -106];

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct BLASTER_t {
    pub i8237: *mut i8237::I8237_t,
    pub i8259: *mut i8259::I8259_t,
    pub dspenable: c_uchar,
    pub sample: c_short,
    pub readbuf: [c_uchar; 16usize],
    pub readlen: c_uchar,
    pub readready: c_uchar,
    pub writebuf: c_uchar,
    pub timeconst: c_uchar,
    pub samplerate: c_double,
    pub timer: c_uint,
    pub dmalen: c_uint,
    pub dmachan: c_uchar,
    pub irq: c_uchar,
    pub lastcmd: c_uchar,
    pub writehilo: c_uchar,
    pub dmacount: c_uint,
    pub autoinit: c_uchar,
    pub testreg: c_uchar,
    pub silencedsp: c_uchar,
    pub dorecord: c_uchar,
    pub activedma: c_uchar,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn blaster_putreadbuf(blaster: *mut BLASTER_t, value: c_uchar) {
    unsafe {
        if (*blaster).readlen >= 16 {
            return;
        }

        let idx = (*blaster).readlen as usize;
        (*blaster).readlen += 1;
        (*blaster).readbuf[idx] = value;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn blaster_reset(blaster: *mut BLASTER_t) {
    unsafe {
        (*blaster).dspenable = 0;
        (*blaster).sample = 0;
        (*blaster).readlen = 0;
        blaster_putreadbuf(blaster, 0xAA);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn blaster_writecmd(blaster: *mut BLASTER_t, value: c_uchar) {
    unsafe {
        match (*blaster).lastcmd {
            0x10 => {
                //direct DAC, 8-bit
                (*blaster).sample = value as c_short;
                (*blaster).sample -= 128;
                (*blaster).sample *= 256;
                (*blaster).lastcmd = 0;
                return;
            }
            0x14 | 0x24 => {
                //DMA DAC, 8-bit
                if (*blaster).writehilo == 0 {
                    (*blaster).dmalen = value as c_uint;
                    (*blaster).writehilo = 1;
                } else {
                    (*blaster).dmalen |= (value as c_uint) << 8;
                    (*blaster).dmalen += 1;
                    (*blaster).lastcmd = 0;
                    (*blaster).dmacount = 0;
                    (*blaster).silencedsp = 0;
                    (*blaster).autoinit = 0;
                    (*blaster).dorecord = if (*blaster).lastcmd == 0x24 { 1 } else { 0 };
                    (*blaster).activedma = 1;
                    timing_timerEnable((*blaster).timer);
                }
                return;
            }
            0x40 => {
                //set time constant
                (*blaster).timeconst = value;
                (*blaster).samplerate = 1000000.0 / (256.0 - value as c_double);
                timing_updateIntervalFreq((*blaster).timer, (*blaster).samplerate);
                (*blaster).lastcmd = 0;
                return;
            }
            0x48 => {
                //set DMA block size
                if (*blaster).writehilo == 0 {
                    (*blaster).dmalen = value as c_uint;
                    (*blaster).writehilo = 1;
                } else {
                    (*blaster).dmalen |= (value as c_uint) << 8;
                    (*blaster).dmalen += 1;
                    (*blaster).lastcmd = 0;
                }
                return;
            }
            0x80 => {
                //silence DAC
                if (*blaster).writehilo == 0 {
                    (*blaster).dmalen = value as c_uint;
                    (*blaster).writehilo = 1;
                } else {
                    (*blaster).dmalen |= (value as c_uint) << 8;
                    (*blaster).dmalen += 1;
                    (*blaster).lastcmd = 0;
                    (*blaster).dmacount = 0;
                    (*blaster).silencedsp = 1;
                    (*blaster).autoinit = 0;
                    timing_timerEnable((*blaster).timer);
                }
                return;
            }
            0xE0 => {
                //DSP identification (returns bitwise NOT of data byte)
                blaster_putreadbuf(blaster, !value);
                (*blaster).lastcmd = 0;
                return;
            }
            0xE2 => {
                //DMA identification write
                let mut val: c_short = 0xAA;
                for i in 0..8 {
                    if (value >> i) & 0x01 != 0 {
                        val += cmd_E2_table[i];
                    }
                }
                val += cmd_E2_table[8];
                i8237::i8237_write((*blaster).i8237, (*blaster).dmachan, val as c_uchar);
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
                timing_timerEnable((*blaster).timer);
            }
            0x20 => blaster_putreadbuf(blaster, 128), //direct DAC, 8-bit record
            0x40 => {}                                //set time constant
            0x48 => {
                //set DMA block size
                (*blaster).writehilo = 0;
            }
            0x80 => (*blaster).writehilo = 0, //silence DAC
            0xD0 => {
                //halt DMA operation, 8-bit
                (*blaster).activedma = 0;
                timing_timerDisable((*blaster).timer);
            }
            0xD1 => {
                //speaker on
                (*blaster).dspenable = 1;
            }
            0xD3 => (*blaster).dspenable = 0, //speaker off
            0xD4 => {
                //continue DMA operation, 8-bit
                (*blaster).activedma = 1;
                timing_timerEnable((*blaster).timer);
            }
            0xDA => {
                //exit auto-initialize DMA operation, 8-bit
                (*blaster).activedma = 0;
                (*blaster).autoinit = 0;
            }
            0xE0 => {} //DSP identification (returns bitwise NOT of data byte)
            0xE1 => {
                //DSP version (SB 2.0 is DSP 2.01)
                blaster_putreadbuf(blaster, 2);
                blaster_putreadbuf(blaster, 1);
            }
            0xE2 => {} //DMA identification write
            0xE4 => {} //write test register
            0xE8 => blaster_putreadbuf(blaster, (*blaster).testreg), //read test register
            0xF2 => i8259::i8259_doirq((*blaster).i8259, (*blaster).irq), //trigger 8-bit IRQ
            0xF8 => blaster_putreadbuf(blaster, 0), //Undocumented
            _ => {}
        }
        (*blaster).lastcmd = value;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn blaster_getreadbuf(blaster: *mut BLASTER_t) -> c_uchar {
    unsafe {
        let ret = (*blaster).readbuf[0];
        if (*blaster).readlen > 0 {
            (*blaster).readlen -= 1;
        }
        let dst = (*blaster).readbuf.as_mut_ptr() as *mut c_void;
        let src = ((*blaster).readbuf.as_ptr() as *const c_void).add(1);
        memmove(dst, src, 15);

        return ret;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn blaster_generateSample(blaster: *mut BLASTER_t) {
    //for DMA mode
    unsafe {
        if (*blaster).silencedsp == 0 {
            if (*blaster).dorecord == 0 {
                (*blaster).sample =
                    i8237::i8237_read((*blaster).i8237, (*blaster).dmachan) as c_short;
                (*blaster).sample -= 128;
                (*blaster).sample *= 256;
            } else {
                i8237::i8237_write((*blaster).i8237, (*blaster).dmachan, 128); //silence
            }
        } else {
            (*blaster).sample = 0;
        }

        (*blaster).dmacount += 1;
        if (*blaster).dmacount == (*blaster).dmalen {
            (*blaster).dmacount = 0;
            i8259::i8259_doirq((*blaster).i8259, (*blaster).irq);
            if (*blaster).autoinit == 0 {
                (*blaster).activedma = 0;
                timing_timerDisable((*blaster).timer);
            }
        }

        if (*blaster).dspenable == 0 {
            (*blaster).sample = 0;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn blaster_write(blaster: *mut BLASTER_t, addr: c_ushort, value: c_uchar) {
    unsafe {
        let addr = addr & 0x0F;

        match addr {
            0x06 => {
                if value == 0 {
                    blaster_reset(blaster);
                }
            }
            0x0C => blaster_writecmd(blaster, value), //DSP write (command/data)
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn blaster_read(blaster: *mut BLASTER_t, addr: c_ushort) -> c_uchar {
    unsafe {
        match addr & 0x0F {
            0x0A => blaster_getreadbuf(blaster),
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
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn blaster_getSample(blaster: *mut BLASTER_t) -> c_short {
    unsafe { (*blaster).sample }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn blaster_init(
    blaster: *mut BLASTER_t,
    i8237: *mut i8237::I8237_t,
    i8259: *mut i8259::I8259_t,
    base: c_ushort,
    dma: c_uchar,
    irq: c_uchar,
) {
    unsafe {
        memset(blaster as *mut c_void, 0, size_of::<BLASTER_t>());
        (*blaster).i8237 = i8237;
        (*blaster).i8259 = i8259;
        (*blaster).dmachan = dma;
        (*blaster).irq = irq;
        ports_cbRegister(
            base as c_uint,
            16,
            blaster_read as *mut ReadB,
            null_mut(),
            blaster_write as *mut WriteB,
            null_mut(),
            blaster as *mut c_void,
        );

        (*blaster).timer = timing_addTimer(
            blaster_generateSample as *mut c_void,
            blaster as *mut c_void,
            22050.0,
            TIMING_DISABLED,
        );
    }
}

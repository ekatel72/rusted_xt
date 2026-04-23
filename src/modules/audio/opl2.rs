#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::mem::size_of;
use core::{
    ffi::{c_double, c_short, c_uchar, c_uint, c_ushort, c_void},
    ptr::null_mut,
};
use mish::{powf, sin};

use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_DISABLED, timing_addTimer, timing_timerDisable, timing_timerEnable};
use crate::types::{ReadB, SAMPLE_RATE, WriteB, memset};

const chanopnum: [[c_uchar; 2]; 9] = [
    [0x00, 0x03],
    [0x01, 0x04],
    [0x02, 0x05],
    [0x08, 0x0B],
    [0x09, 0x0C],
    [0x0A, 0x0D],
    [0x10, 0x13],
    [0x11, 0x14],
    [0x12, 0x15],
];

const optochan: [c_uchar; 0x16] = [
    1, 2, 3, 1, 2, 3, 255, 255, 4, 5, 6, 4, 5, 6, 255, 255, 7, 8, 9, 7, 8, 9,
];

const opl2_attack: [c_double; 16] = [
    1.004, 1.005, 1.006, 1.007, 1.008, 1.009, 1.01, 1.02, 1.03, 1.04, 1.05, 1.06, 1.07, 1.08, 1.09,
    1.1,
];

const opl2_decay: [c_double; 16] = [
    0.99995, 0.9998, 0.9997, 0.9996, 0.9995, 0.9994, 0.9993, 0.9992, 0.9990, 0.9989, 0.9988,
    0.9987, 0.9986, 0.9985, 0.9984, 0.9983,
];

const opl2_suslevel: [c_double; 16] = [
    0.75, 0.70, 0.65, 0.60, 0.55, 0.45, 0.40, 0.35, 0.30, 0.25, 0.20, 0.15, 0.10, 0.05, 0.0025,
    0.00125,
];

pub const VOLUME_CONST: c_double = 1.2;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2CB_t {
    pub chan: c_uchar,
    pub op: c_uchar,
    pub opl2: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t__bindgen_ty_2 {
    pub timer: c_uint,
    pub amplitude: c_double,
    pub envelope: c_double,
    pub sample: c_double,
    pub lastsine: c_double,
    pub volume: c_uchar,
    pub inattack: c_uchar,
    pub attackval: c_uchar,
    pub decayval: c_uchar,
    pub waveform: c_uchar,
    pub sustain: c_uchar,
    pub sustainlevel: c_uchar,
    pub usevibrato: c_uchar,
    pub usetremolo: c_uchar,
    pub tick: c_uint,
    pub opdata: OPL2CB_t,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t__bindgen_ty_1 {
    pub fnum: c_ushort,
    pub octave: c_uchar,
    pub frequency: c_double,
    pub on: c_uchar,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t {
    pub addr: c_uchar,
    pub data: [c_uchar; 256usize],
    pub chan: [OPL2_t__bindgen_ty_1; 9usize],
    pub oper: [OPL2_t__bindgen_ty_2; 22usize],
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_writeData(opl2: *mut OPL2_t, value: c_uchar) {
    unsafe {
        if (*opl2).addr >= 0x20 && (*opl2).addr <= 0x35 {
            let op = ((*opl2).addr - 0x20) as usize;
            (*opl2).oper[op].sustain = if value & 0x20 != 0 { 1 } else { 0 };
            (*opl2).oper[op].usevibrato = if value & 0x40 != 0 { 1 } else { 0 };
            (*opl2).oper[op].usetremolo = if value & 0x80 != 0 { 1 } else { 0 };
        } else if (*opl2).addr >= 0x40 && (*opl2).addr <= 0x55 {
            let op = ((*opl2).addr - 0x40) as usize;
            (*opl2).oper[op].volume = 18; // value & 0x3F;
        } else if (*opl2).addr >= 0x80 && (*opl2).addr <= 0x95 {
            let op = ((*opl2).addr - 0x80) as usize;
            (*opl2).oper[op].sustainlevel = value >> 4;
        } else if (*opl2).addr >= 0xA0 && (*opl2).addr <= 0xA8 {
            let ch = ((*opl2).addr - 0xA0) as usize;
            (*opl2).chan[ch].fnum = ((*opl2).chan[ch].fnum & 0xFF00) | value as c_ushort;
        } else if (*opl2).addr >= 0xB0 && (*opl2).addr <= 0xB8 {
            let ch = ((*opl2).addr - 0xB0) as usize;
            let op1 = chanopnum[ch][0] as usize;
            let op2 = chanopnum[ch][1] as usize;
            (*opl2).chan[ch].fnum =
                ((*opl2).chan[ch].fnum & 0x00FF) | ((value as c_ushort & 3) << 8);
            (*opl2).chan[ch].octave = (value >> 2) & 7;
            (*opl2).chan[ch].frequency = 2.0
                * powf(2.0, (*opl2).chan[ch].octave as f64)
                * (49716.0 / 1048576.0)
                * (*opl2).chan[ch].fnum as c_double;
            if (*opl2).chan[ch].on == 0 && value & 0x20 != 0 {
                (*opl2).chan[ch].on = 1;
                (*opl2).oper[op1].inattack = 1;
                (*opl2).oper[op1].attackval = 0;
                (*opl2).oper[op1].decayval = 0;
                (*opl2).oper[op1].envelope = 0.01;
                timing_timerEnable((*opl2).oper[op1].timer);
            } else {
                (*opl2).chan[ch].on = if value & 0x20 != 0 { 1 } else { 0 };
                (*opl2).oper[op1].amplitude = 0.0;
                (*opl2).oper[op2].amplitude = 0.0;
                timing_timerDisable((*opl2).oper[op1].timer);
                timing_timerDisable((*opl2).oper[op2].timer);
            }
        } else if (*opl2).addr >= 0xE0 && (*opl2).addr <= 0xF5 {
            let op = ((*opl2).addr - 0xE0) as usize;
            (*opl2).oper[op].waveform = value & 3;
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_write(opl2: *mut OPL2_t, portnum: c_ushort, value: c_uchar) {
    unsafe {
        match portnum & 1 {
            0 => {
                //address
                (*opl2).addr = value;
            }
            1 => {
                //data
                (*opl2).data[(*opl2).addr as usize] = value;
                opl2_writeData(opl2, value);
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_read(opl2: *mut c_void, portnum: c_uint) -> c_uchar {
    unsafe {
        if (portnum & 1) == 0 {
            //status port
            let opl2 = opl2 as *mut OPL2_t;
            let mut ret: c_uchar = if (*opl2).data[0x04] & 0x01 != 0 {
                0x40
            } else {
                0x00
            };
            ret |= if (*opl2).data[0x04] & 0x02 != 0 {
                0x20
            } else {
                0x00
            };
            ret |= if ret != 0 { 0x80 } else { 0x00 };
            return ret;
        }
        return 0xFF;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_generateSample(opl2: *mut OPL2_t) -> c_short {
    unsafe {
        let mut val = 0.0;

        for op in 0..0x16 {
            if optochan[op] != 255 {
                val += (*opl2).oper[op].sample;
            }
        }
        return val as c_short;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_tickOperator(opl2cb: *mut OPL2CB_t) {
    unsafe {
        let mut chan: usize;
        let op = (*opl2cb).op as usize;
        if let Some(v) = optochan.get(op) {
            chan = *v as usize;
        } else {
            return;
        }

        chan -= 1;
        let opl2 = (*opl2cb).opl2 as *mut OPL2_t;
        if chan >= (*opl2).chan.len() {
            return;
        }
        if op >= (*opl2).oper.len() {
            return;
        }

        let mut mult = 1.0;
        let v =
            (*opl2).chan[chan].frequency * 6.283185307179586 * (*opl2).oper[op].tick as c_double
                / SAMPLE_RATE as c_double;
        let sine = sin(v);
        match (*opl2).oper[op].waveform {
            1 => {
                if sine < 0.0 {
                    mult = 0.0
                };
            }
            2 => {
                if sine < 0.0 {
                    mult = -1.0
                };
            }
            3 => {
                if sine < (*opl2).oper[op].lastsine || sine < 0.0 {
                    mult = 0.0
                };
            }
            _ => {}
        }
        (*opl2).oper[op].amplitude = (*opl2).oper[op].envelope
            * powf(VOLUME_CONST, (63 - (*opl2).oper[op].volume) as c_double);
        (*opl2).oper[op].sample = mult * (*opl2).oper[op].amplitude * sine;
        (*opl2).oper[op].tick = (((*opl2).oper[op].tick + 1) as c_double % SAMPLE_RATE) as c_uint;
        (*opl2).oper[op].lastsine = sine;

        if (*opl2).oper[op].inattack != 0 {
            if let Some(v) = opl2_attack.get((*opl2).oper[op].attackval as usize) {
                (*opl2).oper[op].envelope *= *v;
                if (*opl2).oper[op].envelope >= 1.0 {
                    (*opl2).oper[op].inattack = 0;
                }
            }
        } else {
            if let Some(a) = opl2_decay.get((*opl2).oper[op].decayval as usize) {
                (*opl2).oper[op].envelope *= *a;
                if (*opl2).oper[op].sustain != 0 {
                    if let Some(b) = opl2_suslevel.get((*opl2).oper[op].sustainlevel as usize) {
                        if (*opl2).oper[op].envelope < *b {
                            (*opl2).oper[op].envelope = *b;
                        }
                    }
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn opl2_init(opl2: *mut OPL2_t) {
    unsafe {
        memset(opl2 as *mut c_void, 0, size_of::<OPL2_t>());
        ports_cbRegister(
            0x388,
            2,
            opl2_read as *mut ReadB,
            null_mut(),
            opl2_write as *mut WriteB,
            null_mut(),
            opl2 as *mut c_void,
        );

        for i in 0..0x16 {
            (*opl2).oper[i].opdata.op = i as c_uchar;
            (*opl2).oper[i].opdata.opl2 = opl2 as *mut c_void;
            let data = &mut (*opl2).oper[i].opdata as *mut OPL2CB_t;
            let data = data as *mut c_void;
            (*opl2).oper[i].timer = timing_addTimer(
                opl2_tickOperator as *mut c_void,
                data,
                SAMPLE_RATE,
                TIMING_DISABLED,
            );
        }
    }
}

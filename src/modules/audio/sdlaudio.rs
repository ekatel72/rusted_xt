#![allow(non_snake_case)]
#![allow(static_mut_refs)]

use core::ffi::{c_double, c_int, c_short, c_uchar, c_uint, c_ushort, c_void};
use core::slice::from_raw_parts_mut;
use std::ptr::{null_mut, write_bytes};

use crate::machine_defines::MACHINE_t;
use crate::modules::audio::blaster::blaster_getSample;
use crate::timing::{
    TIMING_ENABLED, timing_addTimer, timing_timerDisable, timing_timerEnable,
    timing_updateIntervalFreq,
};
use crate::types::SAMPLE_RATE;

const SAMPLE_BUFFER: c_ushort = 4800;
const AUDIO_S16: c_ushort = 32784;

use crate::modules::audio::nukedopl::{Bit16s, Bit32u, OPL3_GenerateStream};
use crate::modules::audio::pcspeaker::pcspeaker_getSample;

#[unsafe(no_mangle)]
pub static mut sdlaudio_mutex: *mut SDL_mutex = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlaudio_canFill: *mut SDL_cond = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlaudio_canBuffer: *mut SDL_cond = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlaudio_useMachine: *mut MACHINE_t = null_mut();
#[unsafe(no_mangle)]
pub static mut sdlaudio_rateFast: c_double = 0.0;
#[unsafe(no_mangle)]
pub static mut sdlaudio_timer: c_uint = 0;
#[unsafe(no_mangle)]
pub static mut sdlaudio_bufferpos: c_short = 0;
#[unsafe(no_mangle)]
pub static mut sdlaudio_updateTiming: c_uchar = 0;
#[unsafe(no_mangle)]
pub static mut sdlaudio_buffer: [c_uchar; SAMPLE_BUFFER as usize] = [0; SAMPLE_BUFFER as usize];

unsafe extern "C" {
    pub fn SDL_CreateMutex() -> *mut SDL_mutex;
    pub fn SDL_CreateCond() -> *mut SDL_cond;
    pub fn SDL_PauseAudio(pause_on: c_int);
    pub fn SDL_CondSignal(cond: *mut SDL_cond) -> c_int;
    pub fn SDL_OpenAudio(desired: *mut SDL_AudioSpec, obtained: *mut SDL_AudioSpec) -> c_int;
}

const SDLAUDIO_TIMING_FAST: c_uchar = 1;
const SDLAUDIO_TIMING_NORMAL: c_uchar = 2;

type CbSas = unsafe extern "C" fn(userdata: *mut c_void, stream: *mut c_uchar, len: c_int);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_AudioSpec {
    pub freq: c_int,
    pub format: c_ushort,
    pub channels: c_uchar,
    pub silence: c_uchar,
    pub samples: c_ushort,
    pub padding: c_ushort,
    pub size: c_uint,
    pub callback: *mut CbSas,
    pub userdata: *mut c_void,
}

pub const SDL_INIT_AUDIO: c_uint = 16;
unsafe extern "C" {
    pub fn SDL_Init(flags: c_uint) -> c_int;
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_mutex {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_cond {
    _unused: [c_uchar; 0],
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_bufferSample(val: c_short) {
    unsafe {
        let idx = sdlaudio_bufferpos as usize;
        if idx >= SAMPLE_BUFFER as usize {
            //this shouldn't happen
            return;
        }

        sdlaudio_buffer[idx] = val as c_uchar;
        sdlaudio_bufferpos += 1;

        if sdlaudio_bufferpos < ((SAMPLE_BUFFER as c_double) * 0.5) as c_short {
            sdlaudio_updateTiming = SDLAUDIO_TIMING_FAST;
        } else if sdlaudio_bufferpos >= (SAMPLE_BUFFER as c_double * 0.75) as c_short {
            sdlaudio_updateTiming = SDLAUDIO_TIMING_NORMAL;
        }

        if sdlaudio_bufferpos == SAMPLE_BUFFER as c_short {
            timing_timerDisable(sdlaudio_timer);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_moveBuffer(dst: *mut c_uchar, len: usize) {
    unsafe {
        write_bytes(dst, 0, len);
        let dst: &mut [c_uchar] = from_raw_parts_mut(dst, len);
        if sdlaudio_bufferpos < (SAMPLE_BUFFER as c_double * 0.75) as c_short {
            timing_timerEnable(sdlaudio_timer);
        }

        if (sdlaudio_bufferpos << 1) < len as c_short {
            SDL_PauseAudio(1);
            return;
        }

        let i: usize = 0;
        for i in 0..(len >> 1) {
            if i >= dst.len() {
                break;
            }
            if let Some(v) = sdlaudio_buffer.get(i) {
                dst[i] = *v;
            } else {
                break;
            }
        }

        let size = SAMPLE_BUFFER as usize;
        let start = i;
        let shift_amount = len >> 1;
        for i in start..(sdlaudio_bufferpos as usize) {
            if i < shift_amount {
                continue;
            }
            let idx = i - shift_amount;
            if idx >= size || i >= size {
                break;
            }
            sdlaudio_buffer[idx] = sdlaudio_buffer[i];
        }
        sdlaudio_bufferpos -= (len >> 1) as c_short;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_fill(_: *mut c_void, stream: *mut c_uchar, len: c_int) {
    unsafe {
        sdlaudio_moveBuffer(stream, len as usize);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_init(machine: *mut MACHINE_t) -> c_int {
    unsafe {
        if machine.is_null() {
            return -1;
        }
        if SDL_Init(SDL_INIT_AUDIO) != 0 {
            return -1;
        }

        sdlaudio_mutex = SDL_CreateMutex();
        sdlaudio_canFill = SDL_CreateCond();
        sdlaudio_canBuffer = SDL_CreateCond();

        let mut wanted = SDL_AudioSpec {
            freq: SAMPLE_RATE as c_int,
            format: AUDIO_S16,
            channels: 1,
            samples: SAMPLE_BUFFER >> 2,
            callback: sdlaudio_fill as *mut CbSas,
            userdata: null_mut(),
            silence: 0,
            padding: 0,
            size: 0,
        };

        if SDL_OpenAudio(&mut wanted, null_mut()) < 0 {
            return -1;
        }

        sdlaudio_useMachine = machine;

        sdlaudio_rateFast = SAMPLE_RATE * 1.01;

        sdlaudio_timer = timing_addTimer(
            sdlaudio_generateSample as *mut c_void,
            null_mut(),
            SAMPLE_RATE,
            TIMING_ENABLED,
        );

        SDL_PauseAudio(1);
        SDL_CondSignal(sdlaudio_canFill);
        SDL_CondSignal(sdlaudio_canBuffer);

        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_generateSample(_: *mut c_void) {
    unsafe {
        let mut val: c_short = pcspeaker_getSample(&mut (*sdlaudio_useMachine).pcspeaker) / 3;
        if (*sdlaudio_useMachine).mixOPL != 0 {
            let mut OPLsample: [c_short; 2usize] = [0, 0];
            OPL3_GenerateStream(
                &mut (*sdlaudio_useMachine).OPL3,
                &mut OPLsample as *mut Bit16s,
                OPLsample.len() as Bit32u,
                1,
            );
            val += OPLsample[0] / 2;
        }
        if (*sdlaudio_useMachine).mixBlaster != 0 {
            val += blaster_getSample(&mut (*sdlaudio_useMachine).blaster) / 3;
        }

        sdlaudio_bufferSample(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sdlaudio_updateSampleTiming() {
    unsafe {
        if sdlaudio_updateTiming == SDLAUDIO_TIMING_FAST {
            timing_updateIntervalFreq(sdlaudio_timer, sdlaudio_rateFast);
        } else if sdlaudio_updateTiming == SDLAUDIO_TIMING_NORMAL {
            timing_updateIntervalFreq(sdlaudio_timer, SAMPLE_RATE);
            SDL_PauseAudio(0);
        }
        sdlaudio_updateTiming = 0;
    }
}

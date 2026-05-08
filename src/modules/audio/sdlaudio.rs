#![allow(non_snake_case)]
#![allow(static_mut_refs)]

use core::ffi::c_void;
use core::slice::from_raw_parts_mut;
use std::ptr::{null_mut, write_bytes};

use crate::machine_types::MACHINE_t;
use crate::modules::audio::blaster::BLASTER_t;
use crate::timing::{TIMING_ENABLED, Timing};
use crate::types::SAMPLE_RATE;

const SAMPLE_BUFFER: u16 = 4800;
const AUDIO_S16: u16 = 32784;

use crate::modules::audio::nukedopl::{Bit16s, Bit32u, OPL3};
use crate::modules::audio::pcspeaker::PCSPEAKER_t;

pub const SDL_INIT_AUDIO: u32 = 16;

unsafe extern "C" {
    pub fn SDL_Init(flags: u32) -> i32;
    pub fn SDL_CreateMutex() -> *mut SDL_mutex;
    pub fn SDL_CreateCond() -> *mut SDL_cond;
    pub fn SDL_PauseAudio(pause_on: i32);
    pub fn SDL_CondSignal(cond: *mut SDL_cond) -> i32;
    pub fn SDL_OpenAudio(desired: *mut SDL_AudioSpec, obtained: *mut SDL_AudioSpec) -> i32;
}

const SDLAUDIO_TIMING_FAST: u8 = 1;
const SDLAUDIO_TIMING_NORMAL: u8 = 2;

type CbSas = unsafe extern "C" fn(userdata: *mut c_void, stream: *mut u8, len: i32);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_AudioSpec {
    pub freq: i32,
    pub format: u16,
    pub channels: u8,
    pub silence: u8,
    pub samples: u16,
    pub padding: u16,
    pub size: u32,
    pub callback: *mut CbSas,
    pub userdata: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_mutex {
    _unused: [u8; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct SDL_cond {
    _unused: [u8; 0],
}

pub struct SdlAudio {
    pub mutex: *mut SDL_mutex,
    pub canFill: *mut SDL_cond,
    pub canBuffer: *mut SDL_cond,
    pub useMachine: *mut MACHINE_t,
    pub rateFast: f64,
    pub timer: u32,
    pub bufferpos: i16,
    pub updateTiming: u8,
    pub buffer: [u8; SAMPLE_BUFFER as usize],
    pub timing: *mut Timing,
}

impl SdlAudio {
    pub fn new() -> SdlAudio {
        SdlAudio {
            mutex: null_mut(),
            canFill: null_mut(),
            canBuffer: null_mut(),
            useMachine: null_mut(),
            rateFast: 0.0,
            timer: 0,
            bufferpos: 0,
            updateTiming: 0,
            buffer: [0; SAMPLE_BUFFER as usize],
            timing: null_mut(),
        }
    }

    pub fn init(inst: *mut SdlAudio, machine: *mut MACHINE_t) {
        unsafe {
            if machine.is_null() {
                panic!("*machine is null");
            }
            if SDL_Init(SDL_INIT_AUDIO) != 0 {
                panic!("SDL_Init() failed");
            }
            let timing: *mut Timing = &mut (*machine).timing;
            (*inst).timing = timing;
            (*inst).mutex = SDL_CreateMutex();
            (*inst).canFill = SDL_CreateCond();
            (*inst).canBuffer = SDL_CreateCond();

            let mut wanted = SDL_AudioSpec {
                freq: SAMPLE_RATE as i32,
                format: AUDIO_S16,
                channels: 1,
                samples: SAMPLE_BUFFER >> 2,
                callback: Self::fill as *mut CbSas,
                userdata: inst as *mut c_void,
                silence: 0,
                padding: 0,
                size: 0,
            };

            if SDL_OpenAudio(&mut wanted, null_mut()) < 0 {
                panic!("SDL_OpenAudio() failed");
            }

            (*inst).useMachine = machine;

            (*inst).rateFast = SAMPLE_RATE * 1.01;

            (*inst).timer = Timing::addTimer(
                timing,
                Self::generateSample(inst),
                SAMPLE_RATE,
                TIMING_ENABLED,
            );

            SDL_PauseAudio(1);
            SDL_CondSignal((*inst).canFill);
            SDL_CondSignal((*inst).canBuffer);
        }
    }

    pub fn updateSampleTiming(inst: *mut SdlAudio) {
        unsafe {
            if (*inst).updateTiming == SDLAUDIO_TIMING_FAST {
                Timing::updateIntervalFreq((*inst).timing, (*inst).timer, (*inst).rateFast);
            } else if (*inst).updateTiming == SDLAUDIO_TIMING_NORMAL {
                Timing::updateIntervalFreq((*inst).timing, (*inst).timer, SAMPLE_RATE);
                SDL_PauseAudio(0);
            }
            (*inst).updateTiming = 0;
        }
    }

    fn bufferSample(inst: *mut SdlAudio, val: i16) {
        unsafe {
            let idx = (*inst).bufferpos as usize;
            if idx >= SAMPLE_BUFFER as usize {
                //this shouldn't happen
                return;
            }

            (*inst).buffer[idx] = val as u8;
            (*inst).bufferpos += 1;

            if (*inst).bufferpos < ((SAMPLE_BUFFER as f64) * 0.5) as i16 {
                (*inst).updateTiming = SDLAUDIO_TIMING_FAST;
            } else if (*inst).bufferpos >= (SAMPLE_BUFFER as f64 * 0.75) as i16 {
                (*inst).updateTiming = SDLAUDIO_TIMING_NORMAL;
            }

            if (*inst).bufferpos == SAMPLE_BUFFER as i16 {
                Timing::timerDisable((*inst).timing, (*inst).timer);
            }
        }
    }

    fn moveBuffer(inst: *mut SdlAudio, dst: *mut u8, len: usize) {
        unsafe {
            write_bytes(dst, 0, len);
            let dst: &mut [u8] = from_raw_parts_mut(dst, len);
            if (*inst).bufferpos < (SAMPLE_BUFFER as f64 * 0.75) as i16 {
                Timing::timerEnable((*inst).timing, (*inst).timer);
            }

            if ((*inst).bufferpos << 1) < len as i16 {
                SDL_PauseAudio(1);
                return;
            }

            let i: usize = 0;
            for i in 0..(len >> 1) {
                if i >= dst.len() {
                    break;
                }
                if let Some(v) = (*inst).buffer.get(i) {
                    dst[i] = *v;
                } else {
                    break;
                }
            }

            let size = SAMPLE_BUFFER as usize;
            let start = i;
            let shift_amount = len >> 1;
            for i in start..((*inst).bufferpos as usize) {
                if i < shift_amount {
                    continue;
                }
                let idx = i - shift_amount;
                if idx >= size || i >= size {
                    break;
                }
                (*inst).buffer[idx] = (*inst).buffer[i];
            }
            (*inst).bufferpos -= (len >> 1) as i16;
        }
    }

    fn fill(userdata: *mut c_void, stream: *mut u8, len: i32) {
        let ptr = userdata as *mut SdlAudio;
        Self::moveBuffer(ptr, stream, len as usize);
    }

    fn generateSample(inst: *mut SdlAudio) -> Box<dyn FnMut()> {
        Box::new(move || unsafe {
            let mut val: i16 = PCSPEAKER_t::getSample(&mut (*(*inst).useMachine).pcspeaker) / 3;
            if (*(*inst).useMachine).mixOPL != 0 {
                let mut OPLsample: [i16; 2usize] = [0, 0];
                OPL3::GenerateStream(
                    &mut (*(*inst).useMachine).OPL3,
                    &mut OPLsample as *mut Bit16s,
                    OPLsample.len() as Bit32u,
                    1,
                );
                val += OPLsample[0] / 2;
            }
            if (*(*inst).useMachine).mixBlaster != 0 {
                val += BLASTER_t::getSample(&mut (*(*inst).useMachine).blaster) / 3;
            }

            Self::bufferSample(inst, val);
        })
    }
}

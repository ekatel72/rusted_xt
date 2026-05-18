#![allow(non_snake_case)]
#![allow(static_mut_refs)]
#![allow(unused)]

use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::{AudioSubsystem, Sdl};

use crate::machine::MACHINE_t;
use crate::sdl_timing::SdlTiming;
use crate::timing::{TimerCallBack, TimerRequest};
use crate::types::SAMPLE_RATE;
use core::ffi::c_void;
use core::slice::from_raw_parts_mut;
use std::cell::{OnceCell, RefCell};
use std::ptr::{null_mut, write_bytes};
use std::rc::Rc;

const SAMPLE_BUFFER: u16 = 4800;

pub const SDL_INIT_AUDIO: u32 = 16;

const SDLAUDIO_TIMING_FAST: u8 = 1;
const SDLAUDIO_TIMING_NORMAL: u8 = 2;

pub struct SdlAudio {
    pub audio: OnceCell<AudioSubsystem>,
    pub queue: OnceCell<AudioQueue<i16>>,
    pub rateFast: f64,
    pub timer: u32,
    pub bufferpos: i16,
    pub updateTiming: u8,
    pub buffer: [u8; SAMPLE_BUFFER as usize],
    pub timing: OnceCell<SdlTiming>,
}

impl SdlAudio {
    pub fn new() -> SdlAudio {
        SdlAudio {
            audio: OnceCell::new(),
            queue: OnceCell::new(),
            rateFast: 0.0,
            timer: 0,
            bufferpos: 0,
            updateTiming: 0,
            buffer: [0; SAMPLE_BUFFER as usize],
            timing: OnceCell::new(),
        }
    }

    pub fn init(inst: *mut SdlAudio, mut timing: SdlTiming, context: Sdl) {
        unsafe {
            let audio = context.audio().unwrap();
            let _ = (*inst).audio.set(audio.clone());
            let _ = (*inst).timing.set(timing.clone());

            let desired = AudioSpecDesired {
                freq: Some(SAMPLE_RATE as i32),
                channels: Some(1),
                samples: Some(SAMPLE_BUFFER >> 2),
            };

            let queue: AudioQueue<i16> = audio.open_queue(None, &desired).unwrap();
            queue.pause();
            let _ = (*inst).queue.set(queue);
            (*inst).rateFast = SAMPLE_RATE * 1.01;
            (*inst).timer = timing.addTimer(Self::generateSample(inst), SAMPLE_RATE, true);
        }
    }

    pub fn updateSampleTiming(inst: *mut SdlAudio) {
        unsafe {
            let mut timing = (*inst).timing.get_mut().unwrap().clone();
            if (*inst).updateTiming == SDLAUDIO_TIMING_FAST {
                timing.updateIntervalFreq((*inst).timer, (*inst).rateFast);
            } else if (*inst).updateTiming == SDLAUDIO_TIMING_NORMAL {
                timing.updateIntervalFreq((*inst).timer, SAMPLE_RATE);
                (*inst).queue.get_mut().unwrap().resume();
            }
            (*inst).updateTiming = 0;
        }
    }

    fn bufferSample(inst: *mut SdlAudio, val: i16) -> Option<TimerRequest> {
        unsafe {
            let idx = (*inst).bufferpos as usize;
            if idx >= SAMPLE_BUFFER as usize {
                //this shouldn't happen
                return None;
            }

            (*inst).buffer[idx] = val as u8;
            (*inst).bufferpos += 1;

            if (*inst).bufferpos < ((SAMPLE_BUFFER as f64) * 0.5) as i16 {
                (*inst).updateTiming = SDLAUDIO_TIMING_FAST;
            } else if (*inst).bufferpos >= (SAMPLE_BUFFER as f64 * 0.75) as i16 {
                (*inst).updateTiming = SDLAUDIO_TIMING_NORMAL;
            }

            if (*inst).bufferpos == SAMPLE_BUFFER as i16 {
                return Some(TimerRequest {
                    enabled: false,
                    id: (*inst).timer,
                });
            }
            None
        }
    }

    fn moveBuffer(inst: *mut SdlAudio, dst: *mut u8, len: usize) {
        unsafe {
            write_bytes(dst, 0, len);
            let dst: &mut [u8] = from_raw_parts_mut(dst, len);
            if (*inst).bufferpos < (SAMPLE_BUFFER as f64 * 0.75) as i16 {
                let mut timing = (*inst).timing.get_mut().unwrap().clone();
                timing.timerEnable((*inst).timer);
            }

            if ((*inst).bufferpos << 1) < len as i16 {
                (*inst).queue.get_mut().unwrap().pause();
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

    fn generateSample(inst: *mut SdlAudio) -> TimerCallBack {
        Rc::new(RefCell::new(
            move |machine: &mut MACHINE_t| -> Option<TimerRequest> {
                // Should debug later
                // let mut val: i16 = machine.speaker_sample() / 3;
                // if machine.mixOPL() != 0 {
                //     let mut OPLsample: [i16; 2usize] = [0, 0];
                //     machine.OPL3.generate_stream(
                //         &mut OPLsample as *mut i16,
                //         OPLsample.len() as u32,
                //         1,
                //     );
                //     val += OPLsample[0] / 2;
                // }
                // if machine.mixBlaster() != 0 {
                //     val += machine.blaster_sample() / 3;
                // }

                // Self::bufferSample(inst, val)
                None
            },
        ))
    }
}

#![allow(unused)]

use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::{AudioSubsystem, Sdl};

use crate::machine::_Machine;
use crate::sdl_timing::SdlTiming;
use crate::types::{SAMPLE_RATE, Timer, TimerCalleeId, TimerRequest};
use std::cell::OnceCell;
use std::cell::UnsafeCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const SAMPLE_BUFFER: u16 = 512;

const SDLAUDIO_TIMING_FAST: u8 = 1;
const SDLAUDIO_TIMING_NORMAL: u8 = 2;

/// Lock‑free audio ring buffer with single producer and single consumer.
/// The main thread calls write(), and the SDL callback thread calls read().
pub struct AudioRingBuffer {
    data: UnsafeCell<Vec<i16>>,
    write_idx: AtomicUsize,
    read_idx: AtomicUsize,
}

unsafe impl Send for AudioRingBuffer {}
unsafe impl Sync for AudioRingBuffer {}

impl AudioRingBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            data: UnsafeCell::new(vec![0i16; capacity]),
            write_idx: AtomicUsize::new(0),
            read_idx: AtomicUsize::new(0),
        }
    }

    pub fn len(&self) -> usize {
        let w = self.write_idx.load(Ordering::Acquire);
        let r = self.read_idx.load(Ordering::Acquire);
        if w >= r {
            w - r
        } else {
            unsafe { (*self.data.get()).len() - (r - w) }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Called from the main thread (producer). Returns the number of samples written.
    pub fn write(&self, samples: &[i16]) -> usize {
        let w = self.write_idx.load(Ordering::Relaxed);
        let r = self.read_idx.load(Ordering::Acquire);
        let data = unsafe { &mut *self.data.get() };
        let cap = data.len();
        // Leave one element empty to distinguish full vs empty
        let available = if w >= r { cap - (w - r) - 1 } else { r - w - 1 };
        let to_write = samples.len().min(available);
        for i in 0..to_write {
            data[(w + i) % cap] = samples[i];
        }
        if to_write > 0 {
            self.write_idx
                .store((w + to_write) % cap, Ordering::Release);
        }
        to_write
    }

    /// Called from the SDL callback (consumer). Returns the number of samples read.
    pub fn read(&self, out: &mut [i16]) -> usize {
        let r = self.read_idx.load(Ordering::Relaxed);
        let w = self.write_idx.load(Ordering::Acquire);
        let data = unsafe { &*self.data.get() };
        let cap = data.len();
        let available = if w >= r { w - r } else { cap - (r - w) };
        let to_read = out.len().min(available);
        for i in 0..to_read {
            out[i] = data[(r + i) % cap];
        }
        if to_read > 0 {
            self.read_idx.store((r + to_read) % cap, Ordering::Release);
        }
        to_read
    }
}

/// SDL callback struct. Must be `Send`.
/// Does not contain any non‑Send items such as `AudioSubsystem`.
pub struct SdlAudioCallback {
    ring: Arc<AudioRingBuffer>,
}

impl AudioCallback for SdlAudioCallback {
    type Channel = i16;

    fn callback(&mut self, out: &mut [i16]) {
        let read = self.ring.read(out);
        // Fill any missing buffer with silence
        for i in read..out.len() {
            out[i] = 0;
        }
    }
}

pub struct SdlAudio {
    pub audio: OnceCell<AudioSubsystem>,
    pub device: OnceCell<AudioDevice<SdlAudioCallback>>,
    pub ring: Arc<AudioRingBuffer>,
    pub rate_fast: f64,
    pub timer: u32,
    pub update_timing: u8,
    pub timing: OnceCell<SdlTiming>,
}

impl SdlAudio {
    pub fn new() -> SdlAudio {
        SdlAudio {
            audio: OnceCell::new(),
            device: OnceCell::new(),
            ring: Arc::new(AudioRingBuffer::new(8192)),
            rate_fast: 0.0,
            timer: 0,
            update_timing: 0,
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

            let ring = (*inst).ring.clone();
            let device: AudioDevice<SdlAudioCallback> = audio
                .open_playback(None, &desired, |_spec| SdlAudioCallback { ring })
                .unwrap();

            device.resume();
            let _ = (*inst).device.set(device);

            (*inst).rate_fast = SAMPLE_RATE * 1.01;
            let timer = Timer {
                interval: SAMPLE_RATE as u64,
                previous: 0,
                callee_id: TimerCalleeId::SdlAudio,
                enabled: true,
            };
            (*inst).timer = timing.addTimer(timer);
        }
    }

    pub fn update_sample_timing(inst: *mut SdlAudio) {
        unsafe {
            if (*inst).update_timing == SDLAUDIO_TIMING_FAST {
                if let Some(timing) = (*inst).timing.get_mut() {
                    timing.updateIntervalFreq((*inst).timer, (*inst).rate_fast);
                }
            } else if (*inst).update_timing == SDLAUDIO_TIMING_NORMAL {
                if let Some(timing) = (*inst).timing.get_mut() {
                    timing.updateIntervalFreq((*inst).timer, SAMPLE_RATE);
                }
                if let Some(device) = (*inst).device.get() {
                    device.resume();
                }
            }
            (*inst).update_timing = 0;
        }
    }

    pub fn tick(&mut self, machine: &mut _Machine) {
        let mut val: i16 = machine.speaker_sample() / 3;
        // TODO: Add OPL3 / Blaster mixing here when enabled
        // if machine.mixOPL() != 0 {
        //     let mut opl_sample: [i16; 2] = [0, 0];
        //     machine.OPL3.generate_stream(&mut opl_sample, opl_sample.len() as u32, 1);
        //     val += opl_sample[0] / 2;
        // }
        // if machine.mixBlaster() != 0 {
        //     val += machine.blaster_sample() / 3;
        // }

        let sample = [val];
        self.ring.write(&sample);
    }
}

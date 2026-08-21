#![allow(unused)]

use sdl3::audio::{
    AudioCallback, AudioDevice, AudioFormat, AudioFormatNum, AudioSpec, AudioStream,
    AudioStreamWithCallback,
};
use sdl3::{AudioSubsystem, Sdl};

use rusted_xt_core::machine::Machine;
use rusted_xt_core::types::{Timer, TimerCalleeId, TimerRequest, SAMPLE_RATE};
use std::cell::OnceCell;
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const SAMPLE_BUFFER: u16 = 512;

const SDLAUDIO_TIMING_FAST: u8 = 1;
const SDLAUDIO_TIMING_NORMAL: u8 = 2;

/// Lock‑free audio ring buffer with single producer and single consumer.
/// The main thread calls write(), and the SDL callback thread calls read().
pub struct AudioRingBuffer {
    data: UnsafeCell<Vec<f32>>,
    write_idx: AtomicUsize,
    read_idx: AtomicUsize,
}

unsafe impl Send for AudioRingBuffer {}
unsafe impl Sync for AudioRingBuffer {}

impl AudioRingBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            data: UnsafeCell::new(vec![0.0f32; capacity]),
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
    pub fn write(&self, samples: &[f32]) -> usize {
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
    pub fn read(&self, out: &mut [f32]) -> usize {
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

impl AudioCallback<f32> for SdlAudioCallback {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let requested = requested.max(0) as usize;
        let mut buf = vec![0.0f32; requested];
        let read = self.ring.read(&mut buf);
        for i in read..requested {
            buf[i] = f32::SILENCE;
        }
        let _ = stream.put_data_f32(&buf);
    }
}

pub struct SdlAudio {
    pub audio: OnceCell<AudioSubsystem>,
    pub stream: OnceCell<AudioStreamWithCallback<SdlAudioCallback>>,
    pub ring: Arc<AudioRingBuffer>,
    pub rate_fast: f64,
    pub timer: u32,
    pub update_timing: u8,
}

impl SdlAudio {
    pub fn new() -> SdlAudio {
        SdlAudio {
            audio: OnceCell::new(),
            stream: OnceCell::new(),
            ring: Arc::new(AudioRingBuffer::new(8192)),
            rate_fast: 0.0,
            timer: 0,
            update_timing: 0,
        }
    }

    pub fn init(&mut self, context: Sdl) {
        let audio = context.audio().unwrap();
        let _ = self.audio.set(audio.clone());

        let spec = AudioSpec {
            freq: Some(SAMPLE_RATE as i32),
            channels: Some(1),
            format: Some(AudioFormat::f32_sys()),
        };

        let ring = self.ring.clone();
        let callback = SdlAudioCallback { ring };

        let device = AudioDevice::open_playback(&audio, None, &spec).unwrap();
        let stream = device
            .open_playback_stream_with_callback::<SdlAudioCallback, f32>(&spec, callback)
            .unwrap();

        let _ = stream.resume();
        let _ = self.stream.set(stream);

        self.rate_fast = SAMPLE_RATE * 1.01;
        let _timer = Timer {
            interval: SAMPLE_RATE as u64,
            previous: 0,
            callee_id: TimerCalleeId::SdlAudio,
            enabled: true,
            hz: 0,
        };
    }

    pub fn update_sample_timing(inst: *mut SdlAudio) {
        unsafe {
            if (*inst).update_timing == SDLAUDIO_TIMING_FAST {
            } else if (*inst).update_timing == SDLAUDIO_TIMING_NORMAL {
                if let Some(stream) = (*inst).stream.get() {
                    let _ = stream.resume();
                }
            }
            (*inst).update_timing = 0;
        }
    }

    pub fn tick(&mut self, machine: &mut Machine) {
        let mut val: f32 = machine.speaker_sample() / 3.0;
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

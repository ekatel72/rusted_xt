use sdl3::audio::{AudioDevice, AudioFormat, AudioSpec, AudioStreamOwner};
use sdl3::{AudioSubsystem, Sdl};

use rusted_xt_core::types::{Timer, TimerCalleeId, SAMPLE_RATE};
use std::cell::OnceCell;

unsafe impl Send for SdlAudio {}
unsafe impl Sync for SdlAudio {}
pub struct SdlAudio {
    pub audio: OnceCell<AudioSubsystem>,
    pub stream: OnceCell<AudioStreamOwner>,
    pub rate_fast: f64,
}

impl SdlAudio {
    pub fn new() -> SdlAudio {
        SdlAudio {
            audio: OnceCell::new(),
            stream: OnceCell::new(),
            rate_fast: 0.0,
        }
    }

    pub fn init(&mut self, context: Sdl) {
        let audio = context.audio().unwrap();
        let _ = self.audio.set(audio.clone());

        let spec = AudioSpec {
            freq: Some(SAMPLE_RATE as i32),
            channels: Some(2),
            format: Some(AudioFormat::f32_sys()),
        };

        let device = AudioDevice::open_playback(&audio, None, &spec).unwrap();
        let stream = device.open_device_stream(Some(&spec)).unwrap();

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
}

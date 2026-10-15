use crate::{machine::modules::audio::sb16::DEFAULT_SAMPLE_RATE, types::SAMPLE_RATE};

pub const MIXER_VOLUME_SCALE: f32 = 248.0;
const DIRECT_DAC_FILTER_CUTOFF_HZ: f32 = 23000.0;
const DIRECT_DAC_SLEW_MAX_DELTA: f32 = DIRECT_DAC_FILTER_CUTOFF_HZ / (SAMPLE_RATE as f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterMode {
    None,
    Dma,
    DirectDac,
}

#[derive(Default)]
struct Sb16Mixer {
    data: u8,
    status: u8,
    main_vol: [u8; 2],
    dac_vol: [u8; 2],
    fm_vol: [u8; 2],
    cd_vol: [u8; 2],
    line_vol: [u8; 2],
    mic_vol: u8,
    pc_speaker_vol: u8,
    output_ctl: u8,
    input_ctl: [u8; 2],
    input_gain: [u8; 2],
    output_gain: [u8; 2],
    agc: u8,
    treble: [u8; 2],
    bass: [u8; 2],
    irq_setup: u8,
    dma_setup: u8,
}

impl Sb16Mixer {
    pub fn new() -> Sb16Mixer {
        Sb16Mixer::default()
    }

    pub fn reset(&mut self) {
        self.status = 0x80;
        self.main_vol[0] = 0xc0;
        self.main_vol[1] = 0xc0;
        self.dac_vol[0] = 0xc0;
        self.dac_vol[1] = 0xc0;
        self.fm_vol[0] = 0xc0;
        self.fm_vol[1] = 0xc0;
        self.cd_vol[0] = 0x00;
        self.cd_vol[1] = 0x00;
        self.line_vol[0] = 0x00;
        self.line_vol[1] = 0x00;
        self.mic_vol = 0x00;
        self.pc_speaker_vol = 0x00;
        self.output_ctl = 0x1f;
        self.input_ctl[0] = 0x15;
        self.input_ctl[1] = 0x0b;
        self.input_gain[0] = 0x00;
        self.input_gain[1] = 0x00;
        self.output_gain[0] = 0x00;
        self.output_gain[1] = 0x00;
        self.agc = 0x00;
        self.treble[0] = 0x80;
        self.treble[1] = 0x80;
        self.bass[0] = 0x80;
        self.bass[1] = 0x80;
    }

    #[allow(unused)]
    pub fn get_gain(&mut self) -> (f32, f32) {
        let lmain: f32 = self.main_vol[0] as f32 / MIXER_VOLUME_SCALE;
        let rmain: f32 = self.main_vol[1] as f32 / MIXER_VOLUME_SCALE;
        let gain_l = lmain * (self.dac_vol[0] as f32 / MIXER_VOLUME_SCALE);
        let gain_r = rmain * (self.dac_vol[1] as f32 / MIXER_VOLUME_SCALE);
        (gain_l, gain_r)
    }
}

struct SlewRateLimiter {
    prev: f32,
    max_delta: f32,
}

impl SlewRateLimiter {
    fn new(max_delta: f32) -> Self {
        Self {
            prev: 0.0,
            max_delta: max_delta.max(0.0),
        }
    }

    fn reset(&mut self) {
        self.prev = 0.0;
    }

    fn process(&mut self, sample: f32) -> f32 {
        let delta = sample - self.prev;
        let clamped = delta.clamp(-self.max_delta, self.max_delta);
        self.prev += clamped;
        self.prev
    }
}

struct LowpassFilter {
    prev: f32,
    alpha: f32,
}

impl LowpassFilter {
    fn new(cutoff_hz: f32, sample_rate: f32) -> Self {
        if cutoff_hz <= 0.0 || sample_rate <= 0.0 {
            // bypass
            return Self {
                prev: 0.0,
                alpha: 1.0,
            };
        }
        let dt = 1.0 / sample_rate;
        let tau = 1.0 / (2.0 * std::f32::consts::PI * cutoff_hz);
        let alpha = dt / (tau + dt);
        Self { prev: 0.0, alpha }
    }

    fn reset(&mut self) {
        self.prev = 0.0;
    }

    fn process(&mut self, sample: f32) -> f32 {
        self.prev = self.alpha * sample + (1.0 - self.alpha) * self.prev;
        self.prev
    }
}

pub struct AudioProcessor {
    lp_filter_l: LowpassFilter,
    lp_filter_r: LowpassFilter,
    slew_filter_l: SlewRateLimiter,
    slew_filter_r: SlewRateLimiter,
    mixer: Sb16Mixer,
    last_filter_mode: FilterMode,
    filter_enabled: bool,
    output_sample_rate: f32,
    dma_sample_rate: f32,
}

impl AudioProcessor {
    pub fn new() -> AudioProcessor {
        AudioProcessor {
            lp_filter_l: LowpassFilter::new(DIRECT_DAC_FILTER_CUTOFF_HZ, SAMPLE_RATE as f32),
            lp_filter_r: LowpassFilter::new(DIRECT_DAC_FILTER_CUTOFF_HZ, SAMPLE_RATE as f32),
            slew_filter_l: SlewRateLimiter::new(DIRECT_DAC_SLEW_MAX_DELTA),
            slew_filter_r: SlewRateLimiter::new(DIRECT_DAC_SLEW_MAX_DELTA),
            mixer: Sb16Mixer::new(),
            last_filter_mode: FilterMode::None,
            filter_enabled: true,
            output_sample_rate: SAMPLE_RATE as f32,
            dma_sample_rate: DEFAULT_SAMPLE_RATE as f32,
        }
    }

    pub fn set_dma_sample_rate(&mut self, value: f32) {
        self.dma_sample_rate = value;
    }

    pub fn set_irq_setup(&mut self, value: u8) {
        self.mixer.irq_setup = value;
    }

    pub fn set_dma_setup(&mut self, value: u8) {
        self.mixer.dma_setup = value;
    }

    pub fn reset_mixer(&mut self) {
        self.mixer.reset();
    }

    pub fn mixer_data(&self) -> u8 {
        self.mixer.data
    }

    pub fn set_mixer_data(&mut self, value: u8) {
        self.mixer.data = value;
    }

    pub fn main_volumes(&self) -> (f32, f32) {
        let lmain = self.mixer.main_vol[0] as f32 / MIXER_VOLUME_SCALE;
        let rmain = self.mixer.main_vol[1] as f32 / MIXER_VOLUME_SCALE;
        (lmain, rmain)
    }

    pub fn dac_volumes(&self) -> (f32, f32) {
        let ldac = self.mixer.dac_vol[0] as f32 / MIXER_VOLUME_SCALE;
        let rdac = self.mixer.dac_vol[1] as f32 / MIXER_VOLUME_SCALE;
        (ldac, rdac)
    }

    pub fn write_mixer_data(&mut self, data: u8, irq_active: u8) {
        match data {
            0x00 => {
                self.reset_mixer();
                return;
            }
            0x01 => {
                self.mixer.data = self.mixer.status;
            }
            0x04 => {
                self.mixer.data = self.mixer.dac_vol[0] & 0xf0 | self.mixer.dac_vol[1] >> 4;
            }
            0x0a => {
                self.mixer.data = self.mixer.mic_vol >> 5;
            }
            0x22 => {
                self.mixer.data = self.mixer.main_vol[0] & 0xf0 | self.mixer.main_vol[1] >> 4;
            }
            0x26 => {
                self.mixer.data = self.mixer.fm_vol[0] & 0xf0 | self.mixer.fm_vol[1] >> 4;
            }
            0x28 => {
                self.mixer.data = self.mixer.cd_vol[0] & 0xf0 | self.mixer.cd_vol[1] >> 4;
            }
            0x2e => {
                self.mixer.data = self.mixer.line_vol[0] & 0xf0 | self.mixer.line_vol[1] >> 4;
            }
            0x30 | 0x31 => {
                self.mixer.data = self.mixer.main_vol[data as usize & 1];
            }
            0x32 | 0x33 => {
                self.mixer.data = self.mixer.dac_vol[data as usize & 1];
            }
            0x34 | 0x35 => {
                self.mixer.data = self.mixer.fm_vol[data as usize & 1];
            }
            0x36 | 0x37 => {
                self.mixer.data = self.mixer.cd_vol[data as usize & 1];
            }
            0x38 | 0x39 => {
                self.mixer.data = self.mixer.line_vol[data as usize & 1];
            }
            0x3a => {
                self.mixer.data = self.mixer.mic_vol;
            }
            0x3b => {
                self.mixer.data = self.mixer.pc_speaker_vol;
            }
            0x3c => {
                self.mixer.data = self.mixer.output_ctl;
            }
            0x3d | 0x3e => {
                self.mixer.data = self.mixer.input_ctl[(data as usize + 1) & 1];
            }
            0x3f | 0x40 => {
                self.mixer.data = self.mixer.input_gain[(data as usize + 1) & 1];
            }
            0x41 | 0x42 => {
                self.mixer.data = self.mixer.output_gain[(data as usize + 1) & 1];
            }
            0x43 => {
                self.mixer.data = self.mixer.agc;
            }
            0x44 | 0x45 => {
                self.mixer.data = self.mixer.treble[data as usize & 1];
            }
            0x46 | 0x47 => {
                self.mixer.data = self.mixer.bass[data as usize & 1];
            }
            0x80 => {
                self.mixer.data = self.mixer.irq_setup;
            }
            0x81 => {
                self.mixer.data = self.mixer.dma_setup;
            }
            0x82 => {
                self.mixer.data = irq_active | 0x20;
            }
            0x84 => {
                self.mixer.data = data;
            }
            _ => {
                log::info!("SB: Unimplemented mixer index {:02X}", data);
                self.mixer.status = data | 0x80;
                self.mixer.data = 0x0a;
                return;
            }
        }
        self.mixer.status = data;
    }

    pub fn update_mixer_status(&mut self, data: u8) -> Option<u8> {
        match self.mixer.status {
            0x04 => {
                self.mixer.dac_vol[0] = (data & 0xf0) | 8;
                self.mixer.dac_vol[1] = (data << 4) | 8;
            }
            0x0a => {
                self.mixer.mic_vol = (data << 5) | 0x18;
            }
            0x22 => {
                self.mixer.main_vol[0] = (data & 0xf0) | 8;
                self.mixer.main_vol[1] = (data << 4) | 8;
            }
            0x26 => {
                self.mixer.fm_vol[0] = (data & 0xf0) | 8;
                self.mixer.fm_vol[1] = (data << 4) | 8;
            }
            0x28 => {
                self.mixer.cd_vol[0] = (data & 0xf0) | 8;
                self.mixer.cd_vol[1] = (data << 4) | 8;
            }
            0x2e => {
                self.mixer.line_vol[0] = (data & 0xf0) | 8;
                self.mixer.line_vol[1] = (data << 4) | 8;
            }
            0x30 | 0x31 => {
                self.mixer.main_vol[self.mixer.status as usize & 1] = data & 0xf8;
            }
            0x32 | 0x33 => {
                self.mixer.dac_vol[self.mixer.status as usize & 1] = data & 0xf8;
            }
            0x34 | 0x35 => {
                self.mixer.fm_vol[self.mixer.status as usize & 1] = data & 0xf8;
            }
            0x36 | 0x37 => {
                self.mixer.cd_vol[self.mixer.status as usize & 1] = data & 0xf8;
            }
            0x38 | 0x39 => {
                self.mixer.line_vol[self.mixer.status as usize & 1] = data & 0xf8;
            }
            0x3a => {
                self.mixer.mic_vol = data & 0xf8;
            }
            0x3b => {
                self.mixer.pc_speaker_vol = data & 0xc0;
            }
            0x3c => {
                self.mixer.output_ctl = data & 0x1f;
            }
            0x3d | 0x3e => {
                self.mixer.input_ctl[(self.mixer.status as usize + 1) & 1] = data & 0x7f;
            }
            0x3f | 0x40 => {
                self.mixer.input_gain[(self.mixer.status as usize + 1) & 1] = data & 0xc0;
            }
            0x41 | 0x42 => {
                self.mixer.output_gain[(self.mixer.status as usize + 1) & 1] = data & 0xc0;
            }
            0x43 => {
                self.mixer.agc = data & 1;
            }
            0x44 | 0x45 => {
                self.mixer.treble[self.mixer.status as usize & 1] = data & 0xf0;
            }
            0x46 | 0x47 => {
                self.mixer.bass[self.mixer.status as usize & 1] = data & 0xf0;
            }
            0x80 => {
                return Some(0x80);
            }
            0x81 => {
                return Some(0x81);
            }
            _ => {
                return None;
            }
        }
        self.mixer.data = data;
        None
    }

    pub fn update_filter_params(&mut self, mode: FilterMode) {
        if self.last_filter_mode == mode {
            return;
        }
        self.lp_filter_l.reset();
        self.lp_filter_r.reset();
        self.slew_filter_l.reset();
        self.slew_filter_r.reset();
        self.last_filter_mode = mode;

        let sr = self.output_sample_rate;
        match mode {
            FilterMode::DirectDac => {
                // Lowpass and slew filter share the Direct DAC cutoff.
                let fc = DIRECT_DAC_FILTER_CUTOFF_HZ;
                self.lp_filter_l = LowpassFilter::new(fc, sr);
                self.lp_filter_r = LowpassFilter::new(fc, sr);
                let max_delta = fc / sr; // DIRECT_DAC_SLEW_MAX_DELTA
                self.slew_filter_l = SlewRateLimiter::new(max_delta);
                self.slew_filter_r = SlewRateLimiter::new(max_delta);
            }
            FilterMode::Dma => {
                let fc = self.dma_sample_rate / 2.0;
                self.lp_filter_l = LowpassFilter::new(fc, sr);
                self.lp_filter_r = LowpassFilter::new(fc, sr);
                self.slew_filter_l = SlewRateLimiter::new(1.0);
                self.slew_filter_r = SlewRateLimiter::new(1.0);
            }
            _ => {
                self.lp_filter_l = LowpassFilter::new(0.0, sr); // bypass
                self.lp_filter_r = LowpassFilter::new(0.0, sr);
                self.slew_filter_l = SlewRateLimiter::new(1.0);
                self.slew_filter_r = SlewRateLimiter::new(1.0);
            }
        }
    }

    pub fn apply_filters(&mut self, l: f32, r: f32) -> (f32, f32) {
        if !self.filter_enabled {
            return (l, r);
        }

        let l = self.lp_filter_l.process(l);
        let r = self.lp_filter_r.process(r);
        let l = self.slew_filter_l.process(l);
        let r = self.slew_filter_r.process(r);
        (l, r)
    }

    pub fn set_filter_enabled(&mut self, enabled: bool) {
        self.filter_enabled = enabled;
        if !enabled {
            self.lp_filter_l.reset();
            self.lp_filter_r.reset();
            self.slew_filter_l.reset();
            self.slew_filter_r.reset();
        }
    }

    pub fn resample_stereo_linear(input: &[f32], output_samples: usize) -> Vec<f32> {
        if input.is_empty() {
            return vec![0.0f32; output_samples];
        }
        if input.len() >= output_samples {
            return input[..output_samples].to_vec();
        }
        let mut out = Vec::with_capacity(output_samples);
        let in_len = input.len();
        let out_len = output_samples;
        let ch = 2usize;
        let in_frames = in_len / ch;
        let out_frames = out_len / ch;
        if in_frames <= 1 {
            return input[..in_len.min(out_len)].to_vec();
        }
        let ratio = (in_frames - 1) as f64 / out_frames.max(1) as f64;
        for i in 0..out_frames {
            let src_pos = i as f64 * ratio;
            let src_idx = src_pos as usize;
            let frac = src_pos - src_idx as f64;
            let src_next = (src_idx + 1).min(in_frames - 1);
            for c in 0..ch {
                let v0 = input[src_idx * ch + c] as f64;
                let v1 = input[src_next * ch + c] as f64;
                out.push((v0 * (1.0 - frac) + v1 * frac) as f32);
            }
        }
        out
    }
}

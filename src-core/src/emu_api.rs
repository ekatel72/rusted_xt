use crate::machine::modules::disk::BiosDisk;
use crate::machine::{Machine, MachineConfig, MemoryType};
use crate::sync_state::{EmuInputEvent, EmuInputKind, FrameBuffer};
use crate::types::{SAMPLE_RATE, WIN_HEIGHT, WIN_WIDTH};
use std::collections::VecDeque;
use std::path::PathBuf;

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

const DEFAULT_SCREEN_WIDTH: u32 = WIN_WIDTH;
const DEFAULT_SCREEN_HEIGHT: u32 = WIN_HEIGHT;

pub struct EmuCore {
    inner: Machine,
    input_events: VecDeque<EmuInputEvent>,
}

impl EmuCore {
    pub fn new() -> Self {
        Self {
            inner: Machine::new(),
            input_events: VecDeque::new(),
        }
    }

    /// Initialize the machine with a custom `MachineConfig` and ROM data buffers.
    pub fn init_machine_sdl(
        &mut self,
        mut config: MachineConfig,
        rom_data_list: Vec<Option<Vec<u8>>>,
    ) -> Result<(), String> {
        for (i, mem) in config.mem_configs.iter_mut().enumerate() {
            if mem.memtype == MemoryType::Rom || mem.memtype == MemoryType::VideoRom {
                mem.data = rom_data_list[i].clone();
            }
        }

        let bios_disk = BiosDisk::new();
        self.inner.init(config, bios_disk);
        Ok(())
    }

    /// Execute a single frame of emulation.
    pub fn execute_frame(&mut self) {
        self.inner.execute_frame(&mut self.input_events);
    }

    pub fn execute_frame_with_events(&mut self, input_events: &mut VecDeque<EmuInputEvent>) {
        self.inner.execute_frame(input_events);
    }

    /// Render the current screen and return a framebuffer.
    pub fn render_screen_sdl(&mut self) -> FrameBuffer {
        self.inner.data_bus.render_vga();
        if let Some((pixels, stride, width, height)) = self.inner.data_bus.vga_texture_data() {
            FrameBuffer {
                pixels: pixels.to_vec(),
                stride,
                width,
                height,
            }
        } else {
            panic!("Failed to retrieve pixel data.");
        }
    }

    pub fn max_cycles_per_sec(&self) -> u64 {
        self.inner.spd_ctrl.max_cycles_per_sec()
    }

    pub fn flush_to_disk(&self) -> Result<(), String> {
        self.inner
            .flush_to_disk()
            .map_err(|e| format!("flush_to_disk error: {}", e))
    }

    /// Return the stride (width in pixels) of the framebuffer.
    pub fn stride(&self) -> usize {
        DEFAULT_SCREEN_WIDTH as usize
    }

    /// Return the screen height in pixels.
    pub fn screen_height(&self) -> u32 {
        DEFAULT_SCREEN_HEIGHT
    }

    /// Return the screen width in pixels.
    pub fn screen_width(&self) -> u32 {
        DEFAULT_SCREEN_WIDTH
    }

    /// Queue a keyboard scancode for the next frame.
    pub fn key_event(&mut self, scancode: u8, pressed: bool) {
        let fire_cycle = self.inner.cpu.cycles();
        self.input_events.push_back(EmuInputEvent {
            kind: EmuInputKind::Key,
            timestamp_ms: 0,
            fire_cycle,
            scan_code: scancode | if pressed { 0x00 } else { 0x80 },
            pressed,
            x_rel: 0,
            y_rel: 0,
        });
    }

    /// Insert a disk image into the given drive number (0=A:, 1=B:, ...).
    pub fn insert_disk(
        &mut self,
        drivenum: usize,
        data: &[u8],
        path: Option<PathBuf>,
    ) -> Result<(), String> {
        self.inner
            .insert_disk(drivenum, data.to_vec(), path)
            .map_err(|e| format!("insert_disk error: {}", e))?;
        Ok(())
    }

    /// Set the boot drive.
    pub fn set_boot_drive(&mut self, drive: u8) {
        use crate::machine::BootDrive;
        let bd = match drive {
            0x00 => BootDrive::Fd0,
            0x01 => BootDrive::Fd1,
            0x80 => BootDrive::Hd0,
            0x81 => BootDrive::Hd1,
            _ => BootDrive::Fd0,
        };
        self.inner.set_boot_drive(bd);
    }

    /// Toggle MIPS display.
    pub fn set_show_mips(&mut self, show: bool) {
        self.inner.set_show_mips(show);
    }

    pub fn drain_audio_samples_sdl(&mut self) -> Vec<f32> {
        let mut out: Vec<f32> = self.inner.data_bus.drain_pcspeaker_samples();
        if out.is_empty() {
            return out;
        }
        let frames = (out.len() / 2) & !1;

        if self.inner.mix_blaster() {
            let blaster_sr = self.inner.data_bus.blaster_samplerate();
            if blaster_sr > 0.0 {
                let blaster_frames =
                    ((frames as f64) * (blaster_sr / SAMPLE_RATE)).max(1.0) as usize;
                let blaster = self.inner.data_bus.drain_blaster_samples(blaster_frames);
                let resampled = if blaster.len() == frames * 2 {
                    blaster
                } else {
                    Self::resample_stereo_linear(&blaster, frames * 2)
                };
                let len = resampled.len().min(out.len());
                for i in 0..len {
                    out[i] += resampled[i];
                }
            }
        }

        if self.inner.mix_opl() {
            let opl3 = self.inner.opl3_mut();
            let mut mono = vec![0.0f32; frames];
            opl3.generate_stream(&mut mono);
            for i in 0..frames {
                let s = mono[i];
                out[i * 2] += s;
                out[i * 2 + 1] += s;
            }
        }

        out
    }

    fn resample_stereo_linear(input: &[f32], output_samples: usize) -> Vec<f32> {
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

impl Default for EmuCore {
    fn default() -> Self {
        Self::new()
    }
}

use crate::machine::modules::disk::BiosDisk;
use crate::machine::{Machine, MachineConfig, MemoryType};
use crate::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer};
use crate::types::{WIN_HEIGHT, WIN_WIDTH};
use std::collections::VecDeque;
use std::path::PathBuf;

const DEFAULT_SCREEN_WIDTH: u32 = WIN_WIDTH;
const DEFAULT_SCREEN_HEIGHT: u32 = WIN_HEIGHT;

/// Emulator core API wrapper.
/// Wraps a `Machine` instance and exposes a simple API for frame-by-frame execution.
pub struct EmuCore {
    inner: Machine,
    scancodes: VecDeque<EmuKeyEvent>,
    mouse_events: VecDeque<EmuMouseEvent>,
}

impl EmuCore {
    /// Create a new uninitialized machine.
    pub fn new() -> Self {
        Self {
            inner: Machine::new(),
            scancodes: VecDeque::new(),
            mouse_events: VecDeque::new(),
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
        self.inner
            .execute_frame(&mut self.scancodes, &mut self.mouse_events);
    }

    pub fn execute_frame_with_events(
        &mut self,
        scancodes: &mut VecDeque<EmuKeyEvent>,
        mouse_events: &mut VecDeque<EmuMouseEvent>,
    ) {
        self.inner.execute_frame(scancodes, mouse_events);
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
        // fire_cycle is used to delay the scancode injection.
        // Fire immediately at the current CPU cycle.
        let fire_cycle = self.inner.cpu.cycles();
        self.scancodes.push_back(EmuKeyEvent {
            code: scancode | if pressed { 0x00 } else { 0x80 },
            fire_cycle,
        });
    }

    /// Queue a mouse movement event.
    pub fn mouse_move(&mut self, x_rel: i32, y_rel: i32) {
        self.mouse_events.push_back(EmuMouseEvent {
            x_rel,
            y_rel,
            btn_pressed: false,
        });
    }

    /// Queue a mouse button event.
    pub fn mouse_button(&mut self, pressed: bool) {
        self.mouse_events.push_back(EmuMouseEvent {
            x_rel: 0,
            y_rel: 0,
            btn_pressed: pressed,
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

    /// Set the serial baud rate.
    pub fn set_baudrate(&mut self, rate: u32) {
        self.inner.set_baudrate(rate);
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
        let mut samples: Vec<f32> = self.inner.data_bus.drain_pcspeaker_samples();
        if self.inner.mix_opl() {
            let opl3 = self.inner.opl3_mut();
            let mut buf = vec![0.0f32; samples.len()];
            opl3.generate_stream(&mut buf);
            for i in 0..samples.len() {
                samples[i] += buf[i];
            }
        }
        samples
    }
}

impl Default for EmuCore {
    fn default() -> Self {
        Self::new()
    }
}

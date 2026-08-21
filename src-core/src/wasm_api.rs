use crate::machine::modules::disk::BiosDisk;
use crate::machine::{Machine, MachineConfig, MemoryType};
use crate::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer};
use crate::types::{WIN_HEIGHT, WIN_WIDTH};
use js_sys::wasm_bindgen::prelude::*;
use std::collections::VecDeque;
use std::path::PathBuf;

const DEFAULT_SCREEN_WIDTH: u32 = WIN_WIDTH;
const DEFAULT_SCREEN_HEIGHT: u32 = WIN_HEIGHT;

// #[wasm_bindgen]
// extern "C" {
//     #[wasm_bindgen(js_namespace = console)]
//     fn log(s: &str);
// }

/// JS/WASM bridge for the emulator core.
/// Wraps a `Machine` instance and exposes a simple API for frame-by-frame execution.
// #[wasm_bindgen]
pub struct WasmMachine {
    inner: Machine,
    scancodes: VecDeque<EmuKeyEvent>,
    mouse_events: VecDeque<EmuMouseEvent>,
}

// #[wasm_bindgen]
impl WasmMachine {
    /// Create a new uninitialized machine.
    // #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Machine::new(),
            scancodes: VecDeque::new(),
            mouse_events: VecDeque::new(),
        }
    }

    /// Initialize the machine with a custom `MachineConfig` and ROM data buffers.
    /// `config_json` is the MachineConfig serialized as JSON.
    /// `rom_data_list` is an Array of Uint8Array buffers corresponding to mem_configs indices.
    /// Only entries for Rom/VideoRom memory types are consumed.
    pub fn init_machine(
        &mut self,
        config_json: &str,
        rom_data_list: js_sys::Array,
    ) -> Result<(), JsValue> {
        let mut config: MachineConfig = serde_json::from_str(config_json)
            .map_err(|e| JsValue::from_str(&format!("config parse error: {}", e)))?;

        for (i, mem) in config.mem_configs.iter_mut().enumerate() {
            if mem.memtype == MemoryType::Rom || mem.memtype == MemoryType::VideoRom {
                if let Some(data) = rom_data_list.get(i as u32).dyn_ref::<js_sys::Uint8Array>() {
                    mem.data = Some(data.to_vec());
                }
            }
        }

        let bios_disk = BiosDisk::new();
        self.inner.init(config, bios_disk);
        Ok(())
    }

    pub fn init_machine_sdl(
        &mut self,
        config_json: &str,
        rom_data_list: Vec<Option<Vec<u8>>>,
    ) -> Result<(), String> {
        let mut config: MachineConfig =
            serde_json::from_str(config_json).map_err(|e| format!("config parse error: {}", e))?;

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

    /// Render the current screen and return a `Uint32Array` pixel buffer.
    /// Each element is a little-endian 0xAABBGGRR value; when viewed as
    /// bytes this becomes the R-G-B-A ordering required by `ImageData`.
    pub fn render_screen(&mut self) -> js_sys::Uint32Array {
        self.inner.databus.render_vga();
        if let Some((pixels, _stride, _width, _height)) = self.inner.databus.vga_texture_data() {
            js_sys::Uint32Array::from(&pixels[..])
        } else {
            // No data ready yet (e.g. before first VGA draw callback).
            // Return a black framebuffer so the JS side always gets a
            // correctly-sized buffer.
            let size = (self.screen_width() * self.screen_height()) as u32;
            js_sys::Uint32Array::new_with_length(size)
        }
    }

    pub fn render_screen_sdl(&mut self) -> FrameBuffer {
        self.inner.databus.render_vga();
        if let Some((pixels, stride, width, height)) = self.inner.databus.vga_texture_data() {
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
    // #[wasm_bindgen(getter)]
    pub fn stride(&self) -> usize {
        DEFAULT_SCREEN_WIDTH as usize
    }

    /// Return the screen height in pixels.
    // #[wasm_bindgen(getter)]
    pub fn screen_height(&self) -> u32 {
        DEFAULT_SCREEN_HEIGHT
    }

    /// Return the screen width in pixels.
    // #[wasm_bindgen(getter)]
    pub fn screen_width(&self) -> u32 {
        DEFAULT_SCREEN_WIDTH
    }

    /// Queue a keyboard scancode for the next frame.
    pub fn key_event(&mut self, scancode: u8, pressed: bool) {
        // fire_cycle is used to delay the scancode injection.
        // For WASM, we fire immediately at the current CPU cycle.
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
    ) -> Result<(), JsValue> {
        self.inner
            .insert_disk(drivenum, data.to_vec(), path)
            .map_err(|e| JsValue::from_str(&format!("insert_disk error: {}", e)))?;
        Ok(())
    }

    /// Set the serial baud rate.
    pub fn set_baudrate(&mut self, rate: u32) {
        self.inner.set_baudrate(rate);
    }

    /// Set the boot drive.
    pub fn set_bootdrive(&mut self, drive: u8) {
        use crate::machine::BootDrive;
        let bd = match drive {
            0x00 => BootDrive::Fd0,
            0x01 => BootDrive::Fd1,
            0x80 => BootDrive::Hd0,
            0x81 => BootDrive::Hd1,
            _ => BootDrive::Fd0,
        };
        self.inner.set_bootdrive(bd);
    }

    /// Toggle MIPS display.
    pub fn set_show_mips(&mut self, show: bool) {
        self.inner.set_show_mips(show);
    }

    /// Drain the accumulated PC speaker audio samples for this frame.
    /// Returns an `Int16Array` view into WASM linear memory. Callers should copy promptly.
    pub fn drain_audio_samples(&mut self) -> js_sys::Float32Array {
        let samples = self.inner.databus.drain_pcspeaker_samples();
        js_sys::Float32Array::from(&samples[..])
    }

    pub fn drain_audio_samples_sdl(&mut self) -> Vec<f32> {
        let mut samples = self.inner.databus.drain_pcspeaker_samples();
        if self.inner.mix_opl() {
            let opl3 = self.inner.opl3_mut();
            let mut opl_buf = vec![0.0f32; samples.len() * 2];
            opl3.generate_stream(&mut opl_buf);
            // #[cfg(debug_assertions)]
            // {
            //     use std::fs::OpenOptions;
            //     use std::io::Write;
            //     let mut f = OpenOptions::new().create(true).append(true).open("/Users/ekatel/projects/rusted_xt_sdl/opldump.raw").unwrap();
            //     for s in &opl_buf {
            //         let v = (s * 32767.0) as i16;
            //         f.write_all(&v.to_le_bytes()).unwrap();
            //     }
            // }
            for i in 0..samples.len() {
                let opl_mono = (opl_buf[i * 2] + opl_buf[i * 2 + 1]) / 2.0;
                samples[i] += opl_mono;
            }
        }
        samples
    }
}

impl Default for WasmMachine {
    fn default() -> Self {
        Self::new()
    }
}

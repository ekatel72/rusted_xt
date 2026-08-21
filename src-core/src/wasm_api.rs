use crate::machine::modules::disk::BiosDisk;
use crate::machine::{Machine, MachineConfig, MemoryType};
use crate::sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer};
use js_sys::wasm_bindgen::prelude::*;
use std::collections::VecDeque;

const DEFAULT_SCREEN_WIDTH: u32 = 640;
const DEFAULT_SCREEN_HEIGHT: u32 = 400;

pub struct WasmMachine {
    inner: Machine,
    scancodes: VecDeque<EmuKeyEvent>,
    mouse_events: VecDeque<EmuMouseEvent>,
}

impl WasmMachine {
    pub fn new() -> Self {
        Self {
            inner: Machine::new(),
            scancodes: VecDeque::new(),
            mouse_events: VecDeque::new(),
        }
    }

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

    pub fn render_screen(&mut self) -> js_sys::Uint32Array {
        self.inner.databus.render_vga();
        if let Some((pixels, _stride)) = self.inner.databus.vga_texture_data() {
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
        if let Some((pixels, stride)) = self.inner.databus.vga_texture_data() {
            FrameBuffer {
                pixels: pixels.to_vec(),
                stride,
            }
        } else {
            panic!("Failed to retrieve pixel data.");
        }
    }

    pub fn max_cycles_per_sec(&self) -> u64 {
        self.inner.spd_ctrl.max_cycles_per_sec()
    }

    pub fn stride(&self) -> usize {
        DEFAULT_SCREEN_WIDTH as usize
    }

    pub fn screen_height(&self) -> u32 {
        DEFAULT_SCREEN_HEIGHT
    }

    pub fn screen_width(&self) -> u32 {
        DEFAULT_SCREEN_WIDTH
    }

    pub fn key_event(&mut self, scancode: u8, pressed: bool) {
        let fire_cycle = self.inner.cpu.cycles();
        self.scancodes.push_back(EmuKeyEvent {
            code: scancode | if pressed { 0x00 } else { 0x80 },
            fire_cycle,
        });
    }

    pub fn mouse_move(&mut self, x_rel: i32, y_rel: i32) {
        self.mouse_events.push_back(EmuMouseEvent {
            x_rel,
            y_rel,
            btn_pressed: false,
        });
    }

    pub fn mouse_button(&mut self, pressed: bool) {
        self.mouse_events.push_back(EmuMouseEvent {
            x_rel: 0,
            y_rel: 0,
            btn_pressed: pressed,
        });
    }

    pub fn insert_disk(&mut self, drivenum: usize, data: &[u8]) -> Result<(), JsValue> {
        self.inner
            .insert_disk(drivenum, data.to_vec())
            .map_err(|e| JsValue::from_str(&format!("insert_disk error: {}", e)))?;
        Ok(())
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.inner.set_baudrate(rate);
    }

    pub fn set_bootdrive(&mut self, drive: u8) {
        use crate::machine::BootDrive;
        let bd = match drive {
            0 => BootDrive::Fd0,
            1 => BootDrive::Fd1,
            2 => BootDrive::Hd0,
            _ => BootDrive::Fd0,
        };
        self.inner.set_bootdrive(bd);
    }

    pub fn set_show_mips(&mut self, show: bool) {
        self.inner.set_show_mips(show);
    }

    pub fn drain_audio_samples(&mut self) -> js_sys::Int16Array {
        let samples = self.inner.databus.drain_pcspeaker_samples();
        js_sys::Int16Array::from(&samples[..])
    }

    pub fn drain_audio_samples_sdl(&mut self) -> Vec<i16> {
        self.inner.databus.drain_pcspeaker_samples()
    }
}

impl Default for WasmMachine {
    fn default() -> Self {
        Self::new()
    }
}

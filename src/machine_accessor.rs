use std::sync::{Arc, Mutex};

use crate::machine::*;
use crate::{
    chipset::{i8237::I8237, i8259::I8259, uart::UART},
    cpu::types::CPU_t,
    memory_map::MemoryMap,
    modules::{
        audio::{nukedopl::Opl3, pcspeaker::PCSPEAKER, sdlaudio::SdlAudio},
        disk::biosdisk::BootDrive,
        input::mouse::MOUSE,
    },
    speed_control::SpeedControl,
    timing::Timing,
};
use anyhow::Result;

impl Machine {

    pub fn update_sample_timing(&mut self, sdl_audio: *mut SdlAudio) {
        SdlAudio::updateSampleTiming(sdl_audio);
    }

    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let mut bios_disk = self.0.lock().unwrap().bios_disk.clone();
        bios_disk.insert(self, drivenum, filename)
    }

    pub fn instructionsperloop(&mut self) -> u32 {
        self.0.lock().unwrap().spd_ctrl.instructionsperloop()
    }

    pub fn speed(&mut self) -> f64 {
        self.0.lock().unwrap().speed
    }

    pub fn speaker_sample(&self) -> i16 {
        self.0.lock().unwrap().pcspeaker.getSample()
    }

    pub fn mixBlaster(&self) -> u8 {
        self.0.lock().unwrap().mixBlaster
    }

    pub fn blaster_sample(&mut self) -> i16 {
        self.0.lock().unwrap().blaster.getSample()
    }

    pub fn mixOPL(&self) -> u8 {
        self.0.lock().unwrap().mixOPL
    }

    pub fn scancode(&self) -> u8 {
        self.0.lock().unwrap().KeyState.scancode
    }

    pub fn timing_clone(&mut self) -> Timing {
        self.0.lock().unwrap().timing.clone()
    }

    pub fn i8259_clone(&mut self) -> I8259 {
        self.0.lock().unwrap().i8259.clone()
    }

    pub fn i8237_clone(&mut self) -> I8237 {
        self.0.lock().unwrap().i8237.clone()
    }

    pub fn mouse_clone(&mut self) -> MOUSE {
        self.0.lock().unwrap().mouse.clone()
    }

    pub fn uart_clone(&mut self, index: usize) -> UART {
        self.0.lock().unwrap().UART.get_mut(index).unwrap().clone()
    }

    pub fn running_clone(&mut self) -> Arc<Mutex<bool>> {
        self.0.lock().unwrap().running.clone()
    }

    pub fn pcspeaker_clone(&mut self) -> PCSPEAKER {
        self.0.lock().unwrap().pcspeaker.clone()
    }

    pub fn spd_ctrl_clone(&mut self) -> SpeedControl {
        self.0.lock().unwrap().spd_ctrl.clone()
    }

    pub fn memmap_clone(&mut self) -> MemoryMap {
        self.0.lock().unwrap().CPU.memmap.clone()
    }

    pub fn cpu_ptr(&mut self) -> *mut CPU_t {
        &mut self.0.lock().unwrap().CPU as *mut CPU_t
    }

    pub fn opl3_clone(&mut self) -> Opl3 {
        self.0.lock().unwrap().OPL3.clone()
    }

    pub fn set_hwflags_or(&mut self, v: u64) {
        self.0.lock().unwrap().hwflags |= v;
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.0.lock().unwrap().baudrate = rate;
    }

    pub fn set_bootdrive(&mut self, drive: BootDrive) {
        self.0.lock().unwrap().bios_disk.set_boot(drive);
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.0.lock().unwrap().KeyState.scancode = code;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.0.lock().unwrap().spd_ctrl.set_showMIPS(b);
    }

    pub fn set_speed(&mut self, value: f64) {
        self.0.lock().unwrap().speed = value;
    }

}

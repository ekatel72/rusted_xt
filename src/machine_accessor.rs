use crate::machine::*;
use crate::modules::video::sdlconsole::SdlConsole;
use crate::types::{TimerCallee, TimerCalleeId, TimerRequest};
use crate::{
    chipset::{i8237::I8237, i8259::I8259, uart::UART},
    cpu::types::CPU_t,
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

    pub fn pcspeaker_clone(&mut self) -> PCSPEAKER {
        self.0.lock().unwrap().pcspeaker.clone()
    }

    pub fn spd_ctrl_clone(&mut self) -> SpeedControl {
        self.0.lock().unwrap().spd_ctrl.clone()
    }

    pub fn opl3_clone(&mut self) -> Opl3 {
        self.0.lock().unwrap().OPL3.clone()
    }

    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let mut ref_mut = self.0.lock().unwrap();
        let mut bios_disk = ref_mut.bios_disk.clone();
        bios_disk.insert(&mut *ref_mut, drivenum, filename)
    }
}

impl MACHINE_t {
    pub fn tick_machine(&mut self, callees: Vec<TimerCalleeId>) {
        if callees.is_empty() {
            return;
        }
        for callee in callees {
            let req = match callee {
                TimerCalleeId::Blaster => {
                    let mut blaster = self.blaster.clone();
                    let res = blaster.tick(self);
                    if let Some(chan) = res.i8237_write_chan {
                        let mut i8237 = self.i8237.clone();
                        i8237.write(self, chan, res.i8237_write_val); //silence
                    }
                    if let Some(irq) = res.i8259_irq {
                        self.i8259.doirq(irq);
                    }
                    res.timer_request
                }
                TimerCalleeId::I8253 => {
                    let res = self.i8253.tick();
                    if let Some(gate) = res.speaker_gate {
                        self.pcspeaker.setGateState(gate, res.speaker_value);
                    }
                    if let Some(irq) = res.i8259_irq {
                        self.i8259.doirq(irq);
                    }
                    None
                }
                TimerCalleeId::I8255 => {
                    self.i8255.tick();
                    None
                }
                TimerCalleeId::PCSpeaker => {
                    self.pcspeaker.tick();
                    None
                }
                TimerCalleeId::Mouse => {
                    let res = self.mouse.tick(&self.UART);
                    if let Some(idx) = res.rxdata_uart_index {
                        let i8259 = self.i8259.clone();
                        self.UART[idx].rxdata(i8259, res.rxdata_value);
                    }
                    None
                }
                TimerCalleeId::VgaBlink => {
                    self.vga.blinkCallback();
                    None
                }
                TimerCalleeId::VgaDraw => {
                    self.vga.drawCallback();
                    None
                }
                TimerCalleeId::VgaHBlink => self.vga.hblankCallback(),
                TimerCalleeId::VgaHBlinkEnd => self.vga.hblankEndCallback(),
                TimerCalleeId::SpeedControlOpTimer => {
                    self.spd_ctrl.optimer();
                    None
                }
                TimerCalleeId::SpeedControlCpuTimer => {
                    self.spd_ctrl.cputimer();
                    None
                }
                _ => None,
            };
            if let Some(req) = req {
                if req.enabled {
                    self.timing.timerEnable(req.id);
                } else {
                    self.timing.timerDisable(req.id);
                }
            }
        }
    }

    pub fn tick_sdl(
        &mut self,
        callees: Vec<TimerCalleeId>,
        console: &mut SdlConsole,
        audio: &mut SdlAudio,
    ) -> Vec<TimerRequest> {
        if callees.is_empty() {
            return Vec::new();
        }
        let mut requests: Vec<TimerRequest> = Vec::new();
        for callee in callees {
            let req = match callee {
                TimerCalleeId::SdlConsole => console.tick(self, callee),
                TimerCalleeId::SdlAudio => audio.tick(self, callee),
                _ => None,
            };
            if let Some(req) = req {
                requests.push(req);
            }
        }
        requests
    }

    pub fn update_sample_timing(&mut self, sdl_audio: *mut SdlAudio) {
        SdlAudio::updateSampleTiming(sdl_audio);
    }

    pub fn instructionsperloop(&mut self) -> u32 {
        self.spd_ctrl.instructionsperloop()
    }

    pub fn do_irq_i8259(&mut self, val: u8) {
        self.i8259.doirq(val);
    }

    pub fn speed(&mut self) -> f64 {
        self.speed
    }

    // pub fn speaker_sample(&self) -> i16 {
    //     self.pcspeaker.getSample()
    // }

    // pub fn mixBlaster(&self) -> u8 {
    //     self.mixBlaster
    // }

    // pub fn blaster_sample(&mut self) -> i16 {
    //     self.blaster.getSample()
    // }

    // pub fn mixOPL(&self) -> u8 {
    //     self.mixOPL
    // }

    pub fn scancode(&self) -> u8 {
        self.KeyState.scancode
    }

    pub fn read_memmap(&mut self, addr32: u32) -> u8 {
        let memmap = self.CPU.memmap.clone();
        memmap.read(self, addr32)
    }

    pub fn write_memmap(&mut self, addr32: u32, value: u8) {
        let mut memmap = self.CPU.memmap.clone();
        memmap.write(self, addr32, value);
    }

    pub fn cpu_ptr(&mut self) -> *mut CPU_t {
        &mut self.CPU as *mut CPU_t
    }

    pub fn set_hwflags_or(&mut self, v: u64) {
        self.hwflags |= v;
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.baudrate = rate;
    }

    pub fn set_bootdrive(&mut self, drive: BootDrive) {
        self.bios_disk.set_boot(drive);
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.KeyState.scancode = code;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.spd_ctrl.set_showMIPS(b);
    }

    pub fn set_speed(&mut self, value: f64) {
        self.speed = value;
    }
}

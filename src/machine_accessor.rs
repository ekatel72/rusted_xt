use crate::machine::*;
use crate::types::TimerCalleeId;
use crate::{
    cpu::types::CPU_t,
    modules::{audio::sdlaudio::SdlAudio, disk::biosdisk::BootDrive, input::mouse::MOUSE},
    timing::Timing,
};
use anyhow::Result;

impl Machine {
    pub fn timing_clone(&mut self) -> Timing {
        self.0.lock().unwrap().timing.clone()
    }

    pub fn mouse_clone(&mut self) -> MOUSE {
        self.0.lock().unwrap().mouse.clone()
    }

    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let mut ref_mut = self.0.lock().unwrap();
        let res = ref_mut.bios_disk.insert(drivenum, filename)?;
        if let Some((addr, cnt)) = res {
            ref_mut.write_memmap(addr, cnt);
        }
        Ok(())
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
                    let res = self.blaster.tick();
                    if res.do_irq {
                        let irq = self.blaster.irq();
                        self.pic8259.doirq(irq);
                    }
                    if res.needs_memory_fill {
                        let dmachan = self.blaster.dmachan();
                        let addr = self.i8237.next_address_w(dmachan); //silence
                        self.write_memmap(addr, res.write_value);
                    }
                    if res.needs_sample_fill {
                        let dmachan = self.blaster.dmachan();
                        let addr = self.i8237.next_address_r(dmachan);
                        let mut sample = self.read_memmap(addr) as i16;
                        sample -= 128;
                        sample *= 256;
                        self.blaster.set_sample(sample);
                    }
                    res.timer_request
                }
                TimerCalleeId::I8253 => {
                    let res = self.pit8253.tick();
                    if let Some(gate) = res.speaker_gate {
                        self.pcspeaker.setGateState(gate, res.speaker_value);
                    }
                    if let Some(irq) = res.i8259_irq {
                        self.pic8259.doirq(irq);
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
                    let res = self.mouse.tick(&self.uart);
                    if let Some(idx) = res.rxdata_uart_index {
                        if let Some(i8259_irq) = self.uart[idx].rxdata(res.rxdata_value) {
                            self.pic8259.doirq(i8259_irq);
                        }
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

    pub fn update_sample_timing(&mut self, sdl_audio: *mut SdlAudio) {
        SdlAudio::updateSampleTiming(sdl_audio);
    }

    pub fn instructionsperloop(&mut self) -> u32 {
        self.spd_ctrl.instructionsperloop()
    }

    pub fn do_irq_i8259(&mut self, val: u8) {
        self.pic8259.doirq(val);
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
        if let Some(v) = self.CPU.memmap.read(addr32) {
            return v;
        }
        // start:0xA0000, count:0x20000
        self.vga.readmemory(addr32)
    }

    pub fn write_memmap(&mut self, addr32: u32, value: u8) {
        if !self.CPU.memmap.write(addr32, value) {
            // start:0xA0000, count:0x20000
            self.vga.writememory(addr32 as u32, value);
        }
    }

    pub fn int13h(&mut self, intnum: u8) {
        let cpu = self.cpu_ptr();
        self.bios_disk.int13h(cpu, intnum);
    }

    pub fn int19h(&mut self, intnum: u8) {
        let cpu = self.cpu_ptr();
        self.bios_disk.int19h(cpu, intnum);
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

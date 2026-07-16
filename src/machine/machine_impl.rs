use std::collections::VecDeque;
#[cfg(debug_assertions)]
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::{
    BootDrive, Machine,
    cpu::{regcs, regds},
};
use crate::{
    sdlaudio::{AudioRingBuffer, SdlAudio},
    sync_state::{EmuKeyEvent, EmuMouseEvent, FrameBuffer},
    types::TimerCalleeId,
};
use anyhow::Result;

#[cfg(debug_assertions)]
use super::cpu::{regax, regbp, regbx, regcx, regdi, regdx, reges, regsi, regsp, regss};
#[cfg(debug_assertions)]
use crate::{LOGFILE_OUTPUT_ENABLED, LOGGING_ENABLED, cpu_logger::ms_write_prototype_log};

impl Machine {
    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let res = self.databus.bios_disk_insert(drivenum, filename)?;
        if let Some((addr, cnt)) = res {
            self.databus.write8(addr, cnt);
        }
        Ok(())
    }

    pub fn execute_frame(
        &mut self,
        scancodes: &Arc<Mutex<VecDeque<EmuKeyEvent>>>,
        mouse_events: &Arc<Mutex<VecDeque<EmuMouseEvent>>>,
        audio_ring: &Arc<AudioRingBuffer>,
    ) {
        self.databus.reset_cycles(self.cpu.cycles());
        while self.databus.remaining_cycles() > 0 {
            self.execute_cpu(scancodes, mouse_events);
            let callees = self.databus.take_callees();
            self.tick_machine(callees);
        }
        let samples = self.databus.drain_pcspeaker_samples();
        if !samples.is_empty() {
            let _ = audio_ring.write(&samples);
        }
    }

    pub fn render_screen(&mut self) -> FrameBuffer {
        self.databus.render_vga();
        if let Some((pixels, stride)) = self.databus.vga_texture_data() {
            FrameBuffer {
                pixels: pixels.to_vec(),
                stride,
            }
        } else {
            panic!("Failed to retrieve pixel data.");
        }
    }

    pub fn do_irq_i8259(&mut self, val: u8) {
        self.databus.pic8259_doirq(val);
    }

    pub fn speaker_sample(&self) -> i16 {
        self.databus.speaker_sample()
    }

    // pub fn mixBlaster(&self) -> u8 {
    //     self.mixBlaster
    // }

    // pub fn blaster_sample(&mut self) -> i16 {
    //     self.blaster.getSample()
    // }

    // pub fn mixOPL(&self) -> u8 {
    //     self.mixOPL
    // }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.databus.set_baudrate(rate);
    }

    pub fn set_bootdrive(&mut self, drive: BootDrive) {
        self.databus.set_bios_disk_boot_drive(drive);
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.spd_ctrl.set_showMIPS(b);
    }

    fn execute_cpu(
        &mut self,
        scancodes: &Arc<Mutex<VecDeque<EmuKeyEvent>>>,
        mouse_events: &Arc<Mutex<VecDeque<EmuMouseEvent>>>,
    ) {
        let mut loopcount: u32 = 0;
        while self.databus.can_continue_exec() {
            if !self.cpu.hltstate() && self.cpu.trap_toggle() {
                self.cpu.intcall(&mut self.databus, 1);
                self.databus.update_timing(self.cpu.cycles());
            }
            if !self.cpu.skip_intr() {
                if self.check_interruption() {
                    self.databus.update_timing(self.cpu.cycles());
                }
            }
            if loopcount % 2 == 0 {
                if self.databus.scancode_readed() {
                    let mut scancodes = scancodes.lock().unwrap();
                    if let Some(key_evt) = scancodes.front() {
                        if self.cpu.cycles() >= key_evt.fire_cycle {
                            let key_evt = scancodes.pop_front().unwrap();
                            if self.databus.set_scancode(key_evt.code) {
                                self.do_irq_i8259(1);
                            }
                        }
                    }
                }
                {
                    let mut mouse_events = mouse_events.lock().unwrap();
                    if mouse_events.front().is_some() {
                        let _mouse_evt = mouse_events.pop_front().unwrap();
                        // machine.databus.handle_mouse_event(evt);
                    }
                }
            }
            self.cpu.set_trap_toggle(self.cpu.tf() != 0);
            if self.cpu.hltstate() {
                let remaining = self.databus.remaining_cycles();
                let next_fire_diff = self
                    .databus
                    .next_fire_cycle()
                    .saturating_sub(self.cpu.cycles());
                let skip_cycles = remaining.min(next_fire_diff);
                if skip_cycles > 0 {
                    self.cpu.add_cycles(skip_cycles);
                    self.databus.update_timing(self.cpu.cycles());
                }
                loopcount += 1;
                continue;
            }
            self.cpu.set_reptype(0);
            self.cpu.set_segoverride(false);
            self.cpu.set_useseg(self.cpu.segregs(regds));
            self.cpu.set_firstip(self.cpu.ip());

            let mut opcode = 0;
            let mut docontinue = false;
            while !docontinue {
                self.cpu.set_savecs(self.cpu.segregs(regcs));
                self.cpu.set_saveip(self.cpu.ip());
                opcode = self
                    .databus
                    .read_segment_u8(self.cpu.segregs(regcs), self.cpu.ip());

                self.cpu.set_opcode(opcode);
                self.cpu.step_ip(1);

                match opcode {
                    /* segment prefix check */
                    0x2E => self.cpu.x2E(),
                    0x3E => self.cpu.x3E(),
                    0x26 => self.cpu.x26(),
                    0x36 => self.cpu.x36(),
                    /* repetition prefix check */
                    0xF3 => self.cpu.xF3(),
                    0xF2 => self.cpu.xF2(),
                    _ => {
                        docontinue = true;
                    }
                }
                #[cfg(debug_assertions)]
                if LOGGING_ENABLED.load(Ordering::Relaxed) {
                    self.log_machine_state(opcode, docontinue, true);
                }
            }
            {
                self.cpu.increase_totalexec(); // += 1;
                match opcode {
                    0x0 => self.cpu.x00(&mut self.databus),
                    0x1 => self.cpu.x01(&mut self.databus),
                    0x2 => self.cpu.x02(&mut self.databus),
                    0x3 => self.cpu.x03(&mut self.databus),
                    0x4 => self.cpu.x04(&mut self.databus),
                    0x5 => self.cpu.x05(&mut self.databus),
                    0x6 => self.cpu.x06(&mut self.databus),
                    0x7 => self.cpu.x07(&mut self.databus),
                    0x8 => self.cpu.x08(&mut self.databus),
                    0x9 => self.cpu.x09(&mut self.databus),
                    0xA => self.cpu.x0A(&mut self.databus),
                    0xB => self.cpu.x0B(&mut self.databus),
                    0xC => self.cpu.x0C(&mut self.databus),
                    0xD => self.cpu.x0D(&mut self.databus),
                    0xE => self.cpu.x0E(&mut self.databus),
                    0x10 => self.cpu.x10(&mut self.databus),
                    0x11 => self.cpu.x11(&mut self.databus),
                    0x12 => self.cpu.x12(&mut self.databus),
                    0x13 => self.cpu.x13(&mut self.databus),
                    0x14 => self.cpu.x14(&mut self.databus),
                    0x15 => self.cpu.x15(&mut self.databus),
                    0x16 => self.cpu.x16(&mut self.databus),
                    0x17 => self.cpu.x17(&mut self.databus),
                    0x18 => self.cpu.x18(&mut self.databus),
                    0x19 => self.cpu.x19(&mut self.databus),
                    0x1A => self.cpu.x1A(&mut self.databus),
                    0x1B => self.cpu.x1B(&mut self.databus),
                    0x1C => self.cpu.x1C(&mut self.databus),
                    0x1D => self.cpu.x1D(&mut self.databus),
                    0x1E => self.cpu.x1E(&mut self.databus),
                    0x1F => self.cpu.x1F(&mut self.databus),
                    0x20 => self.cpu.x20(&mut self.databus),
                    0x21 => self.cpu.x21(&mut self.databus),
                    0x22 => self.cpu.x22(&mut self.databus),
                    0x23 => self.cpu.x23(&mut self.databus),
                    0x24 => self.cpu.x24(&mut self.databus),
                    0x25 => self.cpu.x25(&mut self.databus),
                    0x27 => self.cpu.x27(),
                    0x28 => self.cpu.x28(&mut self.databus),
                    0x29 => self.cpu.x29(&mut self.databus),
                    0x2A => self.cpu.x2A(&mut self.databus),
                    0x2B => self.cpu.x2B(&mut self.databus),
                    0x2C => self.cpu.x2C(&mut self.databus),
                    0x2D => self.cpu.x2D(&mut self.databus),
                    0x2F => self.cpu.x2F(),
                    0x30 => self.cpu.x30(&mut self.databus),
                    0x31 => self.cpu.x31(&mut self.databus),
                    0x32 => self.cpu.x32(&mut self.databus),
                    0x33 => self.cpu.x33(&mut self.databus),
                    0x34 => self.cpu.x34(&mut self.databus),
                    0x35 => self.cpu.x35(&mut self.databus),
                    0x37 => self.cpu.x37(),
                    0x38 => self.cpu.x38(&mut self.databus),
                    0x39 => self.cpu.x39(&mut self.databus),
                    0x3A => self.cpu.x3A(&mut self.databus),
                    0x3B => self.cpu.x3B(&mut self.databus),
                    0x3C => self.cpu.x3C(&mut self.databus),
                    0x3D => self.cpu.x3D(&mut self.databus),
                    0x3F => self.cpu.x3F(),
                    0x40 => self.cpu.x40(),
                    0x41 => self.cpu.x41(),
                    0x42 => self.cpu.x42(),
                    0x43 => self.cpu.x43(),
                    0x44 => self.cpu.x44(),
                    0x45 => self.cpu.x45(),
                    0x46 => self.cpu.x46(),
                    0x47 => self.cpu.x47(),
                    0x48 => self.cpu.x48(),
                    0x49 => self.cpu.x49(),
                    0x4A => self.cpu.x4A(),
                    0x4B => self.cpu.x4B(),
                    0x4C => self.cpu.x4C(),
                    0x4D => self.cpu.x4D(),
                    0x4E => self.cpu.x4E(),
                    0x4F => self.cpu.x4F(),
                    0x50 => self.cpu.x50(&mut self.databus),
                    0x51 => self.cpu.x51(&mut self.databus),
                    0x52 => self.cpu.x52(&mut self.databus),
                    0x53 => self.cpu.x53(&mut self.databus),
                    0x54 => self.cpu.x54(&mut self.databus),
                    0x55 => self.cpu.x55(&mut self.databus),
                    0x56 => self.cpu.x56(&mut self.databus),
                    0x57 => self.cpu.x57(&mut self.databus),
                    0x58 => self.cpu.x58(&mut self.databus),
                    0x59 => self.cpu.x59(&mut self.databus),
                    0x5A => self.cpu.x5A(&mut self.databus),
                    0x5B => self.cpu.x5B(&mut self.databus),
                    0x5C => self.cpu.x5C(&mut self.databus),
                    0x5D => self.cpu.x5D(&mut self.databus),
                    0x5E => self.cpu.x5E(&mut self.databus),
                    0x5F => self.cpu.x5F(&mut self.databus),
                    0x60 => self.cpu.x60(&mut self.databus),
                    0x61 => self.cpu.x61(&mut self.databus),
                    0x62 => self.cpu.x62(&mut self.databus),
                    0x68 => self.cpu.x68(&mut self.databus),
                    0x69 => self.cpu.x69(&mut self.databus),
                    0x6A => self.cpu.x6A(&mut self.databus),
                    0x6B => self.cpu.x6B(&mut self.databus),
                    0x6C => self.cpu.x6C(&mut self.databus, &mut loopcount),
                    0x6D => self.cpu.x6D(&mut self.databus, &mut loopcount),
                    0x6E => self.cpu.x6E(&mut self.databus, &mut loopcount),
                    0x6F => self.cpu.x6F(&mut self.databus, &mut loopcount),
                    0x70 => self.cpu.x70(&mut self.databus),
                    0x71 => self.cpu.x71(&mut self.databus),
                    0x72 => self.cpu.x72(&mut self.databus),
                    0x73 => self.cpu.x73(&mut self.databus),
                    0x74 => self.cpu.x74(&mut self.databus),
                    0x75 => self.cpu.x75(&mut self.databus),
                    0x76 => self.cpu.x76(&mut self.databus),
                    0x77 => self.cpu.x77(&mut self.databus),
                    0x78 => self.cpu.x78(&mut self.databus),
                    0x79 => self.cpu.x79(&mut self.databus),
                    0x7A => self.cpu.x7A(&mut self.databus),
                    0x7B => self.cpu.x7B(&mut self.databus),
                    0x7C => self.cpu.x7C(&mut self.databus),
                    0x7D => self.cpu.x7D(&mut self.databus),
                    0x7E => self.cpu.x7E(&mut self.databus),
                    0x7F => self.cpu.x7F(&mut self.databus),
                    0x80 | 0x82 => self.cpu.x8082(&mut self.databus),
                    0x81 => self.cpu.x81(&mut self.databus),
                    0x83 => self.cpu.x83(&mut self.databus),
                    0x84 => self.cpu.x84(&mut self.databus),
                    0x85 => self.cpu.x85(&mut self.databus),
                    0x86 => self.cpu.x86(&mut self.databus),
                    0x87 => self.cpu.x87(&mut self.databus),
                    0x88 => self.cpu.x88(&mut self.databus),
                    0x89 => self.cpu.x89(&mut self.databus),
                    0x8A => self.cpu.x8A(&mut self.databus),
                    0x8B => self.cpu.x8B(&mut self.databus),
                    0x8C => self.cpu.x8C(&mut self.databus),
                    0x8D => self.cpu.x8D(&mut self.databus),
                    0x8E => self.cpu.x8E(&mut self.databus),
                    0x8F => self.cpu.x8F(&mut self.databus),
                    0x90 => self.cpu.x90(),
                    0x91 => self.cpu.x91(),
                    0x92 => self.cpu.x92(),
                    0x93 => self.cpu.x93(),
                    0x94 => self.cpu.x94(),
                    0x95 => self.cpu.x95(),
                    0x96 => self.cpu.x96(),
                    0x97 => self.cpu.x97(),
                    0x98 => self.cpu.x98(),
                    0x99 => self.cpu.x99(),
                    0x9A => self.cpu.x9A(&mut self.databus),
                    0x9B => self.cpu.x9B(),
                    0x9C => self.cpu.x9C(&mut self.databus),
                    0x9D => self.cpu.x9D(&mut self.databus),
                    0x9E => self.cpu.x9E(),
                    0x9F => self.cpu.x9F(),
                    0xA0 => self.cpu.xA0(&mut self.databus),
                    0xA1 => self.cpu.xA1(&mut self.databus),
                    0xA2 => self.cpu.xA2(&mut self.databus),
                    0xA3 => self.cpu.xA3(&mut self.databus),
                    0xA4 => self.cpu.xA4(&mut self.databus, &mut loopcount),
                    0xA5 => self.cpu.xA5(&mut self.databus, &mut loopcount),
                    0xA6 => self.cpu.xA6(&mut self.databus, &mut loopcount),
                    0xA7 => self.cpu.xA7(&mut self.databus, &mut loopcount),
                    0xA8 => self.cpu.xA8(&mut self.databus),
                    0xA9 => self.cpu.xA9(&mut self.databus),
                    0xAA => self.cpu.xAA(&mut self.databus, &mut loopcount),
                    0xAB => self.cpu.xAB(&mut self.databus, &mut loopcount),
                    0xAC => self.cpu.xAC(&mut self.databus, &mut loopcount),
                    0xAD => self.cpu.xAD(&mut self.databus, &mut loopcount),
                    0xAE => self.cpu.xAE(&mut self.databus, &mut loopcount),
                    0xAF => self.cpu.xAF(&mut self.databus, &mut loopcount),
                    0xB0 => self.cpu.xB0(&mut self.databus),
                    0xB1 => self.cpu.xB1(&mut self.databus),
                    0xB2 => self.cpu.xB2(&mut self.databus),
                    0xB3 => self.cpu.xB3(&mut self.databus),
                    0xB4 => self.cpu.xB4(&mut self.databus),
                    0xB5 => self.cpu.xB5(&mut self.databus),
                    0xB6 => self.cpu.xB6(&mut self.databus),
                    0xB7 => self.cpu.xB7(&mut self.databus),
                    0xB8 => self.cpu.xB8(&mut self.databus),
                    0xB9 => self.cpu.xB9(&mut self.databus),
                    0xBA => self.cpu.xBA(&mut self.databus),
                    0xBB => self.cpu.xBB(&mut self.databus),
                    0xBC => self.cpu.xBC(&mut self.databus),
                    0xBD => self.cpu.xBD(&mut self.databus),
                    0xBE => self.cpu.xBE(&mut self.databus),
                    0xBF => self.cpu.xBF(&mut self.databus),
                    0xC0 => self.cpu.xC0(&mut self.databus),
                    0xC1 => self.cpu.xC1(&mut self.databus),
                    0xC2 => self.cpu.xC2(&mut self.databus),
                    0xC3 => self.cpu.xC3(&mut self.databus),
                    0xC4 => self.cpu.xC4(&mut self.databus),
                    0xC5 => self.cpu.xC5(&mut self.databus),
                    0xC6 => self.cpu.xC6(&mut self.databus),
                    0xC7 => self.cpu.xC7(&mut self.databus),
                    0xC8 => self.cpu.xC8(&mut self.databus),
                    0xC9 => self.cpu.xC9(&mut self.databus),
                    0xCA => self.cpu.xCA(&mut self.databus),
                    0xCB => self.cpu.xCB(&mut self.databus),
                    0xCC => self.cpu.xCC(&mut self.databus),
                    0xCD => self.cpu.xCD(&mut self.databus),
                    0xCE => self.cpu.xCE(&mut self.databus),
                    0xCF => self.cpu.xCF(&mut self.databus),
                    0xD0 => self.cpu.xD0(&mut self.databus),
                    0xD1 => self.cpu.xD1(&mut self.databus),
                    0xD2 => self.cpu.xD2(&mut self.databus),
                    0xD3 => self.cpu.xD3(&mut self.databus),
                    0xD4 => self.cpu.xD4(&mut self.databus),
                    0xD5 => self.cpu.xD5(&mut self.databus),
                    0xD6 => self.cpu.xD6(),
                    0xD7 => self.cpu.xD7(&mut self.databus),
                    0xD8 | 0xD9 | 0xDA | 0xDB | 0xDC | 0xDE | 0xDD | 0xDF => {
                        self.cpu.xD8_DF(&mut self.databus)
                    }
                    0xE0 => self.cpu.xE0(&mut self.databus),
                    0xE1 => self.cpu.xE1(&mut self.databus),
                    0xE2 => self.cpu.xE2(&mut self.databus),
                    0xE3 => self.cpu.xE3(&mut self.databus),
                    0xE4 => self.cpu.xE4(&mut self.databus),
                    0xE5 => self.cpu.xE5(&mut self.databus),
                    0xE6 => self.cpu.xE6(&mut self.databus),
                    0xE7 => self.cpu.xE7(&mut self.databus),
                    0xE8 => self.cpu.xE8(&mut self.databus),
                    0xE9 => self.cpu.xE9(&mut self.databus),
                    0xEA => self.cpu.xEA(&mut self.databus),
                    0xEB => self.cpu.xEB(&mut self.databus),
                    0xEC => self.cpu.xEC(&mut self.databus),
                    0xED => self.cpu.xED(&mut self.databus),
                    0xEE => self.cpu.xEE(&mut self.databus),
                    0xEF => self.cpu.xEF(&mut self.databus),
                    0xF0 => self.cpu.xF0(),
                    0xF4 => self.cpu.xF4(),
                    0xF5 => self.cpu.xF5(),
                    0xF6 => self.cpu.xF6(&mut self.databus),
                    0xF7 => self.cpu.xF7(&mut self.databus),
                    0xF8 => self.cpu.xF8(),
                    0xF9 => self.cpu.xF9(),
                    0xFA => self.cpu.xFA(),
                    0xFB => self.cpu.xFB(),
                    0xFC => self.cpu.xFC(),
                    0xFD => self.cpu.xFD(),
                    0xFE => self.cpu.xFE(&mut self.databus),
                    0xFF => self.cpu.xFF(&mut self.databus),
                    _ => {
                        self.cpu.intcall(&mut self.databus, 6); /* trip invalid opcode exception. this occurs on the 80186+, 8086/8088 CPUs treat them as NOPs. */
                        /* technically they aren't exactly like NOPs in most cases, but for our pursoses, that's accurate enough. */
                        #[cfg(debug_assertions)]
                        if LOGGING_ENABLED.load(Ordering::Relaxed) {
                            log::warn!(
                                "Invalid opcode {:02X}h exception at {:04X}:{:04X}",
                                opcode,
                                self.cpu.segregs(regcs),
                                self.cpu.firstip()
                            );
                        }
                    }
                }
            }
            #[cfg(debug_assertions)]
            if LOGGING_ENABLED.load(Ordering::Relaxed) {
                self.log_machine_state(opcode, docontinue, false);
            }

            self.databus.update_timing(self.cpu.cycles());
            loopcount += 1;
        }
    }

    fn tick_machine(&mut self, callees: Vec<TimerCalleeId>) {
        if callees.is_empty() {
            return;
        }
        for callee in callees {
            let req = match callee {
                TimerCalleeId::Blaster => {
                    let res = self.databus.blaster_tick();
                    if res.do_irq {
                        let irq = self.databus.blaster_irq();
                        self.databus.pic8259_doirq(irq);
                    }
                    if res.needs_memory_fill {
                        let dmachan = self.databus.blaster_dmachan();
                        let addr = self.databus.i8237_next_write_address(dmachan); //silence
                        self.databus.write8(addr, res.write_value);
                    }
                    if res.needs_sample_fill {
                        let dmachan = self.databus.blaster_dmachan();
                        let addr = self.databus.i8237_next_read_address(dmachan);
                        let mut sample = self.databus.read8(addr) as i16;
                        sample -= 128;
                        sample *= 256;
                        self.databus.set_blaster_sample(sample);
                    }
                    res.timer_request
                }
                TimerCalleeId::I8253 => {
                    let res = self.databus.pit8253_tick();
                    if let Some(gate) = res.speaker_gate {
                        self.databus
                            .set_pcspeaker_gate_state(gate, res.speaker_value);
                    }
                    if let Some(irq) = res.i8259_irq {
                        self.databus.pic8259_doirq(irq);
                    }
                    None
                }
                TimerCalleeId::I8255 => {
                    self.databus.i8255_tick();
                    None
                }
                TimerCalleeId::PCSpeaker => {
                    self.databus.pcspeaker_tick();
                    None
                }
                TimerCalleeId::Mouse => {
                    let res = self.databus.mouse_tick();
                    if let Some(idx) = res.rxdata_uart_index {
                        if let Some(i8259_irq) = self.databus.uart_rxdata(idx, res.rxdata_value) {
                            self.databus.pic8259_doirq(i8259_irq);
                        }
                    }
                    None
                }
                TimerCalleeId::VgaBlink => {
                    self.databus.vga_blink_callback();
                    None
                }
                TimerCalleeId::VgaDraw => {
                    self.databus.vga_draw_callback();
                    None
                }
                TimerCalleeId::VgaHBlink => self.databus.vga_hblank_callback(),
                TimerCalleeId::VgaHBlinkEnd => self.databus.vga_hblank_end_callback(),
                _ => None,
            };
            if let Some(req) = req {
                if req.enabled {
                    self.databus.timing_timer_enable(req.id);
                } else {
                    self.databus.timing_timer_disable(req.id);
                }
            }
        }
    }

    #[allow(unused)]
    fn update_sample_timing(&mut self, sdl_audio: *mut SdlAudio) {
        SdlAudio::update_sample_timing(sdl_audio);
    }

    fn check_interruption(&mut self) -> bool {
        /* get next interrupt from the i8259, if any */
        if !self.cpu.trap_toggle()
            && (self.cpu.ifl() != 0
                && (self.databus.pic8259_irr() & !self.databus.pic8259_imr()) != 0)
        {
            self.cpu.set_hltstate(false);
            let nextintr = self.databus.pic8259_nextintr();
            self.cpu.intcall(&mut self.databus, nextintr);
            return true;
        }
        false
    }
}

#[cfg(debug_assertions)]
impl Machine {
    fn cpu_set_state(&mut self, opcode: u8) {
        self.state.cpu_state.opcode = opcode;
        self.state.cpu_state.a_reg.word = self.cpu.register16(regax);
        self.state.cpu_state.c_reg.word = self.cpu.register16(regcx);
        self.state.cpu_state.d_reg.word = self.cpu.register16(regdx);
        self.state.cpu_state.b_reg.word = self.cpu.register16(regbx);
        self.state.cpu_state.code_seg = self.cpu.segregs(regcs);
        self.state.cpu_state.data_seg = self.cpu.segregs(regds);
        self.state.cpu_state.stack_seg = self.cpu.segregs(regss);
        self.state.cpu_state.extra_seg = self.cpu.segregs(reges);
        self.state.cpu_state.stack_ptr = self.cpu.register16(regsp);
        self.state.cpu_state.base_ptr = self.cpu.register16(regbp);
        self.state.cpu_state.src_idx = self.cpu.register16(regsi);
        self.state.cpu_state.dst_idx = self.cpu.register16(regdi);
        self.state.cpu_state.inst_ptr = self.cpu.ip();
        self.state.cpu_state.flags.bits = self.cpu.build_flags_word();
        let sp = self.state.cpu_state.stack_ptr as u32;
        let addr = ((self.state.cpu_state.stack_seg as u32) << 4) | sp;
        let size = (0x10000u32 - sp).min(16);
        for i in 0u32..16 {
            self.state.cpu_state.stack[i as usize] = if i < size {
                self.databus.read8(addr + i)
            } else {
                0
            };
        }
        self.state.cpu_state.post_code = self.databus.post_code();
        self.state.cpu_state.mod_reg_rm = self.cpu.mod_reg_rm();
    }

    fn log_machine_state(&mut self, opcode: u8, docontinue: bool, is_pre: bool) {
        if is_pre {
            self.state.cpu_state.prefix = if docontinue { 0 } else { opcode };
            return;
        }
        self.cpu_set_state(opcode);
        if self.state.has_pic_state {
            self.databus.set_pic_state(&mut self.state.pic_state);
        }
        if LOGFILE_OUTPUT_ENABLED.load(Ordering::Relaxed) {
            unsafe { ms_write_prototype_log(&mut self.state) };
        }
    }
}

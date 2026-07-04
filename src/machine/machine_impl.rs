#[cfg(debug_assertions)]
use std::sync::atomic::Ordering;

use super::{
    _Machine, BootDrive, Machine, Timing,
    cpu::{regax, regbp, regbx, regcs, regcx, regdi, regds, regdx, reges, regsi, regsp, regss},
};
use crate::sdlaudio::SdlAudio;
use crate::types::TimerCalleeId;
use anyhow::Result;

#[cfg(debug_assertions)]
use crate::{LOGFILE_OUTPUT_ENABLED, LOGGING_ENABLED, cpu_logger::ms_write_prototype_log};

impl Machine {
    pub fn timing_clone(&mut self) -> Timing {
        self.0.lock().unwrap().databus.timing()
    }

    pub fn insert_disk(&mut self, drivenum: usize, filename: &str) -> Result<()> {
        let mut ref_mut = self.0.lock().unwrap();
        let res = ref_mut.databus.bios_disk_insert(drivenum, filename)?;
        if let Some((addr, cnt)) = res {
            ref_mut.databus.write8(addr, cnt);
        }
        Ok(())
    }
}

impl _Machine {
    pub fn check_interruption(&mut self) {
        /* get next interrupt from the i8259, if any */
        if !self.cpu.trap_toggle()
            && (self.cpu.ifl() != 0
                && (self.databus.pic8259_irr() & !self.databus.pic8259_imr()) != 0)
        {
            self.cpu.set_hltstate(false);
            let nextintr = self.databus.pic8259_nextintr();
            self.cpu.intcall(&mut self.databus, nextintr);
        }
    }

    pub fn execute_cpu(&mut self) {
        let execloops = self.instructionsperloop();
        let mut loopcount: u32 = 0;
        while loopcount < execloops {
            if self.cpu.trap_toggle() {
                self.cpu.intcall(&mut self.databus, 1);
            }
            self.cpu.set_trap_toggle(self.cpu.tf() != 0);
            if self.cpu.hltstate() {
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
                    .read_seg8(self.cpu.segregs(regcs), self.cpu.ip());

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
                    0x6 => self.cpu.push(&mut self.databus, self.cpu.segregs(reges)), /* 06 PUSH self.segregs[reges] */
                    0x7 => {
                        /* 07 POP self.segregs[reges] */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_segregs(reges, v)
                    }
                    0x8 => self.cpu.x08(&mut self.databus),
                    0x9 => self.cpu.x09(&mut self.databus),
                    0xA => self.cpu.x0A(&mut self.databus),
                    0xB => self.cpu.x0B(&mut self.databus),
                    0xC => self.cpu.x0C(&mut self.databus),
                    0xD => self.cpu.x0D(&mut self.databus),
                    0xE => self
                        .cpu
                        .push(&mut &mut self.databus, self.cpu.segregs(regcs)), /* 0E PUSH self.segregs[regcs] */
                    0x10 => self.cpu.x10(&mut self.databus),
                    0x11 => self.cpu.x11(&mut self.databus),
                    0x12 => self.cpu.x12(&mut self.databus),
                    0x13 => self.cpu.x13(&mut self.databus),
                    0x14 => self.cpu.x14(&mut self.databus),
                    0x15 => self.cpu.x15(&mut self.databus),
                    0x16 => self.cpu.push(&mut self.databus, self.cpu.segregs(regss)), /* 16 PUSH self.segregs[regss] */
                    0x17 => {
                        /* 17 POP self.segregs[regss] */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_segregs(regss, v)
                    }
                    0x18 => self.cpu.x18(&mut self.databus),
                    0x19 => self.cpu.x19(&mut self.databus),
                    0x1A => self.cpu.x1A(&mut self.databus),
                    0x1B => self.cpu.x1B(&mut self.databus),
                    0x1C => self.cpu.x1C(&mut self.databus),
                    0x1D => self.cpu.x1D(&mut self.databus),
                    0x1E => self.cpu.push(&mut self.databus, self.cpu.segregs(regds)), /* 1E PUSH self.segregs[regds] */
                    0x1F => {
                        /* 1F POP self.segregs[regds] */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_segregs(regds, v)
                    }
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
                    0x50 => self.cpu.push(&mut self.databus, self.cpu.register16(regax)), /* 50 PUSH eAX */
                    0x51 => self.cpu.push(&mut self.databus, self.cpu.register16(regcx)), /* 51 PUSH eCX */
                    0x52 => self.cpu.push(&mut self.databus, self.cpu.register16(regdx)), /* 52 PUSH eDX */
                    0x53 => self.cpu.push(&mut self.databus, self.cpu.register16(regbx)), /* 53 PUSH eBX */
                    0x54 => self
                        .cpu
                        .push(&mut self.databus, self.cpu.register16(regsp) - 2), /* 54 PUSH eSP */
                    0x55 => self.cpu.push(&mut self.databus, self.cpu.register16(regbp)), /* 55 PUSH eBP */
                    0x56 => self.cpu.push(&mut self.databus, self.cpu.register16(regsi)), /* 56 PUSH eSI */
                    0x57 => self.cpu.push(&mut self.databus, self.cpu.register16(regdi)), /* 57 PUSH eDI */
                    0x58 => {
                        /* 58 POP eAX */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regax, v);
                    }
                    0x59 => {
                        /* 59 POP eCX */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regcx, v)
                    }
                    0x5A => {
                        /* 5A POP eDX */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regdx, v)
                    }
                    0x5B => {
                        /* 5B POP eBX */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regbx, v)
                    }
                    0x5C => {
                        /* 5C POP eSP */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regsp, v)
                    }
                    0x5D => {
                        /* 5D POP eBP */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regbp, v)
                    }
                    0x5E => {
                        /* 5E POP eSI */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regsi, v)
                    }
                    0x5F => {
                        /* 5F POP eDI */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_register16(regdi, v)
                    }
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
                    0x81 | 0x83 => self.cpu.x8183(&mut self.databus),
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
                    0x90 => { /* 90 NOP */ }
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
                    0x9B => { /* 9B WAIT */ }
                    0x9C => self
                        .cpu
                        .push(&mut self.databus, self.cpu.build_flags_word()), /* 9C PUSHF */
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
                    0xC3 => {
                        /* C3 RET */
                        let v = self.cpu.pop(&mut self.databus);
                        self.cpu.set_ip(v);
                    }
                    0xC4 => self.cpu.xC4(&mut self.databus),
                    0xC5 => self.cpu.xC5(&mut self.databus),
                    0xC6 => self.cpu.xC6(&mut self.databus),
                    0xC7 => self.cpu.xC7(&mut self.databus),
                    0xC8 => self.cpu.xC8(&mut self.databus),
                    0xC9 => self.cpu.xC9(&mut self.databus),
                    0xCA => self.cpu.xCA(&mut self.databus),
                    0xCB => self.cpu.xCB(&mut self.databus),
                    0xCC => self.cpu.intcall(&mut self.databus, 3), /* INT 3 */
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
                        /* escape to x87 FPU (unsupported) */
                        self.cpu.modregrm(&mut self.databus);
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
                    0xF0 => { /* LOCK */ }
                    0xF4 => self.cpu.set_hltstate(true), /* HLT */
                    0xF5 => self.cpu.set_cf(if self.cpu.cf() == 0 { 1 } else { 0 }), /* CMC */
                    0xF6 => self.cpu.xF6(&mut self.databus),
                    0xF7 => self.cpu.xF7(&mut self.databus),
                    0xF8 => self.cpu.set_cf(0),  /* CLC */
                    0xF9 => self.cpu.set_cf(1),  /* STC */
                    0xFA => self.cpu.set_ifl(0), /* CLI */
                    0xFB => self.cpu.set_ifl(1), /* STI */
                    0xFC => self.cpu.set_df(0),  /* CLD */
                    0xFD => self.cpu.set_df(1),  /* STD */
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

            loopcount += 1;
        }
    }

    pub fn tick_machine(&mut self, callees: Vec<TimerCalleeId>) {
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
                        let addr = self.databus.i8237_next_address_w(dmachan); //silence
                        self.databus.write8(addr, res.write_value);
                    }
                    if res.needs_sample_fill {
                        let dmachan = self.databus.blaster_dmachan();
                        let addr = self.databus.i8237_next_address_r(dmachan);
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
                            .set_pcspeaker_gatestate(gate, res.speaker_value);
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
                    self.databus.vga_blinkCallback();
                    None
                }
                TimerCalleeId::VgaDraw => {
                    self.databus.vga_drawCallback();
                    None
                }
                TimerCalleeId::VgaHBlink => self.databus.vga_hblankCallback(),
                TimerCalleeId::VgaHBlinkEnd => self.databus.vga_hblankEndCallback(),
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
                    self.databus.timing_timer_enable(req.id);
                } else {
                    self.databus.timing_timer_disable(req.id);
                }
            }
        }
    }

    pub fn update_sample_timing(&mut self, sdl_audio: *mut SdlAudio) {
        SdlAudio::updateSampleTiming(sdl_audio);
    }

    pub fn do_irq_i8259(&mut self, val: u8) {
        self.databus.pic8259_doirq(val);
    }

    pub fn speed(&mut self) -> f64 {
        self.config.get().unwrap().speed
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

    pub fn set_baudrate(&mut self, rate: u32) {
        self.databus.set_baudrate(rate);
    }

    pub fn set_bootdrive(&mut self, drive: BootDrive) {
        self.databus.set_bios_disk_boot_drive(drive);
    }

    pub fn set_scancode(&mut self, code: u8) {
        self.databus.set_scancode(code);
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.spd_ctrl.set_showMIPS(b);
    }

    fn instructionsperloop(&mut self) -> u32 {
        self.spd_ctrl.instructionsperloop()
    }
}

#[cfg(debug_assertions)]
impl _Machine {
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

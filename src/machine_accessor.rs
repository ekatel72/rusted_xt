use crate::cpu::{Cpu, regah, regal, regbl, regbx, regch, regcl, regcs, regdh, regdl, reges};
use crate::machine::*;
use crate::types::TimerCalleeId;
use crate::{
    modules::{
        audio::sdlaudio::SdlAudio,
        disk::biosdisk::{BootDrive, SECTOR_SIZE},
    },
    timing::Timing,
};
use anyhow::Result;

impl Machine {
    pub fn timing_clone(&mut self) -> Timing {
        self.0.lock().unwrap().timing.clone()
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
        self.scancode
    }

    pub fn read_memmap(&mut self, addr32: u32) -> u8 {
        if let Ok((value, is_vram)) = self.cpu.memmap_read(addr32) {
            if is_vram {
                return self.vga.readmemory(addr32);
            }
            return value;
        }
        0xFF
    }

    pub fn write_memmap(&mut self, addr32: u32, value: u8) {
        if let Ok(is_vram) = self.cpu.memmap_write(addr32, value) {
            if is_vram {
                self.vga.writememory(addr32 as u32, value);
            }
        }
    }

    pub fn int13h(&mut self, intnum: u8) {
        if intnum != 0x13 {
            return;
        }
        let mut curdisk: u8;

        curdisk = self.cpu.register8(regdl);
        if (curdisk & 0x80) != 0 {
            curdisk = curdisk - 126;
        }
        if curdisk > 3 {
            self.cpu.set_cf(1);
            self.cpu.set_register8(regah, 1);
            return;
        }

        match self.cpu.register8(regah) {
            0 => {
                //reset disk system
                self.cpu.set_register8(regah, 0);
                self.cpu.set_cf(0); //useless function in an emulator. say success and return.
            }
            1 => {
                //return last status
                self.cpu.set_register8(regah, self.bios_disk.lastah());
                self.cpu.set_cf(self.bios_disk.lastcf());
                return;
            }
            2 => {
                //read sector(s) into memory
                let inserted = self.bios_disk.inserted(curdisk as usize);
                if inserted {
                    let cyl = (self.cpu.register8(regch) as u16)
                        + ((self.cpu.register8(regcl) as u16) / 64) * 256;
                    let sect = (self.cpu.register8(regcl) as u16) & 63;
                    let head = self.cpu.register8(regdh) as u16;
                    let sectcount = self.cpu.register8(regal) as u16;

                    if let Ok((data, start_addr, cur_sect)) = self.bios_disk.read(
                        curdisk,
                        self.cpu.segregs(reges),
                        self.cpu.register16(regbx),
                        cyl,
                        sect,
                        head,
                        sectcount,
                    ) {
                        for (addr, val) in (start_addr..).zip(data) {
                            self.write_memmap(addr, val);
                        }
                        self.cpu.set_register8(regal, cur_sect as u8);
                    }
                    self.cpu.set_cf(0);
                    self.cpu.set_register8(regah, 0);
                } else {
                    self.cpu.set_cf(1);
                    self.cpu.set_register8(regah, 1);
                }
            }
            3 => {
                //write sector(s) from memory
                let inserted = self.bios_disk.inserted(curdisk as usize);
                if inserted {
                    let cyl = (self.cpu.register8(regch) as u16)
                        + ((self.cpu.register8(regcl) as u16) / 64) * 256;

                    let sect = (self.cpu.register8(regcl) as u16) & 63;
                    let head = self.cpu.register8(regdh) as u16;
                    let sectcount = self.cpu.register8(regal) as u16;

                    let dstseg = self.cpu.register16(regbx) as u32;
                    let dstoff = cyl as u32;
                    let mut dst_addr = (dstseg << 4) + dstoff;
                    let mut data: Vec<u8> = Vec::new();
                    for _ in 0..sectcount {
                        let mut buf = vec![0u8; SECTOR_SIZE as usize];
                        for i in 0..SECTOR_SIZE as usize {
                            buf[i] = self.read_memmap(dst_addr);
                            dst_addr += 1;
                        }
                        data.append(&mut buf);
                    }
                    if let Ok(_) = self.bios_disk.write(data, curdisk, cyl, sect, head) {
                        self.cpu.set_register8(regal, sectcount as u8);
                    }
                    self.cpu.set_cf(0);
                    self.cpu.set_register8(regah, 0);
                } else {
                    self.cpu.set_cf(1);
                    self.cpu.set_register8(regah, 1);
                }
            }
            4 | 5 => {
                //format track
                self.cpu.set_cf(0);
                self.cpu.set_register8(regah, 0);
            }
            8 => {
                //get drive parameters
                let disk = self.bios_disk.disk_ref(curdisk as usize);
                if disk.inserted {
                    self.cpu.set_cf(0);
                    self.cpu.set_register8(regah, 0);
                    self.cpu.set_register8(regch, (disk.cyls - 1) as u8);
                    self.cpu.set_register8(regcl, (disk.sects & 63) as u8);
                    let v = self.cpu.register8(regcl) as u8 + ((disk.cyls / 256) * 64) as u8;
                    self.cpu.set_register8(regcl, v);
                    self.cpu.set_register8(regdh, (disk.heads - 1) as u8);
                    if curdisk < 2 {
                        self.cpu.set_register8(regbl, 4);
                        self.cpu.set_register8(regdl, 2);
                    } else {
                        self.cpu.set_register8(regdl, self.bios_disk.num_hdds());
                    }
                } else {
                    self.cpu.set_cf(1);
                    self.cpu.set_register8(regah, 0xAA);
                }
            }
            _ => {
                self.cpu.set_cf(1);
            }
        }

        self.bios_disk.set_lastah(self.cpu.register8(regah));
        self.bios_disk.set_lastcf(self.cpu.cf());

        if (self.cpu.register8(regdl) & 0x80) != 0 {
            let ah = self.cpu.register8(regah);
            self.write_memmap(0x474, ah);
        }
    }

    pub fn int19h(&mut self, intnum: u8) {
        if intnum != 0x19 {
            return;
        }
        let cnt = self.bios_disk.num_hdds();
        self.write_memmap(0x475, cnt);

        //put "STI" and then "JMP -1" code at bootloader location in case nothing gets read from disk
        self.write_memmap(0x07C00, 0xFB);
        self.write_memmap(0x07C01, 0xEB);
        self.write_memmap(0x07C02, 0xFE);
        self.cpu
            .set_register8(regdl, self.bios_disk.boot_drive() as u8);
        let cond = self.cpu.register8(regdl) & 0x80;
        let drive_num = if cond != 0 {
            self.cpu.register8(regdl) - 126
        } else {
            self.cpu.register8(regdl)
        };

        if let Ok((data, start_addr, cur_sect)) =
            self.bios_disk.read(drive_num, 0x0000, 0x7C00, 0, 1, 0, 1)
        {
            for (addr, val) in (start_addr..).zip(data) {
                self.write_memmap(addr, val);
            }
            self.cpu.set_register8(regal, cur_sect as u8);
            self.cpu.set_register8(regah, 0);
            self.cpu.set_cf(0);
        }
        self.cpu.set_segregs(regcs, 0x0000);
        self.cpu.set_ip(0x7C00);
    }

    pub fn cpu_ptr(&mut self) -> *mut Cpu {
        &mut self.cpu as *mut Cpu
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
        self.scancode = code;
    }

    pub fn set_showMIPS(&mut self, b: bool) {
        self.spd_ctrl.set_showMIPS(b);
    }

    pub fn set_speed(&mut self, value: f64) {
        self.speed = value;
    }
}

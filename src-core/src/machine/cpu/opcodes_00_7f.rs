#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use super::cpu_state::{
    regah, regal, regax, regbp, regbx, regcs, regcx, regdi, regds, regdx, reges, regsi, regsp,
    regss, Cpu,
};
use crate::machine::{
    cpu::{TimingType, CYCLES_80186},
    data_bus::DataBus,
};

impl Cpu {
    #[inline]
    pub fn x2E(&mut self) {
        /* segment self.segregs[regcs] */
        self.useseg = self.segregs[regcs];
        self.segoverride = true;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn x3E(&mut self) {
        /* segment self.segregs[regds] */
        self.useseg = self.segregs[regds];
        self.segoverride = true;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn x26(&mut self) {
        /* segment self.segregs[reges] */
        self.useseg = self.segregs[reges];
        self.segoverride = true;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn x36(&mut self) {
        /* segment self.segregs[regss] */
        self.useseg = self.segregs[regss];
        self.segoverride = true;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn xF3(&mut self) {
        /* REP/REPE/REPZ */
        self.reptype = 1;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn xF2(&mut self) {
        /* REPNE/REPNZ */
        self.reptype = 2;
        self.add_cycles(CYCLES_80186[TimingType::Override as usize]);
    }
    #[inline]
    pub fn x00(&mut self, databus: &mut DataBus) {
        /* 00 ADD Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_add8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x01(&mut self, databus: &mut DataBus) {
        /* 01 ADD Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_add16();
        self.writerm16(databus, self.rm, self.res16 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x02(&mut self, databus: &mut DataBus) {
        /* 02 ADD Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_add8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x03(&mut self, databus: &mut DataBus) {
        /* 03 ADD Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_add16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x04(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 04 ADD self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_add8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x05(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 05 ADD self.regs.wordregs[regax] Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_add16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    #[inline]
    pub fn x06(&mut self, databus: &mut DataBus) {
        /* 06 PUSH self.segregs[reges] */
        self.push(databus, self.segregs[reges]);
        self.add_cycles(CYCLES_80186[TimingType::PushSeg as usize]);
    }
    #[inline]
    pub fn x07(&mut self, databus: &mut DataBus) {
        /* 07 POP self.segregs[reges] */
        let v = self.pop(databus);
        self.segregs[reges] = v;
        self.add_cycles(CYCLES_80186[TimingType::PopSeg as usize]);
    }
    #[inline]
    pub fn x08(&mut self, databus: &mut DataBus) {
        /* 08 OR Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_or8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x09(&mut self, databus: &mut DataBus) {
        /* 09 OR Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_or16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x0A(&mut self, databus: &mut DataBus) {
        /* 0A OR Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_or8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x0B(&mut self, databus: &mut DataBus) {
        /* 0B OR Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_or16();
        if self.oper1 == 0xF802 && self.oper2 == 0xF802 {
            self.sf = 0; /* cheap hack to make Wolf 3D think we're a 286 so it plays */
        }
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x0C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 0C OR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_or8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x0D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 0D OR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_or16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    #[inline]
    pub fn x0E(&mut self, databus: &mut DataBus) {
        /* 0E PUSH self.segregs[regcs] */
        self.push(databus, self.segregs[regcs]);
        self.add_cycles(CYCLES_80186[TimingType::PushSeg as usize]);
    }
    #[inline]
    pub fn x10(&mut self, databus: &mut DataBus) {
        /* 10 ADC Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_adc8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x11(&mut self, databus: &mut DataBus) {
        /* 11 ADC Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_adc16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x12(&mut self, databus: &mut DataBus) {
        /* 12 ADC Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_adc8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x13(&mut self, databus: &mut DataBus) {
        /* 13 ADC Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_adc16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x14(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 14 ADC self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_adc8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x15(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 15 ADC eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_adc16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    #[inline]
    pub fn x16(&mut self, databus: &mut DataBus) {
        /* 16 PUSH self.segregs[regss] */
        self.push(databus, self.segregs[regss]);
        self.add_cycles(CYCLES_80186[TimingType::PushSeg as usize]);
    }
    #[inline]
    pub fn x17(&mut self, databus: &mut DataBus) {
        /* 17 POP self.segregs[regss] */
        let v = self.pop(databus);
        self.segregs[regss] = v;
        self.add_cycles(CYCLES_80186[TimingType::PopSeg as usize]);
    }
    #[inline]
    pub fn x18(&mut self, databus: &mut DataBus) {
        /* 18 SBB Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_sbb8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x19(&mut self, databus: &mut DataBus) {
        /* 19 SBB Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sbb16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x1A(&mut self, databus: &mut DataBus) {
        /* 1A SBB Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_sbb8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x1B(&mut self, databus: &mut DataBus) {
        /* 1B SBB Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_sbb16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x1C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 1C SBB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sbb8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x1D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 1D SBB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sbb16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    #[inline]
    pub fn x1E(&mut self, databus: &mut DataBus) {
        /* 1E PUSH self.segregs[regds] */
        self.push(databus, self.segregs[regds]);
        self.add_cycles(CYCLES_80186[TimingType::PushSeg as usize]);
    }
    #[inline]
    pub fn x1F(&mut self, databus: &mut DataBus) {
        /* 1F POP self.segregs[regds] */
        let v = self.pop(databus);
        self.segregs[regds] = v;
        self.add_cycles(CYCLES_80186[TimingType::PopSeg as usize]);
    }
    #[inline]
    pub fn x20(&mut self, databus: &mut DataBus) {
        /* 20 AND Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_and8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x21(&mut self, databus: &mut DataBus) {
        /* 21 AND Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_and16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x22(&mut self, databus: &mut DataBus) {
        /* 22 AND Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_and8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x23(&mut self, databus: &mut DataBus) {
        /* 23 AND Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_and16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x24(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 24 AND self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_and8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x25(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 25 AND eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_and16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    pub fn x27(&mut self) {
        unsafe {
            /* 27 DAA */
            let old_al: u8;
            old_al = self.regs.byteregs[regal];
            if ((self.regs.byteregs[regal] & 0x0F) > 9) || self.af != 0 {
                self.oper1 = self.regs.byteregs[regal] as u16 + 0x06;
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                if self.oper1 & 0xFF00 != 0 {
                    self.cf = 1;
                }
                if (self.oper1 & 0x000F) < ((old_al as u16) & 0x0F) {
                    self.af = 1;
                }
            }
            if ((self.regs.byteregs[regal] & 0xF0) > 0x90) || self.cf != 0 {
                self.oper1 = self.regs.byteregs[regal] as u16 + 0x60;
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                self.cf = if self.oper1 & 0xFF00 != 0 { 1 } else { 0 };
            }
            self.flag_szp8(self.regs.byteregs[regal]);
            self.add_cycles(CYCLES_80186[TimingType::Daa as usize]);
        }
    }
    #[inline]
    pub fn x28(&mut self, databus: &mut DataBus) {
        /* 28 SUB Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_sub8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x29(&mut self, databus: &mut DataBus) {
        /* 29 SUB Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sub16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x2A(&mut self, databus: &mut DataBus) {
        /* 2A SUB Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_sub8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x2B(&mut self, databus: &mut DataBus) {
        /* 2B SUB Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_sub16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x2C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 2C SUB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sub8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x2D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 2D SUB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sub16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    pub fn x2F(&mut self) {
        unsafe {
            /* 2F DAS */
            let old_al = self.regs.byteregs[regal];
            let old_cf = self.cf;
            if ((old_al & 0x0F) > 9) || self.af != 0 {
                self.cf = if old_cf != 0 || (old_al & 0x0F) < 6 {
                    1
                } else {
                    0
                };
                self.oper1 = (old_al as u16).wrapping_sub(0x06);
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                self.af = 1;
            } else {
                self.af = 0;
                self.cf = old_cf;
            }
            if old_al > 0x99 || old_cf != 0 {
                self.oper1 = (self.regs.byteregs[regal] as u16).wrapping_sub(0x60);
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                self.cf = 1;
            } else {
                self.cf = 0;
            }
            self.flag_szp8(self.regs.byteregs[regal]);
            self.add_cycles(CYCLES_80186[TimingType::Das as usize]);
        }
    }
    #[inline]
    pub fn x30(&mut self, databus: &mut DataBus) {
        /* 30 XOR Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_xor8();
        self.writerm8(databus, self.rm, self.res8);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluMr8 as usize],
        );
    }
    #[inline]
    pub fn x31(&mut self, databus: &mut DataBus) {
        /* 31 XOR Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_xor16();
        self.writerm16(databus, self.rm, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluMr16 as usize],
        );
    }
    #[inline]
    pub fn x32(&mut self, databus: &mut DataBus) {
        /* 32 XOR Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_xor8();
        self.set_reg8(self.reg, self.res8 as u16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x33(&mut self, databus: &mut DataBus) {
        /* 33 XOR Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_xor16();
        self.set_reg16(self.reg, self.res16);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x34(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 34 XOR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_xor8();
            self.regs.byteregs[regal] = self.res8;
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x35(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 35 XOR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_xor16();
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    pub fn x37(&mut self) {
        unsafe {
            /* 37 AAA ASCII */
            if ((self.regs.byteregs[regal] & 0xF) > 9) || (self.af != 0) {
                self.regs.wordregs[regax] = self.regs.wordregs[regax].wrapping_add(0x106);
                self.af = 1;
                self.cf = 1;
            } else {
                self.af = 0;
                self.cf = 0;
            }
            self.regs.byteregs[regal] = self.regs.byteregs[regal] & 0xF;
            self.flag_szp8(self.regs.byteregs[regal]);
            self.add_cycles(CYCLES_80186[TimingType::Aaa as usize]);
        }
    }
    #[inline]
    pub fn x38(&mut self, databus: &mut DataBus) {
        /* 38 CMP Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.flag_sub8(self.oper1b, self.oper2b);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x39(&mut self, databus: &mut DataBus) {
        /* 39 CMP Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.flag_sub16(self.oper1, self.oper2);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x3A(&mut self, databus: &mut DataBus) {
        /* 3A CMP Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.flag_sub8(self.oper1b, self.oper2b);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x3B(&mut self, databus: &mut DataBus) {
        /* 3B CMP Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.flag_sub16(self.oper1, self.oper2);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x3C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 3C CMP AL Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_sub8(self.oper1b, self.oper2b);
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn x3D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 3D CMP AX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_sub16(self.oper1, self.oper2);
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    pub fn x3F(&mut self) {
        unsafe {
            /* 3F AAS ASCII */
            if ((self.regs.byteregs[regal] & 0xF) > 9) || (self.af == 1) {
                self.regs.wordregs[regax] = self.regs.wordregs[regax].wrapping_sub(6);
                self.regs.byteregs[regah] = (self.regs.byteregs[regah]).wrapping_sub(1);
                self.af = 1;
                self.cf = 1;
            } else {
                self.af = 0;
                self.cf = 0;
            }
            self.regs.byteregs[regal] = self.regs.byteregs[regal] & 0xF;
            self.add_cycles(CYCLES_80186[TimingType::Aas as usize]);
        }
    }
    #[inline]
    pub fn x40(&mut self) {
        unsafe {
            /* 40 INC eAX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x41(&mut self) {
        unsafe {
            /* 41 INC eCX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regcx];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regcx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x42(&mut self) {
        unsafe {
            /* 42 INC eDX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regdx];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regdx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x43(&mut self) {
        unsafe {
            /* 43 INC eBX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regbx];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regbx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x44(&mut self) {
        unsafe {
            /* 44 INC eSP */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regsp];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regsp] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x45(&mut self) {
        unsafe {
            /* 45 INC eBP */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regbp];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regbp] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x46(&mut self) {
        unsafe {
            /* 46 INC eSI */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regsi];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regsi] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x47(&mut self) {
        unsafe {
            /* 47 INC eDI */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regdi];
            self.oper2 = 1;
            self.op_add16();
            self.cf = oldcf;
            self.regs.wordregs[regdi] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x48(&mut self) {
        unsafe {
            /* 48 DEC eAX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regax] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x49(&mut self) {
        unsafe {
            /* 49 DEC eCX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regcx];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regcx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4A(&mut self) {
        unsafe {
            /* 4A DEC eDX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regdx];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regdx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4B(&mut self) {
        unsafe {
            /* 4B DEC eBX */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regbx];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regbx] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4C(&mut self) {
        unsafe {
            /* 4C DEC eSP */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regsp];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regsp] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4D(&mut self) {
        unsafe {
            /* 4D DEC eBP */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regbp];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regbp] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4E(&mut self) {
        unsafe {
            /* 4E DEC eSI */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regsi];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regsi] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x4F(&mut self) {
        unsafe {
            /* 4F DEC eDI */
            let oldcf = self.cf;
            self.oper1 = self.regs.wordregs[regdi];
            self.oper2 = 1;
            self.op_sub16();
            self.cf = oldcf;
            self.regs.wordregs[regdi] = self.res16;
            self.add_cycles(CYCLES_80186[TimingType::IncdecR16 as usize]);
        }
    }
    #[inline]
    pub fn x50(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 50 PUSH eAX */
            self.push(databus, self.regs.wordregs[regax]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x51(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 51 PUSH eCX */
            self.push(databus, self.regs.wordregs[regcx]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x52(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 52 PUSH eDX */
            self.push(databus, self.regs.wordregs[regdx]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x53(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 53 PUSH eBX */
            self.push(databus, self.regs.wordregs[regbx]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x54(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 54 PUSH eSP */
            self.push(databus, self.regs.wordregs[regsp] - 2);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x55(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 55 PUSH eBP */
            self.push(databus, self.regs.wordregs[regbp]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x56(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 56 PUSH eSI */
            self.push(databus, self.regs.wordregs[regsi]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x57(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 57 PUSH eDI */
            self.push(databus, self.regs.wordregs[regdi]);
            self.add_cycles(CYCLES_80186[TimingType::PushR16 as usize]);
        }
    }
    #[inline]
    pub fn x58(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 58 POP eAX */
            let v = self.pop(databus);
            self.regs.wordregs[regax] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x59(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 59 POP eCX */
            let v = self.pop(databus);
            self.regs.wordregs[regcx] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5A(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5A POP eDX */
            let v = self.pop(databus);
            self.regs.wordregs[regdx] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5B(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5B POP eBX */
            let v = self.pop(databus);
            self.regs.wordregs[regbx] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5C POP eSP */
            let v = self.pop(databus);
            self.regs.wordregs[regsp] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5D POP eBP */
            let v = self.pop(databus);
            self.regs.wordregs[regbp] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5E(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5E POP eSI */
            let v = self.pop(databus);
            self.regs.wordregs[regsi] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    #[inline]
    pub fn x5F(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 5F POP eDI */
            let v = self.pop(databus);
            self.regs.wordregs[regdi] = v;
            self.add_cycles(CYCLES_80186[TimingType::PopR16 as usize]);
        }
    }
    pub fn x60(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 60 PUSHA (80186+) */
            self.oldsp = self.regs.wordregs[regsp];
            self.push(databus, self.regs.wordregs[regax]);
            self.push(databus, self.regs.wordregs[regcx]);
            self.push(databus, self.regs.wordregs[regdx]);
            self.push(databus, self.regs.wordregs[regbx]);
            self.push(databus, self.oldsp);
            self.push(databus, self.regs.wordregs[regbp]);
            self.push(databus, self.regs.wordregs[regsi]);
            self.push(databus, self.regs.wordregs[regdi]);
            self.add_cycles(CYCLES_80186[TimingType::Pusha as usize]);
        }
    }
    pub fn x61(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 61 POPA (80186+) */
            self.regs.wordregs[regdi] = self.pop(databus);
            self.regs.wordregs[regsi] = self.pop(databus);
            self.regs.wordregs[regbp] = self.pop(databus);
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(2);
            self.regs.wordregs[regbx] = self.pop(databus);
            self.regs.wordregs[regdx] = self.pop(databus);
            self.regs.wordregs[regcx] = self.pop(databus);
            self.regs.wordregs[regax] = self.pop(databus);
            self.add_cycles(CYCLES_80186[TimingType::Popa as usize]);
        }
    }
    pub fn x62(&mut self, databus: &mut DataBus) {
        /* 62 BOUND Gv, Ev (80186+) */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        if Self::signext32(self.reg16(self.reg) as i16)
            < Self::signext32(
                databus.read_segment_u16((self.ea >> 4) as u16, (self.ea & 15) as u16) as i16,
            )
        {
            self.intcall(databus, 5); //bounds check exception
        } else {
            self.ea = self.ea.wrapping_add(2);
            if Self::signext32((self.reg16(self.reg)) as i16)
                > Self::signext32(
                    databus.read_segment_u16((self.ea >> 4) as u16, (self.ea & 15) as u16) as i16,
                )
            {
                self.intcall(databus, 5); //bounds check exception
            }
        }
        self.add_cycles(CYCLES_80186[TimingType::Bound as usize]);
    }
    #[inline]
    pub fn x68(&mut self, databus: &mut DataBus) {
        /* 68 PUSH Iv (80186+) */
        let v = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.push(databus, v);
        self.step_ip(2);
        self.add_cycles(CYCLES_80186[TimingType::PushImm as usize]);
    }
    pub fn x69(&mut self, databus: &mut DataBus) {
        /* 69 IMUL Gv Ev Iv (80186+) */
        self.modregrm(databus);
        self.temp1 = self.readrm16(databus, self.rm) as u32;
        self.temp2 = databus.read_segment_u16(self.segregs[regcs], self.ip) as u32;
        self.step_ip(2);
        if (self.temp1 & 0x8000) == 0x8000 {
            self.temp1 = self.temp1 | 0xFFFF0000;
        }
        if (self.temp2 & 0x8000) == 0x8000 {
            self.temp2 = self.temp2 | 0xFFFF0000;
        }
        self.temp3 = self.temp1.wrapping_mul(self.temp2);
        self.set_reg16(self.reg, (self.temp3 & 0xFFFF) as u16);
        if (self.temp3 & 0xFFFF0000) != 0 {
            self.cf = 1;
            self.of = 1;
        } else {
            self.cf = 0;
            self.of = 0;
        }
        self.add_cycles_m(
            CYCLES_80186[TimingType::ImulRri16 as usize],
            CYCLES_80186[TimingType::ImulRmi16 as usize],
        );
    }
    #[inline]
    pub fn x6A(&mut self, databus: &mut DataBus) {
        /* 6A PUSH Ib (80186+) */
        let v = databus.read_segment_u8(self.segregs[regcs], self.ip);
        self.push(databus, Self::signext(v) as u16);
        self.step_ip(1);
        self.add_cycles(CYCLES_80186[TimingType::PushImm as usize]);
    }
    pub fn x6B(&mut self, databus: &mut DataBus) {
        /* 6B IMUL Gv Eb Ib (80186+) */
        self.modregrm(databus);
        self.temp1 = self.readrm16(databus, self.rm) as u32;
        self.temp2 =
            Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as i32 as u32;
        self.step_ip(1);
        if (self.temp1 & 0x8000) == 0x8000 {
            self.temp1 = self.temp1 | 0xFFFF0000;
        }
        if (self.temp2 & 0x8000) == 0x8000 {
            self.temp2 = self.temp2 | 0xFFFF0000;
        }

        self.temp3 = self.temp1.wrapping_mul(self.temp2);
        self.set_reg16(self.reg, (self.temp3 & 0xFFFF) as u16);
        if self.temp3 & 0xFFFF0000 != 0 {
            self.cf = 1;
            self.of = 1;
        } else {
            self.cf = 0;
            self.of = 0;
        }
        self.add_cycles_m(
            CYCLES_80186[TimingType::ImulRri8 as usize],
            CYCLES_80186[TimingType::ImulRmi8 as usize],
        );
    }
    pub fn x6C(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* 6C INSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                self.add_cycles(CYCLES_80186[TimingType::Ins8 as usize]);
                return;
            }
            let z = databus.read_port_u8(self.regs.wordregs[regdx]);
            databus.write_segment_u8(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }

            *loopcount = loopcount.wrapping_add(1);
            self.add_cycles(CYCLES_80186[TimingType::Ins8 as usize]);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn x6D(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* 6D INSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                self.add_cycles(CYCLES_80186[TimingType::Ins16 as usize]);
                return;
            }
            let z = databus.read_port_u8(self.regs.wordregs[regdx]) as u16;
            databus.write_segment_u16(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            self.add_cycles(CYCLES_80186[TimingType::Ins16 as usize]);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn x6E(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* 6E OUTSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                self.add_cycles(CYCLES_80186[TimingType::Outs8 as usize]);
                return;
            }
            let v = databus.read_segment_u8(self.useseg, self.regs.wordregs[regsi]);
            databus.write_port_u8(self.regs.wordregs[regdx], v);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            self.add_cycles(CYCLES_80186[TimingType::Outs8 as usize]);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn x6F(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        /* 6F OUTSW */
        unsafe {
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                self.add_cycles(CYCLES_80186[TimingType::Outs16 as usize]);
                return;
            }
            let v = databus.read_segment_u16(self.useseg, self.regs.wordregs[regsi]);
            databus.write_port_u16(self.regs.wordregs[regdx], v);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            self.add_cycles(CYCLES_80186[TimingType::Outs16 as usize]);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    #[inline]
    pub fn x70(&mut self, databus: &mut DataBus) {
        /* 70 JO Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x71(&mut self, databus: &mut DataBus) {
        /* 71 JNO Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x72(&mut self, databus: &mut DataBus) {
        /* 72 JB Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x73(&mut self, databus: &mut DataBus) {
        /* 73 JNB Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x74(&mut self, databus: &mut DataBus) {
        /* 74 JZ Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x75(&mut self, databus: &mut DataBus) {
        /* 75 JNZ Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x76(&mut self, databus: &mut DataBus) {
        /* 76 JBE Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x77(&mut self, databus: &mut DataBus) {
        /* 77 JA Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 && self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x78(&mut self, databus: &mut DataBus) {
        /* 78 JS Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x79(&mut self, databus: &mut DataBus) {
        /* 79 JNS Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7A(&mut self, databus: &mut DataBus) {
        /* 7A JPE Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7B(&mut self, databus: &mut DataBus) {
        /* 7B JPO Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7C(&mut self, databus: &mut DataBus) {
        /* 7C JL Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7D(&mut self, databus: &mut DataBus) {
        /* 7D JGE Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7E(&mut self, databus: &mut DataBus) {
        /* 7E JLE Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
    #[inline]
    pub fn x7F(&mut self, databus: &mut DataBus) {
        /* 7F JG Jb */
        self.temp16 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 && (self.sf == self.of) {
            self.ip = self.ip.wrapping_add(self.temp16);
            self.add_cycles(CYCLES_80186[TimingType::JccT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::JccNt as usize]);
        }
    }
}

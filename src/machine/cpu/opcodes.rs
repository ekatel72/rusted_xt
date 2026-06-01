use super::cpu_state::{
    Cpu, regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regcx, regdh, regdi,
    regdl, regds, regdx, reges, regsi, regsp, regss,
};
use crate::machine::data_bus::DataBus;

impl Cpu {
    #[inline]
    pub fn x2E(&mut self) {
        /* segment self.segregs[regcs] */
        let cs = self.segregs[regcs];
        self.useseg = cs;
        self.segoverride = 1;
    }
    #[inline]
    pub fn x3E(&mut self) {
        /* segment self.segregs[regds] */
        let ds = self.segregs[regds];
        self.useseg = ds;
        self.segoverride = 1;
    }
    #[inline]
    pub fn x26(&mut self) {
        /* segment self.segregs[reges] */
        let es = self.segregs[reges];
        self.useseg = es;
        self.segoverride = 1;
    }
    #[inline]
    pub fn x36(&mut self) {
        /* segment self.segregs[regss] */
        let ss = self.segregs[regss];
        self.useseg = ss;
        self.segoverride = 1;
    }
    #[inline]
    pub fn xF3(&mut self) {
        /* REP/REPE/REPZ */
        self.reptype = 1;
    }
    #[inline]
    pub fn xF2(&mut self) {
        /* REPNE/REPNZ */
        self.reptype = 2;
    }
    #[inline]
    pub fn x00(&mut self, databus: &mut DataBus) {
        /* 00 ADD Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_add8();
        self.writerm8(databus, self.rm, self.res8);
    }
    #[inline]
    pub fn x01(&mut self, databus: &mut DataBus) {
        /* 01 ADD Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_add16();
        self.writerm16(databus, self.rm, self.res16 as u16);
    }
    #[inline]
    pub fn x02(&mut self, databus: &mut DataBus) {
        /* 02 ADD Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_add8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x03(&mut self, databus: &mut DataBus) {
        /* 03 ADD Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_add16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x04(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 04 ADD self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_add8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x05(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 05 ADD self.regs.wordregs[regax] Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_add16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub fn x08(&mut self, databus: &mut DataBus) {
        /* 08 OR Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_or8();
        self.writerm8(databus, self.rm, self.res8);
    }
    #[inline]
    pub fn x09(&mut self, databus: &mut DataBus) {
        /* 09 OR Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_or16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x0A(&mut self, databus: &mut DataBus) {
        /* 0A OR Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_or8();
        self.set_reg8(self.reg, self.res8 as u16);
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
    }
    #[inline]
    pub fn x0C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 0C OR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_or8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x0D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 0D OR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_or16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub fn x10(&mut self, databus: &mut DataBus) {
        /* 10 ADC Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_adc8();
        self.writerm8(databus, self.rm, self.res8);
    }
    #[inline]
    pub fn x11(&mut self, databus: &mut DataBus) {
        /* 11 ADC Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_adc16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x12(&mut self, databus: &mut DataBus) {
        /* 12 ADC Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_adc8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x13(&mut self, databus: &mut DataBus) {
        /* 13 ADC Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_adc16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x14(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 14 ADC self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_adc8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x15(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 15 ADC eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_adc16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub fn x18(&mut self, databus: &mut DataBus) {
        /* 18 SBB Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_sbb8();
        self.writerm8(databus, self.rm, self.res8);
    }
    #[inline]
    pub fn x19(&mut self, databus: &mut DataBus) {
        /* 19 SBB Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sbb16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x1A(&mut self, databus: &mut DataBus) {
        /* 1A SBB Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_sbb8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x1B(&mut self, databus: &mut DataBus) {
        /* 1B SBB Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_sbb16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x1C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 1C SBB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sbb8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x1D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 1D SBB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sbb16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub fn x20(&mut self, databus: &mut DataBus) {
        /* 20 AND Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_and8();
        self.writerm8(databus, self.rm, self.res8);
    }
    #[inline]
    pub fn x21(&mut self, databus: &mut DataBus) {
        /* 21 AND Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_and16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x22(&mut self, databus: &mut DataBus) {
        /* 22 AND Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_and8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x23(&mut self, databus: &mut DataBus) {
        /* 23 AND Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_and16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x24(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 24 AND self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_and8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x25(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 25 AND eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_and16();
            self.regs.wordregs[regax] = self.res16;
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
    }
    #[inline]
    pub fn x29(&mut self, databus: &mut DataBus) {
        /* 29 SUB Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sub16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x2A(&mut self, databus: &mut DataBus) {
        /* 2A SUB Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_sub8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x2B(&mut self, databus: &mut DataBus) {
        /* 2B SUB Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_sub16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x2C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 2C SUB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sub8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x2D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 2D SUB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sub16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    pub fn x2F(&mut self) {
        unsafe {
            /* 2F DAS */
            let old_al: u8;
            old_al = self.regs.byteregs[regal];
            if ((self.regs.byteregs[regal] & 0x0F) > 9) || self.af != 0 {
                self.oper1 = self.regs.byteregs[regal] as u16 - 0x06;
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                if self.oper1 & 0xFF00 != 0 {
                    self.cf = 1;
                }
                if (self.oper1 & 0x000F) >= (old_al & 0x0F) as u16 {
                    self.af = 1;
                }
            }
            if (self.regs.byteregs[regal] & 0xF0) > 0x90 || self.cf != 0 {
                self.oper1 = self.regs.byteregs[regal] as u16 - 0x60;
                self.regs.byteregs[regal] = (self.oper1 & 0xFF) as u8;
                self.cf = if self.oper1 & 0xFF00 != 0 { 1 } else { 0 };
            }
            self.flag_szp8(self.regs.byteregs[regal]);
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
    }
    #[inline]
    pub fn x31(&mut self, databus: &mut DataBus) {
        /* 31 XOR Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_xor16();
        self.writerm16(databus, self.rm, self.res16);
    }
    #[inline]
    pub fn x32(&mut self, databus: &mut DataBus) {
        /* 32 XOR Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.op_xor8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub fn x33(&mut self, databus: &mut DataBus) {
        /* 33 XOR Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.op_xor16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub fn x34(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 34 XOR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_xor8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub fn x35(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 35 XOR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_xor16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    pub fn x37(&mut self) {
        unsafe {
            /* 37 AAA ASCII */
            if ((self.regs.byteregs[regal] & 0xF) > 9) || (self.af == 1) {
                self.regs.wordregs[regax] = self.regs.wordregs[regax] + 0x106;
                self.af = 1;
                self.cf = 1;
            } else {
                self.af = 0;
                self.cf = 0;
            }
            self.regs.byteregs[regal] = self.regs.byteregs[regal] & 0xF;
            self.flag_szp8(self.regs.byteregs[regal]);
        }
    }
    #[inline]
    pub fn x38(&mut self, databus: &mut DataBus) {
        /* 38 CMP Eb Gb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.flag_sub8(self.oper1b, self.oper2b);
    }
    #[inline]
    pub fn x39(&mut self, databus: &mut DataBus) {
        /* 39 CMP Ev Gv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.flag_sub16(self.oper1, self.oper2);
    }
    #[inline]
    pub fn x3A(&mut self, databus: &mut DataBus) {
        /* 3A CMP Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.flag_sub8(self.oper1b, self.oper2b);
    }
    #[inline]
    pub fn x3B(&mut self, databus: &mut DataBus) {
        /* 3B CMP Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.flag_sub16(self.oper1, self.oper2);
    }
    #[inline]
    pub fn x3C(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 3C CMP AL Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_sub8(self.oper1b, self.oper2b);
        }
    }
    #[inline]
    pub fn x3D(&mut self, databus: &mut DataBus) {
        unsafe {
            /* 3D CMP AX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_sub16(self.oper1, self.oper2);
        }
    }
    pub fn x3F(&mut self) {
        unsafe {
            /* 3F AAS ASCII */
            if ((self.regs.byteregs[regal] & 0xF) > 9) || (self.af == 1) {
                self.regs.wordregs[regax] = self.regs.wordregs[regax] - 6;
                self.regs.byteregs[regah] = self.regs.byteregs[regah] - 1;
                self.af = 1;
                self.cf = 1;
            } else {
                self.af = 0;
                self.cf = 0;
            }
            self.regs.byteregs[regal] = self.regs.byteregs[regal] & 0xF;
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
        }
    }
    pub fn x62(&mut self, databus: &mut DataBus) {
        /* 62 BOUND Gv, Ev (80186+) */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        if Self::signext32(self.reg16(self.reg) as i16)
            < Self::signext32(
                databus.read_seg16((self.ea >> 4) as u16, (self.ea & 15) as u16) as i16,
            )
        {
            self.intcall(databus, 5); //bounds check exception
        } else {
            self.ea = self.ea.wrapping_add(2);
            if Self::signext32((self.reg16(self.reg)) as i16)
                > Self::signext32(
                    databus.read_seg16((self.ea >> 4) as u16, (self.ea & 15) as u16) as i16,
                )
            {
                self.intcall(databus, 5); //bounds check exception
            }
        }
    }
    #[inline]
    pub fn x68(&mut self, databus: &mut DataBus) {
        /* 68 PUSH Iv (80186+) */
        let v = databus.read_seg16(self.segregs[regcs], self.ip);
        self.push(databus, v);
        self.step_ip(2);
    }
    pub fn x69(&mut self, databus: &mut DataBus) {
        /* 69 IMUL Gv Ev Iv (80186+) */
        self.modregrm(databus);
        self.temp1 = self.readrm16(databus, self.rm) as u32;
        self.temp2 = databus.read_seg16(self.segregs[regcs], self.ip) as u32;
        self.step_ip(2);
        if (self.temp1 & 0x8000) == 0x8000 {
            self.temp1 = self.temp1 | 0xFFFF0000;
        }
        if (self.temp2 & 0x8000) == 0x8000 {
            self.temp2 = self.temp2 | 0xFFFF0000;
        }
        self.temp3 = self.temp1 * self.temp2;
        self.set_reg16(self.reg, (self.temp3 & 0xFFFF) as u16);
        if (self.temp3 & 0xFFFF0000) != 0 {
            self.cf = 1;
            self.of = 1;
        } else {
            self.cf = 0;
            self.of = 0;
        }
    }
    #[inline]
    pub fn x6A(&mut self, databus: &mut DataBus) {
        /* 6A PUSH Ib (80186+) */
        let v = databus.read_seg8(self.segregs[regcs], self.ip);
        self.push(databus, Self::signext(v) as u16);
        self.step_ip(1);
    }
    pub fn x6B(&mut self, databus: &mut DataBus) {
        /* 6B IMUL Gv Eb Ib (80186+) */
        self.modregrm(databus);
        self.temp1 = self.readrm16(databus, self.rm) as u32;
        self.temp2 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as i32 as u32;
        self.step_ip(1);
        if (self.temp1 & 0x8000) == 0x8000 {
            self.temp1 = self.temp1 | 0xFFFF0000;
        }
        if (self.temp2 & 0x8000) == 0x8000 {
            self.temp2 = self.temp2 | 0xFFFF0000;
        }

        self.temp3 = self.temp1 * self.temp2;
        self.set_reg16(self.reg, (self.temp3 & 0xFFFF) as u16);
        if self.temp3 & 0xFFFF0000 != 0 {
            self.cf = 1;
            self.of = 1;
        } else {
            self.cf = 0;
            self.of = 0;
        }
    }
    pub fn x6C(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* 6E INSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_ports8(self.regs.wordregs[regdx]);
            databus.write_seg8(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }

            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn x6D(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* 6F INSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_ports8(self.regs.wordregs[regdx]) as u16;
            databus.write_seg16(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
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
                return;
            }
            let v = databus.read_seg8(self.useseg, self.regs.wordregs[regsi]);
            databus.write_ports8(self.regs.wordregs[regdx], v);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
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
                return;
            }
            let v = databus.read_seg16(self.useseg, self.regs.wordregs[regsi]);
            databus.write_ports16(self.regs.wordregs[regdx], v);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    #[inline]
    pub fn x70(&mut self, databus: &mut DataBus) {
        /* 70 JO Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x71(&mut self, databus: &mut DataBus) {
        /* 71 JNO Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x72(&mut self, databus: &mut DataBus) {
        /* 72 JB Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x73(&mut self, databus: &mut DataBus) {
        /* 73 JNB Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x74(&mut self, databus: &mut DataBus) {
        /* 74 JZ Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x75(&mut self, databus: &mut DataBus) {
        /* 75 JNZ Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x76(&mut self, databus: &mut DataBus) {
        /* 76 JBE Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x77(&mut self, databus: &mut DataBus) {
        /* 77 JA Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 && self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x78(&mut self, databus: &mut DataBus) {
        /* 78 JS Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x79(&mut self, databus: &mut DataBus) {
        /* 79 JNS Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7A(&mut self, databus: &mut DataBus) {
        /* 7A JPE Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7B(&mut self, databus: &mut DataBus) {
        /* 7B JPO Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7C(&mut self, databus: &mut DataBus) {
        /* 7C JL Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7D(&mut self, databus: &mut DataBus) {
        /* 7D JGE Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7E(&mut self, databus: &mut DataBus) {
        /* 7E JLE Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub fn x7F(&mut self, databus: &mut DataBus) {
        /* 7F JG Jb */
        self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 && (self.sf == self.of) {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    pub fn x8082(&mut self, databus: &mut DataBus) {
        /* 80/82 GRP1 Eb Ib */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
        self.step_ip(1);
        match self.reg {
            0 => self.op_add8(),
            1 => self.op_or8(),
            2 => self.op_adc8(),
            3 => self.op_sbb8(),
            4 => self.op_and8(),
            5 => self.op_sub8(),
            6 => self.op_xor8(),
            7 => self.flag_sub8(self.oper1b, self.oper2b),
            _ => {} /* to avoid compiler warnings */
        }
        if self.reg < 7 {
            self.writerm8(databus, self.rm, self.res8);
        }
    }
    pub fn x8183(&mut self, databus: &mut DataBus) {
        /* 81 GRP1 Ev Iv / 83 GRP1 Ev Ib */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        if self.opcode == 0x81 {
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
        } else {
            self.oper2 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
        }
        match self.reg {
            0 => self.op_add16(),
            1 => self.op_or16(),
            2 => self.op_adc16(),
            3 => self.op_sbb16(),
            4 => self.op_and16(),
            5 => self.op_sub16(),
            6 => self.op_xor16(),
            7 => self.flag_sub16(self.oper1, self.oper2),
            _ => {} /* to avoid compiler warnings */
        }
        if self.reg < 7 {
            self.writerm16(databus, self.rm, self.res16);
        }
    }
    #[inline]
    pub fn x84(&mut self, databus: &mut DataBus) {
        /* 84 TEST Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.flag_log8(self.oper1b & self.oper2b);
    }
    #[inline]
    pub fn x85(&mut self, databus: &mut DataBus) {
        /* 85 TEST Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.flag_log16(self.oper1 & self.oper2);
    }
    #[inline]
    pub fn x86(&mut self, databus: &mut DataBus) {
        /* 86 XCHG Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        let v = self.readrm8(databus, self.rm) as u16;
        self.set_reg8(self.reg, v);
        self.writerm8(databus, self.rm, self.oper1b);
    }
    #[inline]
    pub fn x87(&mut self, databus: &mut DataBus) {
        /* 87 XCHG Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        let v = self.readrm16(databus, self.rm);
        self.set_reg16(self.reg, v);
        self.writerm16(databus, self.rm, self.oper1);
    }
    #[inline]
    pub fn x88(&mut self, databus: &mut DataBus) {
        /* 88 MOV Eb Gb */
        self.modregrm(databus);
        let v = self.reg8(self.reg);
        self.writerm8(databus, self.rm, v);
    }
    #[inline]
    pub fn x89(&mut self, databus: &mut DataBus) {
        /* 89 MOV Ev Gv */
        self.modregrm(databus);
        self.writerm16(databus, self.rm, self.reg16(self.reg));
    }
    #[inline]
    pub fn x8A(&mut self, databus: &mut DataBus) {
        /* 8A MOV Gb Eb */
        self.modregrm(databus);
        let v = self.readrm8(databus, self.rm) as u16;
        self.set_reg8(self.reg, v);
    }
    #[inline]
    pub fn x8B(&mut self, databus: &mut DataBus) {
        /* 8B MOV Gv Ev */
        self.modregrm(databus);
        let v = self.readrm16(databus, self.rm);
        self.set_reg16(self.reg, v);
    }
    #[inline]
    pub fn x8C(&mut self, databus: &mut DataBus) {
        /* 8C MOV Ew Sw */
        self.modregrm(databus);
        self.writerm16(databus, self.rm, self.segreg(self.reg));
    }
    #[inline]
    pub fn x8D(&mut self, databus: &mut DataBus) {
        /* 8D LEA Gv M */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        self.set_reg16(
            self.reg,
            (self.ea as u32 - Self::segbase(self.useseg)) as u16,
        );
    }
    #[inline]
    pub fn x8E(&mut self, databus: &mut DataBus) {
        /* 8E MOV Sw Ew */
        self.modregrm(databus);
        let v = self.readrm16(databus, self.rm);
        self.set_segreg(self.reg, v);
    }
    #[inline]
    pub fn x8F(&mut self, databus: &mut DataBus) {
        /* 8F POP Ev */
        self.modregrm(databus);
        let v = self.pop(databus);
        self.writerm16(databus, self.rm, v);
    }
    #[inline]
    pub fn x91(&mut self) {
        unsafe {
            /* 91 XCHG eCX eAX */
            self.oper1 = self.regs.wordregs[regcx];
            self.regs.wordregs[regcx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x92(&mut self) {
        unsafe {
            /* 92 XCHG eDX eAX */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regdx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x93(&mut self) {
        unsafe {
            /* 93 XCHG eBX eAX */
            self.oper1 = self.regs.wordregs[regbx];
            self.regs.wordregs[regbx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x94(&mut self) {
        unsafe {
            /* 94 XCHG eSP eAX */
            self.oper1 = self.regs.wordregs[regsp];
            self.regs.wordregs[regsp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x95(&mut self) {
        unsafe {
            /* 95 XCHG eBP eAX */
            self.oper1 = self.regs.wordregs[regbp];
            self.regs.wordregs[regbp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x96(&mut self) {
        unsafe {
            /* 96 XCHG eSI eAX */
            self.oper1 = self.regs.wordregs[regsi];
            self.regs.wordregs[regsi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x97(&mut self) {
        unsafe {
            /* 97 XCHG eDI eAX */
            self.oper1 = self.regs.wordregs[regdi];
            self.regs.wordregs[regdi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn x98(&mut self) {
        unsafe {
            /* 98 CBW */
            if self.regs.byteregs[regal] & 0x80 == 0x80 {
                self.regs.byteregs[regah] = 0xFF;
            } else {
                self.regs.byteregs[regah] = 0;
            }
        }
    }
    #[inline]
    pub fn x99(&mut self) {
        unsafe {
            /* 99 CWD */
            if self.regs.byteregs[regah] & 0x80 == 0x80 {
                self.regs.wordregs[regdx] = 0xFFFF;
            } else {
                self.regs.wordregs[regdx] = 0;
            }
        }
    }
    #[inline]
    pub fn x9A(&mut self, databus: &mut DataBus) {
        /* 9A CALL Ap */
        self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(databus, self.segregs[regcs]);
        self.push(databus, self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
    }
    #[inline]
    pub fn x9D(&mut self, databus: &mut DataBus) {
        /* 9D POPF */
        self.temp16 = self.pop(databus);
        self.perse_flags_word(self.temp16);
    }
    #[inline]
    pub fn x9E(&mut self) {
        unsafe {
            /* 9E SAHF */
            self.perse_flags_word(
                (self.build_flags_word() & 0xFF00) | self.regs.byteregs[regah] as u16,
            );
        }
    }
    #[inline]
    pub fn x9F(&mut self) {
        unsafe {
            /* 9F LAHF */
            self.regs.byteregs[regah] = (self.build_flags_word() & 0xFF) as u8;
        }
    }
    #[inline]
    pub fn xA0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A0 MOV self.regs.byteregs[regal] Ob */
            let y = databus.read_seg16(self.segregs[regcs], self.ip);
            self.regs.byteregs[regal] = databus.read_seg8(self.useseg, y);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xA1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A1 MOV self.regs.wordregs[regax] Ov */
            let y = databus.read_seg16(self.segregs[regcs], self.ip);
            self.oper1 = databus.read_seg16(self.useseg, y);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn xA2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A2 MOV Ob self.regs.byteregs[regal] */
            let y = databus.read_seg16(self.segregs[regcs], self.ip);
            databus.write_seg8(self.useseg, y, self.regs.byteregs[regal]);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xA3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A3 MOV Ov self.regs.wordregs[regax] */
            let y = databus.read_seg16(self.segregs[regcs], self.ip);
            databus.write_seg16(self.useseg, y, self.regs.wordregs[regax]);
            self.step_ip(2);
        }
    }
    pub fn xA4(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A4 MOVSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_seg8(self.useseg, self.regs.wordregs[regsi]);
            databus.write_seg8(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xA5(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A5 MOVSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_seg16(self.useseg, self.regs.wordregs[regsi]);
            databus.write_seg16(self.segregs[reges], self.regs.wordregs[regdi], z);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xA6(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A6 CMPSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = databus.read_seg8(self.useseg, self.regs.wordregs[regsi]);
            self.oper2b = databus.read_seg8(self.segregs[reges], self.regs.wordregs[regdi]);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            self.flag_sub8(self.oper1b, self.oper2b);
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            if self.reptype == 1 && self.zf == 0 {
                return;
            } else if self.reptype == 2 && self.zf != 0 {
                return;
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xA7(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A7 CMPSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = databus.read_seg16(self.useseg, self.regs.wordregs[regsi]);
            self.oper2 = databus.read_seg16(self.segregs[reges], self.regs.wordregs[regdi]);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            self.flag_sub16(self.oper1, self.oper2);
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            if self.reptype == 1 && self.zf == 0 {
                return;
            }
            if self.reptype == 2 && self.zf != 0 {
                return;
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    #[inline]
    pub fn xA8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A8 TEST self->regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_log8(self.oper1b & self.oper2b);
        }
    }
    #[inline]
    pub fn xA9(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A9 TEST eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_log16(self.oper1 & self.oper2);
        }
    }
    pub fn xAA(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            databus.write_seg8(
                self.segregs[reges],
                self.regs.wordregs[regdi],
                self.regs.byteregs[regal],
            );
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xAB(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AB STOSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            databus.write_seg16(
                self.segregs[reges],
                self.regs.wordregs[regdi],
                self.regs.wordregs[regax],
            );
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xAC(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AC LODSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.regs.byteregs[regal] = databus.read_seg8(self.useseg, self.regs.wordregs[regsi]);
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xAD(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AD LODSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = databus.read_seg16(self.useseg, self.regs.wordregs[regsi]);
            self.regs.wordregs[regax] = self.oper1;
            if self.df != 0 {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regsi] = self.regs.wordregs[regsi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xAE(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AE SCASB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_seg8(self.segregs[reges], self.regs.wordregs[regdi]);
            self.flag_sub8(self.oper1b, self.oper2b);
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(1);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(1);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            if self.reptype == 1 && self.zf == 0 {
                return;
            } else if self.reptype == 2 && self.zf != 0 {
                return;
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    pub fn xAF(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AF SCASW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_seg16(self.segregs[reges], self.regs.wordregs[regdi]);
            self.flag_sub16(self.oper1, self.oper2);
            if self.df != 0 {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_sub(2);
            } else {
                self.regs.wordregs[regdi] = self.regs.wordregs[regdi].wrapping_add(2);
            }
            if self.reptype != 0 {
                self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            }
            if self.reptype == 1 && self.zf == 0 {
                return;
            } else if self.reptype == 2 && self.zf != 0 {
                return;
            }
            *loopcount = loopcount.wrapping_add(1);
            if self.reptype == 0 {
                return;
            }
            self.ip = self.firstip;
        }
    }
    #[inline]
    pub fn xB0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B0 MOV self.regs.byteregs[regal] Ib */
            self.regs.byteregs[regal] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B1 MOV self.regs.byteregs[regcl] Ib */
            self.regs.byteregs[regcl] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B2 MOV self.regs.byteregs[regdl] Ib */
            self.regs.byteregs[regdl] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B3 MOV self.regs.byteregs[regbl] Ib */
            self.regs.byteregs[regbl] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B4 MOV self.regs.byteregs[regah] Ib */
            self.regs.byteregs[regah] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B5 MOV self.regs.byteregs[regch] Ib */
            self.regs.byteregs[regch] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB6(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B6 MOV self.regs.byteregs[regdh] Ib */
            self.regs.byteregs[regdh] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B7 MOV self.regs.byteregs[regbh] Ib */
            self.regs.byteregs[regbh] = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub fn xB8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B8 MOV eAX Iv */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub fn xB9(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B9 MOV eCX Iv */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regcx] = self.oper1;
        }
    }
    #[inline]
    pub fn xBA(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BA MOV eDX Iv */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regdx] = self.oper1;
        }
    }
    #[inline]
    pub fn xBB(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BB MOV eBX Iv */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regbx] = self.oper1;
        }
    }
    #[inline]
    pub fn xBC(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BC MOV eSP Iv */
            self.regs.wordregs[regsp] = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xBD(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BD MOV eBP Iv */
            self.regs.wordregs[regbp] = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xBE(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BE MOV eSI Iv */
            self.regs.wordregs[regsi] = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xBF(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BF MOV eDI Iv */
            self.regs.wordregs[regdi] = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub fn xC0(&mut self, databus: &mut DataBus) {
        /* C0 GRP2 byte imm8 (80186+) */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = databus.read_seg8(self.segregs[regcs], self.ip);
        self.step_ip(1);
        let v = self.op_grp2_8(self.oper2b);
        self.writerm8(databus, self.rm, v);
    }
    #[inline]
    pub fn xC1(&mut self, databus: &mut DataBus) {
        /* C1 GRP2 word imm8 (80186+) */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = databus.read_seg8(self.segregs[regcs], self.ip) as u16;
        self.step_ip(1);
        let v = self.op_grp2_16(self.oper2 as u8);
        self.writerm16(databus, self.rm, v);
    }
    #[inline]
    pub fn xC2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* C2 RET Iw */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.ip = self.pop(databus);
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1);
        }
    }
    pub fn xC4(&mut self, databus: &mut DataBus) {
        /* C4 LES Gv Mp */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        let v1 = databus.read8(self.ea);
        let v2 = databus.read8(self.ea.wrapping_add(1));
        self.set_reg16(
            self.reg,
            (v2 as u16).wrapping_mul(256).wrapping_add(v1 as u16),
        );
        let v3 = databus.read8(self.ea.wrapping_add(2));
        let v4 = databus.read8(self.ea.wrapping_add(3));
        self.segregs[reges] = (v4 as u16).wrapping_mul(256).wrapping_add(v3 as u16);
    }
    pub fn xC5(&mut self, databus: &mut DataBus) {
        /* LDS Gv Mp */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        let v1 = databus.read8(self.ea.wrapping_add(1)) as u16;
        let v2 = databus.read8(self.ea) as u16;
        self.set_reg16(self.reg, v1.wrapping_mul(256).wrapping_add(v2));
        let v3 = databus.read8(self.ea.wrapping_add(3)) as u16;
        let v4 = databus.read8(self.ea.wrapping_add(2)) as u16;
        self.segregs[regds] = v3.wrapping_mul(256).wrapping_add(v4);
    }
    #[inline]
    pub fn xC6(&mut self, databus: &mut DataBus) {
        /* MOV Eb Ib */
        self.modregrm(databus);
        let v = databus.read_seg8(self.segregs[regcs], self.ip);
        self.writerm8(databus, self.rm, v);
        self.step_ip(1);
    }
    #[inline]
    pub fn xC7(&mut self, databus: &mut DataBus) {
        /* MOV Ev Iv */
        self.modregrm(databus);
        let v = databus.read_seg16(self.segregs[regcs], self.ip);
        self.writerm16(databus, self.rm, v);
        self.step_ip(2);
    }
    pub fn xC8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* ENTER (80186+) */
            self.stacksize = databus.read_seg16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.nestlev = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.push(databus, self.regs.wordregs[regbp]);
            self.frametemp = self.regs.wordregs[regsp];
            if self.nestlev != 0 {
                let mut temp16: u16 = 1;
                while temp16 < self.nestlev as u16 {
                    self.regs.wordregs[regbp] = self.regs.wordregs[regbp].wrapping_sub(2);
                    self.push(databus, self.regs.wordregs[regbp]);
                    temp16 = temp16.wrapping_add(1);
                }
                self.push(databus, self.frametemp); //cpu->regs.wordregs[regsp]);
            }
            self.regs.wordregs[regbp] = self.frametemp;
            self.regs.wordregs[regsp] = self.regs.wordregs[regbp].wrapping_sub(self.stacksize);
        }
    }
    #[inline]
    pub fn xC9(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LEAVE (80186+) */
            self.regs.wordregs[regsp] = self.regs.wordregs[regbp];
            self.regs.wordregs[regbp] = self.pop(databus);
        }
    }
    #[inline]
    pub fn xCA(&mut self, databus: &mut DataBus) {
        unsafe {
            /* RETF Iw */
            self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
            self.ip = self.pop(databus);
            self.segregs[regcs] = self.pop(databus) as u16;
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1 as u16);
        }
    }
    #[inline]
    pub fn xCB(&mut self, databus: &mut DataBus) {
        /* RETF */
        self.ip = self.pop(databus);
        self.segregs[regcs] = self.pop(databus) as u16;
    }
    #[inline]
    pub fn xCD(&mut self, databus: &mut DataBus) {
        /* INT Ib */
        self.oper1b = databus.read_seg8(self.segregs[regcs], self.ip);
        self.step_ip(1);
        self.intcall(databus, self.oper1b);
    }
    #[inline]
    pub fn xCE(&mut self, databus: &mut DataBus) {
        /* INTO */
        if self.of != 0 {
            self.intcall(databus, 4);
        }
    }
    #[inline]
    pub fn xCF(&mut self, databus: &mut DataBus) {
        /* IRET */
        self.ip = self.pop(databus);
        self.segregs[regcs] = self.pop(databus) as u16;
        let v = self.pop(databus);
        self.perse_flags_word(v);
    }
    #[inline]
    pub fn xD0(&mut self, databus: &mut DataBus) {
        /* GRP2 Eb 1 */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        let v = self.op_grp2_8(1);
        self.writerm8(databus, self.rm, v);
    }
    #[inline]
    pub fn xD1(&mut self, databus: &mut DataBus) {
        /* GRP2 Ev 1 */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        let v = self.op_grp2_16(1);
        self.writerm16(databus, self.rm, v);
    }
    #[inline]
    pub fn xD2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* GRP2 Eb cpu->regs.byteregs[regcl] */
            self.modregrm(databus);
            self.oper1b = self.readrm8(databus, self.rm);
            let v = self.op_grp2_8(self.regs.byteregs[regcl]);
            self.writerm8(databus, self.rm, v);
        }
    }
    #[inline]
    pub fn xD3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* GRP2 Ev cpu->regs.byteregs[regcl] */
            self.modregrm(databus);
            self.oper1 = self.readrm16(databus, self.rm);
            let v = self.op_grp2_16(self.regs.byteregs[regcl]);
            self.writerm16(databus, self.rm, v);
        }
    }
    pub fn xD4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* AAM I0 */
            self.oper1 = databus.read_seg8(self.segregs[regcs], self.ip) as u16;
            self.step_ip(1);
            if self.oper1 == 0 {
                self.intcall(databus, 0);
            } /* division by zero */
            self.regs.byteregs[regah] = (self.regs.byteregs[regal] as u16 / self.oper1) as u8;
            self.regs.byteregs[regal] = (self.regs.byteregs[regal] as u16 % self.oper1) as u8;
            self.flag_szp16(self.regs.wordregs[regax]);
        }
    }
    pub fn xD5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* AAD I0 */
            self.oper1 = databus.read_seg8(self.segregs[regcs], self.ip) as u16;
            self.step_ip(1);
            let v1 = self.regs.byteregs[regah] as u16;
            let v2 = self.regs.byteregs[regal] as u16;
            self.regs.byteregs[regal] = (v1.wrapping_mul(self.oper1).wrapping_add(v2) & 255) as u8;
            self.regs.byteregs[regah] = 0;
            self.flag_szp16(v1.wrapping_mul(self.oper1).wrapping_add(v2));
            self.sf = 0;
        }
    }
    #[inline]
    pub fn xD7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* XLAT */
            self.regs.byteregs[regal] = databus.read8(
                self.useseg as u32 * 16
                    + self.regs.wordregs[regbx] as u32
                    + self.regs.byteregs[regal] as u32,
            );
        }
    }
    #[inline]
    pub fn xE0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOPNZ Jb */
            self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf == 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub fn xE1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOPZ Jb */
            self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf != 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub fn xE2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOP Jb */
            self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if self.regs.wordregs[regcx] != 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub fn xE3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* JCXZ Jb */
            self.temp16 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            if self.regs.wordregs[regcx] == 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub fn xE4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN self.regs.byteregs[regal] Ib */
            self.oper1b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.byteregs[regal] = databus.read_ports8(self.oper1b as u16);
        }
    }
    #[inline]
    pub fn xE5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN eAX Ib */
            self.oper1b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.wordregs[regax] = databus.read_ports16(self.oper1b as u16);
        }
    }
    #[inline]
    pub fn xE6(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT Ib self.regs.byteregs[regal] */
            self.oper1b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            databus.write_ports8(self.oper1b as u16, self.regs.byteregs[regal]);
        }
    }
    #[inline]
    pub fn xE7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT Ib eAX */
            self.oper1b = databus.read_seg8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            databus.write_ports16(self.oper1b as u16, self.regs.wordregs[regax]);
        }
    }
    #[inline]
    pub fn xE8(&mut self, databus: &mut DataBus) {
        /* CALL Jv */
        self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(databus, self.ip);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub fn xE9(&mut self, databus: &mut DataBus) {
        /* JMP Jv */
        self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub fn xEA(&mut self, databus: &mut DataBus) {
        /* JMP Ap */
        self.oper1 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = databus.read_seg16(self.segregs[regcs], self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
    }
    #[inline]
    pub fn xEB(&mut self, databus: &mut DataBus) {
        /* JMP Jb */
        self.oper1 = Self::signext(databus.read_seg8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub fn xEC(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN self.regs.byteregs[regal] regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.byteregs[regal] = databus.read_ports8(self.oper1);
        }
    }
    #[inline]
    pub fn xED(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN eAX regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regax] = databus.read_ports16(self.oper1);
        }
    }
    #[inline]
    pub fn xEE(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT regdx self.regs.byteregs[regal] */
            self.oper1 = self.regs.wordregs[regdx];
            databus.write_ports8(self.oper1, self.regs.byteregs[regal]);
        }
    }
    #[inline]
    pub fn xEF(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT regdx eAX */
            self.oper1 = self.regs.wordregs[regdx];
            databus.write_ports16(self.oper1, self.regs.wordregs[regax]);
        }
    }
    #[inline]
    pub fn xF6(&mut self, databus: &mut DataBus) {
        /* GRP3a Eb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.op_grp3_8(databus);
        if (self.reg > 1) && (self.reg < 4) {
            self.writerm8(databus, self.rm, self.res8);
        }
    }
    #[inline]
    pub fn xF7(&mut self, databus: &mut DataBus) {
        /* GRP3b Ev */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.op_grp3_16(databus);
        if (self.reg > 1) && (self.reg < 4) {
            self.writerm16(databus, self.rm, self.res16);
        }
    }
    pub fn xFE(&mut self, databus: &mut DataBus) {
        /* GRP4 Eb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = 1;
        if self.reg == 0 {
            self.tempcf = self.cf;
            self.res8 = self.oper1b.wrapping_add(self.oper2b);
            self.flag_add8(self.oper1b, self.oper2b);
            self.cf = self.tempcf;
            self.writerm8(databus, self.rm, self.res8);
        } else {
            self.tempcf = self.cf;
            self.res8 = self.oper1b.wrapping_sub(self.oper2b);
            self.flag_sub8(self.oper1b, self.oper2b);
            self.cf = self.tempcf;
            self.writerm8(databus, self.rm, self.res8);
        }
    }
    #[inline]
    pub fn xFF(&mut self, databus: &mut DataBus) {
        /* GRP5 Ev */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.op_grp5(databus);
    }
}

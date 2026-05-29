#![allow(unused)]

use super::{
    instruction_set::*,
    cpu_state::{
        Cpu, regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regcx, regdh,
        regdi, regdl, regds, regdx, reges, regsi, regsp, regss,
    },
};
use crate::machine::MACHINE_t;

impl Cpu {
    #[inline]
    pub(super) fn x2E(&mut self) {
        /* segment self.segregs[regcs] */
        let cs = self.segregs[regcs];
        self.useseg = cs;
        self.segoverride = 1;
    }
    #[inline]
    pub(super) fn x3E(&mut self) {
        /* segment self.segregs[regds] */
        let ds = self.segregs[regds];
        self.useseg = ds;
        self.segoverride = 1;
    }
    #[inline]
    pub(super) fn x26(&mut self) {
        /* segment self.segregs[reges] */
        let es = self.segregs[reges];
        self.useseg = es;
        self.segoverride = 1;
    }
    #[inline]
    pub(super) fn x36(&mut self) {
        /* segment self.segregs[regss] */
        let ss = self.segregs[regss];
        self.useseg = ss;
        self.segoverride = 1;
    }
    #[inline]
    pub(super) fn xF3(&mut self) {
        /* REP/REPE/REPZ */
        self.reptype = 1;
    }
    #[inline]
    pub(super) fn xF2(&mut self) {
        /* REPNE/REPNZ */
        self.reptype = 2;
    }
    #[inline]
    pub(super) fn x00(&mut self, machine: &mut MACHINE_t) {
        /* 00 ADD Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_add8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x01(&mut self, machine: &mut MACHINE_t) {
        /* 01 ADD Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_add16();
        self.writerm16(machine, self.rm, self.res16 as u16);
    }
    #[inline]
    pub(super) fn x02(&mut self, machine: &mut MACHINE_t) {
        /* 02 ADD Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_add8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x03(&mut self, machine: &mut MACHINE_t) {
        /* 03 ADD Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_add16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x04(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 04 ADD self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_add8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x05(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 05 ADD self.regs.wordregs[regax] Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_add16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub(super) fn x08(&mut self, machine: &mut MACHINE_t) {
        /* 08 OR Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_or8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x09(&mut self, machine: &mut MACHINE_t) {
        /* 09 OR Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_or16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x0A(&mut self, machine: &mut MACHINE_t) {
        /* 0A OR Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_or8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x0B(&mut self, machine: &mut MACHINE_t) {
        /* 0B OR Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_or16();
        if self.oper1 == 0xF802 && self.oper2 == 0xF802 {
            self.sf = 0; /* cheap hack to make Wolf 3D think we're a 286 so it plays */
        }
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x0C(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 0C OR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_or8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x0D(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 0D OR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_or16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub(super) fn x10(&mut self, machine: &mut MACHINE_t) {
        /* 10 ADC Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_adc8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x11(&mut self, machine: &mut MACHINE_t) {
        /* 11 ADC Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_adc16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x12(&mut self, machine: &mut MACHINE_t) {
        /* 12 ADC Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_adc8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x13(&mut self, machine: &mut MACHINE_t) {
        /* 13 ADC Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_adc16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x14(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 14 ADC self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_adc8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x15(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 15 ADC eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_adc16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub(super) fn x18(&mut self, machine: &mut MACHINE_t) {
        /* 18 SBB Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_sbb8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x19(&mut self, machine: &mut MACHINE_t) {
        /* 19 SBB Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sbb16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x1A(&mut self, machine: &mut MACHINE_t) {
        /* 1A SBB Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_sbb8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x1B(&mut self, machine: &mut MACHINE_t) {
        /* 1B SBB Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_sbb16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x1C(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 1C SBB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sbb8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x1D(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 1D SBB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sbb16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    #[inline]
    pub(super) fn x20(&mut self, machine: &mut MACHINE_t) {
        /* 20 AND Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_and8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x21(&mut self, machine: &mut MACHINE_t) {
        /* 21 AND Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_and16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x22(&mut self, machine: &mut MACHINE_t) {
        /* 22 AND Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_and8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x23(&mut self, machine: &mut MACHINE_t) {
        /* 23 AND Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_and16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x24(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 24 AND self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_and8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x25(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 25 AND eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_and16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    pub(super) fn x27(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x28(&mut self, machine: &mut MACHINE_t) {
        /* 28 SUB Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_sub8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x29(&mut self, machine: &mut MACHINE_t) {
        /* 29 SUB Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_sub16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x2A(&mut self, machine: &mut MACHINE_t) {
        /* 2A SUB Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_sub8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x2B(&mut self, machine: &mut MACHINE_t) {
        /* 2B SUB Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_sub16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x2C(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 2C SUB self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_sub8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x2D(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 2D SUB eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_sub16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    pub(super) fn x2F(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x30(&mut self, machine: &mut MACHINE_t) {
        /* 30 XOR Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.op_xor8();
        self.writerm8(machine, self.rm, self.res8);
    }
    #[inline]
    pub(super) fn x31(&mut self, machine: &mut MACHINE_t) {
        /* 31 XOR Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.op_xor16();
        self.writerm16(machine, self.rm, self.res16);
    }
    #[inline]
    pub(super) fn x32(&mut self, machine: &mut MACHINE_t) {
        /* 32 XOR Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.op_xor8();
        self.set_reg8(self.reg, self.res8 as u16);
    }
    #[inline]
    pub(super) fn x33(&mut self, machine: &mut MACHINE_t) {
        /* 33 XOR Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.op_xor16();
        self.set_reg16(self.reg, self.res16);
    }
    #[inline]
    pub(super) fn x34(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 34 XOR self.regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.op_xor8();
            self.regs.byteregs[regal] = self.res8;
        }
    }
    #[inline]
    pub(super) fn x35(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 35 XOR eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.op_xor16();
            self.regs.wordregs[regax] = self.res16;
        }
    }
    pub(super) fn x37(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x38(&mut self, machine: &mut MACHINE_t) {
        /* 38 CMP Eb Gb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = self.reg8(self.reg);
        self.flag_sub8(self.oper1b, self.oper2b);
    }
    #[inline]
    pub(super) fn x39(&mut self, machine: &mut MACHINE_t) {
        /* 39 CMP Ev Gv */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = self.reg16(self.reg);
        self.flag_sub16(self.oper1, self.oper2);
    }
    #[inline]
    pub(super) fn x3A(&mut self, machine: &mut MACHINE_t) {
        /* 3A CMP Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.flag_sub8(self.oper1b, self.oper2b);
    }
    #[inline]
    pub(super) fn x3B(&mut self, machine: &mut MACHINE_t) {
        /* 3B CMP Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.flag_sub16(self.oper1, self.oper2);
    }
    #[inline]
    pub(super) fn x3C(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 3C CMP AL Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_sub8(self.oper1b, self.oper2b);
        }
    }
    #[inline]
    pub(super) fn x3D(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 3D CMP AX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_sub16(self.oper1, self.oper2);
        }
    }
    pub(super) fn x3F(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x40(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x41(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x42(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x43(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x44(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x45(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x46(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x47(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x48(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x49(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4A(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4B(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4C(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4D(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4E(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x4F(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x60(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 60 PUSHA (80186+) */
            self.oldsp = self.regs.wordregs[regsp];
            self.push(machine, self.regs.wordregs[regax]);
            self.push(machine, self.regs.wordregs[regcx]);
            self.push(machine, self.regs.wordregs[regdx]);
            self.push(machine, self.regs.wordregs[regbx]);
            self.push(machine, self.oldsp);
            self.push(machine, self.regs.wordregs[regbp]);
            self.push(machine, self.regs.wordregs[regsi]);
            self.push(machine, self.regs.wordregs[regdi]);
        }
    }
    pub(super) fn x61(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 61 POPA (80186+) */
            self.regs.wordregs[regdi] = self.pop(machine);
            self.regs.wordregs[regsi] = self.pop(machine);
            self.regs.wordregs[regbp] = self.pop(machine);
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(2);
            self.regs.wordregs[regbx] = self.pop(machine);
            self.regs.wordregs[regdx] = self.pop(machine);
            self.regs.wordregs[regcx] = self.pop(machine);
            self.regs.wordregs[regax] = self.pop(machine);
        }
    }
    pub(super) fn x62(&mut self, machine: &mut MACHINE_t) {
        /* 62 BOUND Gv, Ev (80186+) */
        self.modregrm(machine);
        self.calculate_effective_address(self.rm);
        if Self::signext32(self.reg16(self.reg) as i16)
            < Self::signext32(
                Self::mem16(machine, (self.ea >> 4) as u16, (self.ea & 15) as u16) as i16,
            )
        {
            self.intcall(machine, 5); //bounds check exception
        } else {
            self.ea = self.ea.wrapping_add(2);
            if Self::signext32((self.reg16(self.reg)) as i16)
                > Self::signext32(Self::mem16(
                    machine,
                    (self.ea >> 4) as u16,
                    (self.ea & 15) as u16,
                ) as i16)
            {
                self.intcall(machine, 5); //bounds check exception
            }
        }
    }
    #[inline]
    pub(super) fn x68(&mut self, machine: &mut MACHINE_t) {
        /* 68 PUSH Iv (80186+) */
        let v = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.push(machine, v);
        self.step_ip(2);
    }
    pub(super) fn x69(&mut self, machine: &mut MACHINE_t) {
        /* 69 IMUL Gv Ev Iv (80186+) */
        self.modregrm(machine);
        self.temp1 = self.readrm16(machine, self.rm) as u32;
        self.temp2 = Self::mem16(machine, self.segregs[regcs], self.ip) as u32;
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
    pub(super) fn x6A(&mut self, machine: &mut MACHINE_t) {
        /* 6A PUSH Ib (80186+) */
        let v = Self::mem8(machine, self.segregs[regcs], self.ip);
        self.push(machine, Self::signext(v) as u16);
        self.step_ip(1);
    }
    pub(super) fn x6B(&mut self, machine: &mut MACHINE_t) {
        /* 6B IMUL Gv Eb Ib (80186+) */
        self.modregrm(machine);
        self.temp1 = self.readrm16(machine, self.rm) as u32;
        self.temp2 =
            Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as i32 as u32;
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
    pub(super) fn x6C(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* 6E INSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = self.ports.read8(machine, self.regs.wordregs[regdx]);
            Self::set_mem8(machine, self.segregs[reges], self.regs.wordregs[regdi], z);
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
    pub(super) fn x6D(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* 6F INSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = self.ports.read8(machine, self.regs.wordregs[regdx]) as u16;
            Self::set_mem16(machine, self.segregs[reges], self.regs.wordregs[regdi], z);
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
    pub(super) fn x6E(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* 6E OUTSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let v = Self::mem8(machine, self.useseg, self.regs.wordregs[regsi]);
            self.ports.write8(machine, self.regs.wordregs[regdx], v);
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
    pub(super) fn x6F(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        /* 6F OUTSW */
        unsafe {
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let v = Self::mem16(machine, self.useseg, self.regs.wordregs[regsi]);
            self.ports.write16(machine, self.regs.wordregs[regdx], v);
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
    pub(super) fn x70(&mut self, machine: &mut MACHINE_t) {
        /* 70 JO Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x71(&mut self, machine: &mut MACHINE_t) {
        /* 71 JNO Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.of == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x72(&mut self, machine: &mut MACHINE_t) {
        /* 72 JB Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x73(&mut self, machine: &mut MACHINE_t) {
        /* 73 JNB Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x74(&mut self, machine: &mut MACHINE_t) {
        /* 74 JZ Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x75(&mut self, machine: &mut MACHINE_t) {
        /* 75 JNZ Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x76(&mut self, machine: &mut MACHINE_t) {
        /* 76 JBE Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf != 0 || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x77(&mut self, machine: &mut MACHINE_t) {
        /* 77 JA Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.cf == 0 && self.zf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x78(&mut self, machine: &mut MACHINE_t) {
        /* 78 JS Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x79(&mut self, machine: &mut MACHINE_t) {
        /* 79 JNS Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7A(&mut self, machine: &mut MACHINE_t) {
        /* 7A JPE Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7B(&mut self, machine: &mut MACHINE_t) {
        /* 7B JPO Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.pf == 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7C(&mut self, machine: &mut MACHINE_t) {
        /* 7C JL Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7D(&mut self, machine: &mut MACHINE_t) {
        /* 7D JGE Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf == self.of {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7E(&mut self, machine: &mut MACHINE_t) {
        /* 7E JLE Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.sf != self.of || self.zf != 0 {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    #[inline]
    pub(super) fn x7F(&mut self, machine: &mut MACHINE_t) {
        /* 7F JG Jb */
        self.temp16 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        if self.zf == 0 && (self.sf == self.of) {
            self.ip = self.ip.wrapping_add(self.temp16);
        }
    }
    pub(super) fn x8082(&mut self, machine: &mut MACHINE_t) {
        /* 80/82 GRP1 Eb Ib */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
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
            self.writerm8(machine, self.rm, self.res8);
        }
    }
    pub(super) fn x8183(&mut self, machine: &mut MACHINE_t) {
        /* 81 GRP1 Ev Iv / 83 GRP1 Ev Ib */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        if self.opcode == 0x81 {
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
        } else {
            self.oper2 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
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
            self.writerm16(machine, self.rm, self.res16);
        }
    }
    #[inline]
    pub(super) fn x84(&mut self, machine: &mut MACHINE_t) {
        /* 84 TEST Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(machine, self.rm);
        self.flag_log8(self.oper1b & self.oper2b);
    }
    #[inline]
    pub(super) fn x85(&mut self, machine: &mut MACHINE_t) {
        /* 85 TEST Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(machine, self.rm);
        self.flag_log16(self.oper1 & self.oper2);
    }
    #[inline]
    pub(super) fn x86(&mut self, machine: &mut MACHINE_t) {
        /* 86 XCHG Gb Eb */
        self.modregrm(machine);
        self.oper1b = self.reg8(self.reg);
        let v = self.readrm8(machine, self.rm) as u16;
        self.set_reg8(self.reg, v);
        self.writerm8(machine, self.rm, self.oper1b);
    }
    #[inline]
    pub(super) fn x87(&mut self, machine: &mut MACHINE_t) {
        /* 87 XCHG Gv Ev */
        self.modregrm(machine);
        self.oper1 = self.reg16(self.reg);
        let v = self.readrm16(machine, self.rm);
        self.set_reg16(self.reg, v);
        self.writerm16(machine, self.rm, self.oper1);
    }
    #[inline]
    pub(super) fn x88(&mut self, machine: &mut MACHINE_t) {
        /* 88 MOV Eb Gb */
        self.modregrm(machine);
        let v = self.reg8(self.reg);
        self.writerm8(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn x89(&mut self, machine: &mut MACHINE_t) {
        /* 89 MOV Ev Gv */
        self.modregrm(machine);
        self.writerm16(machine, self.rm, self.reg16(self.reg));
    }
    #[inline]
    pub(super) fn x8A(&mut self, machine: &mut MACHINE_t) {
        /* 8A MOV Gb Eb */
        self.modregrm(machine);
        let v = self.readrm8(machine, self.rm) as u16;
        self.set_reg8(self.reg, v);
    }
    #[inline]
    pub(super) fn x8B(&mut self, machine: &mut MACHINE_t) {
        /* 8B MOV Gv Ev */
        self.modregrm(machine);
        let v = self.readrm16(machine, self.rm);
        self.set_reg16(self.reg, v);
    }
    #[inline]
    pub(super) fn x8C(&mut self, machine: &mut MACHINE_t) {
        /* 8C MOV Ew Sw */
        self.modregrm(machine);
        self.writerm16(machine, self.rm, self.segreg(self.reg));
    }
    #[inline]
    pub(super) fn x8D(&mut self, machine: &mut MACHINE_t) {
        /* 8D LEA Gv M */
        self.modregrm(machine);
        self.calculate_effective_address(self.rm);
        self.set_reg16(self.reg, (self.ea as u32 - Self::segbase(self.useseg)) as u16);
    }
    #[inline]
    pub(super) fn x8E(&mut self, machine: &mut MACHINE_t) {
        /* 8E MOV Sw Ew */
        self.modregrm(machine);
        let v = self.readrm16(machine, self.rm);
        self.set_segreg(self.reg, v);
    }
    #[inline]
    pub(super) fn x8F(&mut self, machine: &mut MACHINE_t) {
        /* 8F POP Ev */
        self.modregrm(machine);
        let v = self.pop(machine);
        self.writerm16(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn x91(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 91 XCHG eCX eAX */
            self.oper1 = self.regs.wordregs[regcx];
            self.regs.wordregs[regcx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x92(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 92 XCHG eDX eAX */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regdx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x93(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 93 XCHG eBX eAX */
            self.oper1 = self.regs.wordregs[regbx];
            self.regs.wordregs[regbx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x94(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 94 XCHG eSP eAX */
            self.oper1 = self.regs.wordregs[regsp];
            self.regs.wordregs[regsp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x95(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 95 XCHG eBP eAX */
            self.oper1 = self.regs.wordregs[regbp];
            self.regs.wordregs[regbp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x96(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 96 XCHG eSI eAX */
            self.oper1 = self.regs.wordregs[regsi];
            self.regs.wordregs[regsi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x97(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 97 XCHG eDI eAX */
            self.oper1 = self.regs.wordregs[regdi];
            self.regs.wordregs[regdi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn x98(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x99(&mut self, machine: &mut MACHINE_t) {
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
    pub(super) fn x9A(&mut self, machine: &mut MACHINE_t) {
        /* 9A CALL Ap */
        self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(machine, self.segregs[regcs]);
        self.push(machine, self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
    }
    #[inline]
    pub(super) fn x9D(&mut self, machine: &mut MACHINE_t) {
        /* 9D POPF */
        self.temp16 = self.pop(machine);
        self.perse_flags_word(self.temp16);
    }
    #[inline]
    pub(super) fn x9E(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 9E SAHF */
            self.perse_flags_word(
                (self.build_flags_word() & 0xFF00) | self.regs.byteregs[regah] as u16,
            );
        }
    }
    #[inline]
    pub(super) fn x9F(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* 9F LAHF */
            self.regs.byteregs[regah] = (self.build_flags_word() & 0xFF) as u8;
        }
    }
    #[inline]
    pub(super) fn xA0(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A0 MOV self.regs.byteregs[regal] Ob */
            let y = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.regs.byteregs[regal] = Self::mem8(machine, self.useseg, y);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xA1(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A1 MOV self.regs.wordregs[regax] Ov */
            let y = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.oper1 = Self::mem16(machine, self.useseg, y);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn xA2(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A2 MOV Ob self.regs.byteregs[regal] */
            let y = Self::mem16(machine, self.segregs[regcs], self.ip);
            Self::set_mem8(machine, self.useseg, y, self.regs.byteregs[regal]);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xA3(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A3 MOV Ov self.regs.wordregs[regax] */
            let y = Self::mem16(machine, self.segregs[regcs], self.ip);
            Self::set_mem16(machine, self.useseg, y, self.regs.wordregs[regax]);
            self.step_ip(2);
        }
    }
    pub(super) fn xA4(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* A4 MOVSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = Self::mem8(machine, self.useseg, self.regs.wordregs[regsi]);
            Self::set_mem8(machine, self.segregs[reges], self.regs.wordregs[regdi], z);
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
    pub(super) fn xA5(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* A5 MOVSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = Self::mem16(machine, self.useseg, self.regs.wordregs[regsi]);
            Self::set_mem16(machine, self.segregs[reges], self.regs.wordregs[regdi], z);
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
    pub(super) fn xA6(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* A6 CMPSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = Self::mem8(machine, self.useseg, self.regs.wordregs[regsi]);
            self.oper2b = Self::mem8(machine, self.segregs[reges], self.regs.wordregs[regdi]);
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
    pub(super) fn xA7(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* A7 CMPSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = Self::mem16(machine, self.useseg, self.regs.wordregs[regsi]);
            self.oper2 = Self::mem16(machine, self.segregs[reges], self.regs.wordregs[regdi]);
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
    pub(super) fn xA8(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A8 TEST self->regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_log8(self.oper1b & self.oper2b);
        }
    }
    #[inline]
    pub(super) fn xA9(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* A9 TEST eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_log16(self.oper1 & self.oper2);
        }
    }
    pub(super) fn xAA(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            Self::set_mem8(
                machine,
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
    pub(super) fn xAB(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* AB STOSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            Self::set_mem16(
                machine,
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
    pub(super) fn xAC(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* AC LODSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.regs.byteregs[regal] =
                Self::mem8(machine, self.useseg, self.regs.wordregs[regsi]);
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
    pub(super) fn xAD(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* AD LODSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = Self::mem16(machine, self.useseg, self.regs.wordregs[regsi]);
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
    pub(super) fn xAE(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* AE SCASB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = Self::mem8(machine, self.segregs[reges], self.regs.wordregs[regdi]);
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
    pub(super) fn xAF(&mut self, machine: &mut MACHINE_t, loopcount: &mut u32) {
        unsafe {
            /* AF SCASW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = Self::mem16(machine, self.segregs[reges], self.regs.wordregs[regdi]);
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
    pub(super) fn xB0(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B0 MOV self.regs.byteregs[regal] Ib */
            self.regs.byteregs[regal] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB1(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B1 MOV self.regs.byteregs[regcl] Ib */
            self.regs.byteregs[regcl] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB2(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B2 MOV self.regs.byteregs[regdl] Ib */
            self.regs.byteregs[regdl] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB3(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B3 MOV self.regs.byteregs[regbl] Ib */
            self.regs.byteregs[regbl] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB4(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B4 MOV self.regs.byteregs[regah] Ib */
            self.regs.byteregs[regah] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB5(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B5 MOV self.regs.byteregs[regch] Ib */
            self.regs.byteregs[regch] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB6(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B6 MOV self.regs.byteregs[regdh] Ib */
            self.regs.byteregs[regdh] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB7(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B7 MOV self.regs.byteregs[regbh] Ib */
            self.regs.byteregs[regbh] = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
        }
    }
    #[inline]
    pub(super) fn xB8(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B8 MOV eAX Iv */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn xB9(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* B9 MOV eCX Iv */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regcx] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn xBA(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BA MOV eDX Iv */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regdx] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn xBB(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BB MOV eBX Iv */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regbx] = self.oper1;
        }
    }
    #[inline]
    pub(super) fn xBC(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BC MOV eSP Iv */
            self.regs.wordregs[regsp] = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xBD(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BD MOV eBP Iv */
            self.regs.wordregs[regbp] = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xBE(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BE MOV eSI Iv */
            self.regs.wordregs[regsi] = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xBF(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* BF MOV eDI Iv */
            self.regs.wordregs[regdi] = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
        }
    }
    #[inline]
    pub(super) fn xC0(&mut self, machine: &mut MACHINE_t) {
        /* C0 GRP2 byte imm8 (80186+) */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = Self::mem8(machine, self.segregs[regcs], self.ip);
        self.step_ip(1);
        let v = self.op_grp2_8(self.oper2b);
        self.writerm8(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn xC1(&mut self, machine: &mut MACHINE_t) {
        /* C1 GRP2 word imm8 (80186+) */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.oper2 = Self::mem8(machine, self.segregs[regcs], self.ip) as u16;
        self.step_ip(1);
        let v = self.op_grp2_16(self.oper2 as u8);
        self.writerm16(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn xC2(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* C2 RET Iw */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.ip = self.pop(machine);
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1);
        }
    }
    pub(super) fn xC4(&mut self, machine: &mut MACHINE_t) {
        /* C4 LES Gv Mp */
        self.modregrm(machine);
        self.calculate_effective_address(self.rm);
        let v1 = machine.read_memmap(self.ea);
        let v2 = machine.read_memmap(self.ea.wrapping_add(1));
        self.set_reg16(
            self.reg,
            (v2 as u16).wrapping_mul(256).wrapping_add(v1 as u16),
        );
        let v3 = machine.read_memmap(self.ea.wrapping_add(2));
        let v4 = machine.read_memmap(self.ea.wrapping_add(3));
        self.segregs[reges] = (v4 as u16).wrapping_mul(256).wrapping_add(v3 as u16);
    }
    pub(super) fn xC5(&mut self, machine: &mut MACHINE_t) {
        /* LDS Gv Mp */
        self.modregrm(machine);
        self.calculate_effective_address(self.rm);
        let v1 = machine.read_memmap(self.ea.wrapping_add(1)) as u16;
        let v2 = machine.read_memmap(self.ea) as u16;
        self.set_reg16(self.reg, v1.wrapping_mul(256).wrapping_add(v2));
        let v3 = machine.read_memmap(self.ea.wrapping_add(3)) as u16;
        let v4 = machine.read_memmap(self.ea.wrapping_add(2)) as u16;
        self.segregs[regds] = v3.wrapping_mul(256).wrapping_add(v4);
    }
    #[inline]
    pub(super) fn xC6(&mut self, machine: &mut MACHINE_t) {
        /* MOV Eb Ib */
        self.modregrm(machine);
        let v = Self::mem8(machine, self.segregs[regcs], self.ip);
        self.writerm8(machine, self.rm, v);
        self.step_ip(1);
    }
    #[inline]
    pub(super) fn xC7(&mut self, machine: &mut MACHINE_t) {
        /* MOV Ev Iv */
        self.modregrm(machine);
        let v = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.writerm16(machine, self.rm, v);
        self.step_ip(2);
    }
    pub(super) fn xC8(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* ENTER (80186+) */
            self.stacksize = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.nestlev = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.push(machine, self.regs.wordregs[regbp]);
            self.frametemp = self.regs.wordregs[regsp];
            if self.nestlev != 0 {
                let mut temp16: u16 = 1;
                while temp16 < self.nestlev as u16 {
                    self.regs.wordregs[regbp] = self.regs.wordregs[regbp].wrapping_sub(2);
                    self.push(machine, self.regs.wordregs[regbp]);
                    temp16 = temp16.wrapping_add(1);
                }
                self.push(machine, self.frametemp); //cpu->regs.wordregs[regsp]);
            }
            self.regs.wordregs[regbp] = self.frametemp;
            self.regs.wordregs[regsp] = self.regs.wordregs[regbp].wrapping_sub(self.stacksize);
        }
    }
    #[inline]
    pub(super) fn xC9(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* LEAVE (80186+) */
            self.regs.wordregs[regsp] = self.regs.wordregs[regbp];
            self.regs.wordregs[regbp] = self.pop(machine);
        }
    }
    #[inline]
    pub(super) fn xCA(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* RETF Iw */
            self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
            self.ip = self.pop(machine);
            self.segregs[regcs] = self.pop(machine) as u16;
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1 as u16);
        }
    }
    #[inline]
    pub(super) fn xCB(&mut self, machine: &mut MACHINE_t) {
        /* RETF */
        self.ip = self.pop(machine);
        self.segregs[regcs] = self.pop(machine) as u16;
    }
    #[inline]
    pub(super) fn xCD(&mut self, machine: &mut MACHINE_t) {
        /* INT Ib */
        self.oper1b = Self::mem8(machine, self.segregs[regcs], self.ip);
        self.step_ip(1);
        self.intcall(machine, self.oper1b);
    }
    #[inline]
    pub(super) fn xCE(&mut self, machine: &mut MACHINE_t) {
        /* INTO */
        if self.of != 0 {
            self.intcall(machine, 4);
        }
    }
    #[inline]
    pub(super) fn xCF(&mut self, machine: &mut MACHINE_t) {
        /* IRET */
        self.ip = self.pop(machine);
        self.segregs[regcs] = self.pop(machine) as u16;
        let v = self.pop(machine);
        self.perse_flags_word(v);
    }
    #[inline]
    pub(super) fn xD0(&mut self, machine: &mut MACHINE_t) {
        /* GRP2 Eb 1 */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        let v = self.op_grp2_8(1);
        self.writerm8(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn xD1(&mut self, machine: &mut MACHINE_t) {
        /* GRP2 Ev 1 */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        let v = self.op_grp2_16(1);
        self.writerm16(machine, self.rm, v);
    }
    #[inline]
    pub(super) fn xD2(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* GRP2 Eb cpu->regs.byteregs[regcl] */
            self.modregrm(machine);
            self.oper1b = self.readrm8(machine, self.rm);
            let v = self.op_grp2_8(self.regs.byteregs[regcl]);
            self.writerm8(machine, self.rm, v);
        }
    }
    #[inline]
    pub(super) fn xD3(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* GRP2 Ev cpu->regs.byteregs[regcl] */
            self.modregrm(machine);
            self.oper1 = self.readrm16(machine, self.rm);
            let v = self.op_grp2_16(self.regs.byteregs[regcl]);
            self.writerm16(machine, self.rm, v);
        }
    }
    pub(super) fn xD4(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* AAM I0 */
            self.oper1 = Self::mem8(machine, self.segregs[regcs], self.ip) as u16;
            self.step_ip(1);
            if self.oper1 == 0 {
                self.intcall(machine, 0);
            } /* division by zero */
            self.regs.byteregs[regah] = (self.regs.byteregs[regal] as u16 / self.oper1) as u8;
            self.regs.byteregs[regal] = (self.regs.byteregs[regal] as u16 % self.oper1) as u8;
            self.flag_szp16(self.regs.wordregs[regax]);
        }
    }
    pub(super) fn xD5(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* AAD I0 */
            self.oper1 = Self::mem8(machine, self.segregs[regcs], self.ip) as u16;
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
    pub(super) fn xD7(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* XLAT */
            self.regs.byteregs[regal] = machine.read_memmap(
                self.useseg as u32 * 16
                    + self.regs.wordregs[regbx] as u32
                    + self.regs.byteregs[regal] as u32,
            );
        }
    }
    #[inline]
    pub(super) fn xE0(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* LOOPNZ Jb */
            self.temp16 =
                Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf == 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub(super) fn xE1(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* LOOPZ Jb */
            self.temp16 =
                Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf != 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub(super) fn xE2(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* LOOP Jb */
            self.temp16 =
                Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if self.regs.wordregs[regcx] != 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub(super) fn xE3(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* JCXZ Jb */
            self.temp16 =
                Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            if self.regs.wordregs[regcx] == 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
            }
        }
    }
    #[inline]
    pub(super) fn xE4(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* IN self.regs.byteregs[regal] Ib */
            self.oper1b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.byteregs[regal] = self.ports.read8(machine, self.oper1b as u16);
        }
    }
    #[inline]
    pub(super) fn xE5(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* IN eAX Ib */
            self.oper1b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.wordregs[regax] = self.ports.read16(machine, self.oper1b as u16);
        }
    }
    #[inline]
    pub(super) fn xE6(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* OUT Ib self.regs.byteregs[regal] */
            self.oper1b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.ports
                .write8(machine, self.oper1b as u16, self.regs.byteregs[regal]);
        }
    }
    #[inline]
    pub(super) fn xE7(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* OUT Ib eAX */
            self.oper1b = Self::mem8(machine, self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.ports
                .write16(machine, self.oper1b as u16, self.regs.wordregs[regax]);
        }
    }
    #[inline]
    pub(super) fn xE8(&mut self, machine: &mut MACHINE_t) {
        /* CALL Jv */
        self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(machine, self.ip);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub(super) fn xE9(&mut self, machine: &mut MACHINE_t) {
        /* JMP Jv */
        self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub(super) fn xEA(&mut self, machine: &mut MACHINE_t) {
        /* JMP Ap */
        self.oper1 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = Self::mem16(machine, self.segregs[regcs], self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
    }
    #[inline]
    pub(super) fn xEB(&mut self, machine: &mut MACHINE_t) {
        /* JMP Jb */
        self.oper1 = Self::signext(Self::mem8(machine, self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        self.ip = self.ip.wrapping_add(self.oper1);
    }
    #[inline]
    pub(super) fn xEC(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* IN self.regs.byteregs[regal] regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.byteregs[regal] = self.ports.read8(machine, self.oper1);
        }
    }
    #[inline]
    pub(super) fn xED(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* IN eAX regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regax] = self.ports.read16(machine, self.oper1);
        }
    }
    #[inline]
    pub(super) fn xEE(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* OUT regdx self.regs.byteregs[regal] */
            self.oper1 = self.regs.wordregs[regdx];
            self.ports
                .write8(machine, self.oper1, self.regs.byteregs[regal]);
        }
    }
    #[inline]
    pub(super) fn xEF(&mut self, machine: &mut MACHINE_t) {
        unsafe {
            /* OUT regdx eAX */
            self.oper1 = self.regs.wordregs[regdx];
            self.ports
                .write16(machine, self.oper1, self.regs.wordregs[regax]);
        }
    }
    #[inline]
    pub(super) fn xF6(&mut self, machine: &mut MACHINE_t) {
        /* GRP3a Eb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.op_grp3_8(machine);
        if (self.reg > 1) && (self.reg < 4) {
            self.writerm8(machine, self.rm, self.res8);
        }
    }
    #[inline]
    pub(super) fn xF7(&mut self, machine: &mut MACHINE_t) {
        /* GRP3b Ev */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.op_grp3_16(machine);
        if (self.reg > 1) && (self.reg < 4) {
            self.writerm16(machine, self.rm, self.res16);
        }
    }
    pub(super) fn xFE(&mut self, machine: &mut MACHINE_t) {
        /* GRP4 Eb */
        self.modregrm(machine);
        self.oper1b = self.readrm8(machine, self.rm);
        self.oper2b = 1;
        if self.reg == 0 {
            self.tempcf = self.cf;
            self.res8 = self.oper1b.wrapping_add(self.oper2b);
            self.flag_add8(self.oper1b, self.oper2b);
            self.cf = self.tempcf;
            self.writerm8(machine, self.rm, self.res8);
        } else {
            self.tempcf = self.cf;
            self.res8 = self.oper1b.wrapping_sub(self.oper2b);
            self.flag_sub8(self.oper1b, self.oper2b);
            self.cf = self.tempcf;
            self.writerm8(machine, self.rm, self.res8);
        }
    }
    #[inline]
    pub(super) fn xFF(&mut self, machine: &mut MACHINE_t) {
        /* GRP5 Ev */
        self.modregrm(machine);
        self.oper1 = self.readrm16(machine, self.rm);
        self.op_grp5(machine);
    }
}

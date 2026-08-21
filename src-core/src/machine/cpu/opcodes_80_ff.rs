#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use super::cpu_state::{
    regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regcx, regdh, regdi,
    regdl, regds, regdx, reges, regsi, regsp, Cpu,
};
use crate::machine::{
    cpu::{TimingType, CYCLES_80186},
    data_bus::DataBus,
};

impl Cpu {
    pub fn x8082(&mut self, databus: &mut DataBus) {
        /* 80/82 GRP1 Eb Ib */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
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
        if self.mode == 0b11 {
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        } else if self.reg == 7 {
            self.add_cycles(CYCLES_80186[TimingType::AluMi8Ro as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::AluMi8 as usize]);
        }
    }
    pub fn x81(&mut self, databus: &mut DataBus) {
        /* 81 GRP1 Ev Iv */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        match self.reg {
            0 => self.op_add16(),
            1 => self.op_or16(),
            2 => self.op_adc16(),
            3 => self.op_sbb16(),
            4 => self.op_and16(),
            5 => self.op_sub16(),
            6 => self.op_xor16(),
            7 => self.flag_sub16(self.oper1, self.oper2),
            _ => {}
        }
        if self.reg < 7 {
            self.writerm16(databus, self.rm, self.res16);
        }
        if self.mode == 0b11 {
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        } else if self.reg == 7 {
            self.add_cycles(CYCLES_80186[TimingType::AluMi16Ro as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::AluMi16 as usize]);
        }
    }
    pub fn x83(&mut self, databus: &mut DataBus) {
        /* 83 GRP1 Ev Ib */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        match self.reg {
            0 => self.op_add16(),
            1 => self.op_or16(),
            2 => self.op_adc16(),
            3 => self.op_sbb16(),
            4 => self.op_and16(),
            5 => self.op_sub16(),
            6 => self.op_xor16(),
            7 => self.flag_sub16(self.oper1, self.oper2),
            _ => {}
        }
        if self.reg < 7 {
            self.writerm16(databus, self.rm, self.res16);
        }
        if self.mode == 0b11 {
            self.add_cycles(CYCLES_80186[TimingType::AluR16i8 as usize]);
        } else if self.reg == 7 {
            self.add_cycles(CYCLES_80186[TimingType::AluM16i8Ro as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::AluM16i8 as usize]);
        }
    }
    #[inline]
    pub fn x84(&mut self, databus: &mut DataBus) {
        /* 84 TEST Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        self.oper2b = self.readrm8(databus, self.rm);
        self.flag_log8(self.oper1b & self.oper2b);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr8 as usize],
            CYCLES_80186[TimingType::AluRm8 as usize],
        );
    }
    #[inline]
    pub fn x85(&mut self, databus: &mut DataBus) {
        /* 85 TEST Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        self.oper2 = self.readrm16(databus, self.rm);
        self.flag_log16(self.oper1 & self.oper2);
        self.add_cycles_m(
            CYCLES_80186[TimingType::AluRr16 as usize],
            CYCLES_80186[TimingType::AluRm16 as usize],
        );
    }
    #[inline]
    pub fn x86(&mut self, databus: &mut DataBus) {
        /* 86 XCHG Gb Eb */
        self.modregrm(databus);
        self.oper1b = self.reg8(self.reg);
        let v = self.readrm8(databus, self.rm) as u16;
        self.set_reg8(self.reg, v);
        self.writerm8(databus, self.rm, self.oper1b);
        self.add_cycles_m(
            CYCLES_80186[TimingType::XchgRr8 as usize],
            CYCLES_80186[TimingType::XchgRm8 as usize],
        );
    }
    #[inline]
    pub fn x87(&mut self, databus: &mut DataBus) {
        /* 87 XCHG Gv Ev */
        self.modregrm(databus);
        self.oper1 = self.reg16(self.reg);
        let v = self.readrm16(databus, self.rm);
        self.set_reg16(self.reg, v);
        self.writerm16(databus, self.rm, self.oper1);
        self.add_cycles_m(
            CYCLES_80186[TimingType::XchgRr16 as usize],
            CYCLES_80186[TimingType::XchgRm16 as usize],
        );
    }
    #[inline]
    pub fn x88(&mut self, databus: &mut DataBus) {
        /* 88 MOV Eb Gb */
        self.modregrm(databus);
        let v = self.reg8(self.reg);
        self.writerm8(databus, self.rm, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRr8 as usize],
            CYCLES_80186[TimingType::MovMr8 as usize],
        );
    }
    #[inline]
    pub fn x89(&mut self, databus: &mut DataBus) {
        /* 89 MOV Ev Gv */
        self.modregrm(databus);
        self.writerm16(databus, self.rm, self.reg16(self.reg));
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRr16 as usize],
            CYCLES_80186[TimingType::MovMr16 as usize],
        );
    }
    #[inline]
    pub fn x8A(&mut self, databus: &mut DataBus) {
        /* 8A MOV Gb Eb */
        self.modregrm(databus);
        let v = self.readrm8(databus, self.rm) as u16;
        self.set_reg8(self.reg, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRr8 as usize],
            CYCLES_80186[TimingType::MovRm8 as usize],
        );
    }
    #[inline]
    pub fn x8B(&mut self, databus: &mut DataBus) {
        /* 8B MOV Gv Ev */
        self.modregrm(databus);
        let v = self.readrm16(databus, self.rm);
        self.set_reg16(self.reg, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRr16 as usize],
            CYCLES_80186[TimingType::MovRm16 as usize],
        );
    }
    #[inline]
    pub fn x8C(&mut self, databus: &mut DataBus) {
        /* 8C MOV Ew Sw */
        self.modregrm(databus);
        self.writerm16(databus, self.rm, self.segreg(self.reg));
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRs as usize],
            CYCLES_80186[TimingType::MovMs as usize],
        );
    }
    #[inline]
    pub fn x8D(&mut self, databus: &mut DataBus) {
        /* 8D LEA Gv M */
        self.modregrm(databus);
        self.calculate_effective_address(self.rm);
        self.set_reg16(
            self.reg,
            (self.ea.wrapping_sub(Self::segbase(self.useseg))) as u16,
        );
        self.add_cycles(CYCLES_80186[TimingType::Lea as usize]);
    }
    #[inline]
    pub fn x8E(&mut self, databus: &mut DataBus) {
        /* 8E MOV Sw Ew */
        self.modregrm(databus);
        let v = self.readrm16(databus, self.rm);
        self.set_segreg(self.reg, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovSr as usize],
            CYCLES_80186[TimingType::MovSm as usize],
        );
    }
    #[inline]
    pub fn x8F(&mut self, databus: &mut DataBus) {
        /* 8F POP Ev */
        self.modregrm(databus);
        let v = self.pop(databus);
        self.writerm16(databus, self.rm, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::PopR16 as usize],
            CYCLES_80186[TimingType::PopM16 as usize],
        );
    }
    #[inline]
    pub fn x90(&mut self) {
        /* 90 NOP */
        self.add_cycles(CYCLES_80186[TimingType::Nop as usize]);
    }
    #[inline]
    pub fn x91(&mut self) {
        unsafe {
            /* 91 XCHG eCX eAX */
            self.oper1 = self.regs.wordregs[regcx];
            self.regs.wordregs[regcx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x92(&mut self) {
        unsafe {
            /* 92 XCHG eDX eAX */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regdx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x93(&mut self) {
        unsafe {
            /* 93 XCHG eBX eAX */
            self.oper1 = self.regs.wordregs[regbx];
            self.regs.wordregs[regbx] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x94(&mut self) {
        unsafe {
            /* 94 XCHG eSP eAX */
            self.oper1 = self.regs.wordregs[regsp];
            self.regs.wordregs[regsp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x95(&mut self) {
        unsafe {
            /* 95 XCHG eBP eAX */
            self.oper1 = self.regs.wordregs[regbp];
            self.regs.wordregs[regbp] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x96(&mut self) {
        unsafe {
            /* 96 XCHG eSI eAX */
            self.oper1 = self.regs.wordregs[regsi];
            self.regs.wordregs[regsi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
        }
    }
    #[inline]
    pub fn x97(&mut self) {
        unsafe {
            /* 97 XCHG eDI eAX */
            self.oper1 = self.regs.wordregs[regdi];
            self.regs.wordregs[regdi] = self.regs.wordregs[regax];
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::XchgAr16 as usize]);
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
            self.add_cycles(CYCLES_80186[TimingType::Cbw as usize]);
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
            self.add_cycles(CYCLES_80186[TimingType::Cwd as usize]);
        }
    }
    #[inline]
    pub fn x9A(&mut self, databus: &mut DataBus) {
        /* 9A CALL Ap */
        self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(databus, self.segregs[regcs]);
        self.push(databus, self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
        self.add_cycles(CYCLES_80186[TimingType::CallFar as usize]);
    }
    #[inline]
    pub fn x9B(&mut self) {
        /* 9B WAIT */
        self.add_cycles(CYCLES_80186[TimingType::Wait as usize]);
    }
    #[inline]
    pub fn x9C(&mut self, databus: &mut DataBus) {
        /* 9C PUSHF */
        self.push(databus, self.build_flags_word());
        self.add_cycles(CYCLES_80186[TimingType::Pushf as usize]);
    }
    #[inline]
    pub fn x9D(&mut self, databus: &mut DataBus) {
        /* 9D POPF */
        self.temp16 = self.pop(databus);
        self.perse_flags_word(self.temp16);
        self.add_cycles(CYCLES_80186[TimingType::Popf as usize]);
    }
    #[inline]
    pub fn x9E(&mut self) {
        unsafe {
            /* 9E SAHF */
            self.perse_flags_word(
                (self.build_flags_word() & 0xFF00) | self.regs.byteregs[regah] as u16,
            );
            self.add_cycles(CYCLES_80186[TimingType::Sahf as usize]);
        }
    }
    #[inline]
    pub fn x9F(&mut self) {
        unsafe {
            /* 9F LAHF */
            self.regs.byteregs[regah] = (self.build_flags_word() & 0xFF) as u8;
            self.add_cycles(CYCLES_80186[TimingType::Lahf as usize]);
        }
    }
    #[inline]
    pub fn xA0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A0 MOV self.regs.byteregs[regal] Ob */
            let y = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.regs.byteregs[regal] = databus.read_segment_u8(self.useseg, y);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovAm8 as usize]);
        }
    }
    #[inline]
    pub fn xA1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A1 MOV self.regs.wordregs[regax] Ov */
            let y = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.oper1 = databus.read_segment_u16(self.useseg, y);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::MovAm16 as usize]);
        }
    }
    #[inline]
    pub fn xA2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A2 MOV Ob self.regs.byteregs[regal] */
            let y = databus.read_segment_u16(self.segregs[regcs], self.ip);
            databus.write_segment_u8(self.useseg, y, self.regs.byteregs[regal]);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovMa8 as usize]);
        }
    }
    #[inline]
    pub fn xA3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A3 MOV Ov self.regs.wordregs[regax] */
            let y = databus.read_segment_u16(self.segregs[regcs], self.ip);
            databus.write_segment_u16(self.useseg, y, self.regs.wordregs[regax]);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovMa16 as usize]);
        }
    }
    pub fn xA4(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A4 MOVSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_segment_u8(self.useseg, self.regs.wordregs[regsi]);
            databus.write_segment_u8(self.segregs[reges], self.regs.wordregs[regdi], z);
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
            self.add_cycles(CYCLES_80186[TimingType::Movs8 as usize]);
        }
    }
    pub fn xA5(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A5 MOVSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            let z = databus.read_segment_u16(self.useseg, self.regs.wordregs[regsi]);
            databus.write_segment_u16(self.segregs[reges], self.regs.wordregs[regdi], z);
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
            self.add_cycles(CYCLES_80186[TimingType::Movs16 as usize]);
        }
    }
    pub fn xA6(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A6 CMPSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = databus.read_segment_u8(self.useseg, self.regs.wordregs[regsi]);
            self.oper2b = databus.read_segment_u8(self.segregs[reges], self.regs.wordregs[regdi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Cmps8 as usize]);
        }
    }
    pub fn xA7(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* A7 CMPSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = databus.read_segment_u16(self.useseg, self.regs.wordregs[regsi]);
            self.oper2 = databus.read_segment_u16(self.segregs[reges], self.regs.wordregs[regdi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Cmps16 as usize]);
        }
    }
    #[inline]
    pub fn xA8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A8 TEST self->regs.byteregs[regal] Ib */
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.flag_log8(self.oper1b & self.oper2b);
            self.add_cycles(CYCLES_80186[TimingType::AluRi8 as usize]);
        }
    }
    #[inline]
    pub fn xA9(&mut self, databus: &mut DataBus) {
        unsafe {
            /* A9 TEST eAX Iv */
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.flag_log16(self.oper1 & self.oper2);
            self.add_cycles(CYCLES_80186[TimingType::AluRi16 as usize]);
        }
    }
    pub fn xAA(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            databus.write_segment_u8(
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
            self.add_cycles(CYCLES_80186[TimingType::Stos8 as usize]);
        }
    }
    pub fn xAB(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AB STOSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            databus.write_segment_u16(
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
            self.add_cycles(CYCLES_80186[TimingType::Stos16 as usize]);
        }
    }
    pub fn xAC(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AC LODSB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.regs.byteregs[regal] =
                databus.read_segment_u8(self.useseg, self.regs.wordregs[regsi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Lods8 as usize]);
        }
    }
    pub fn xAD(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AD LODSW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = databus.read_segment_u16(self.useseg, self.regs.wordregs[regsi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Lods16 as usize]);
        }
    }
    pub fn xAE(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AE SCASB */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1b = self.regs.byteregs[regal];
            self.oper2b = databus.read_segment_u8(self.segregs[reges], self.regs.wordregs[regdi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Scas8 as usize]);
        }
    }
    pub fn xAF(&mut self, databus: &mut DataBus, loopcount: &mut u32) {
        unsafe {
            /* AF SCASW */
            if self.reptype != 0 && (self.regs.wordregs[regcx] == 0) {
                return;
            }
            self.oper1 = self.regs.wordregs[regax];
            self.oper2 = databus.read_segment_u16(self.segregs[reges], self.regs.wordregs[regdi]);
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
            self.add_cycles(CYCLES_80186[TimingType::Scas16 as usize]);
        }
    }
    #[inline]
    pub fn xB0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B0 MOV self.regs.byteregs[regal] Ib */
            self.regs.byteregs[regal] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B1 MOV self.regs.byteregs[regcl] Ib */
            self.regs.byteregs[regcl] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B2 MOV self.regs.byteregs[regdl] Ib */
            self.regs.byteregs[regdl] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B3 MOV self.regs.byteregs[regbl] Ib */
            self.regs.byteregs[regbl] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B4 MOV self.regs.byteregs[regah] Ib */
            self.regs.byteregs[regah] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B5 MOV self.regs.byteregs[regch] Ib */
            self.regs.byteregs[regch] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB6(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B6 MOV self.regs.byteregs[regdh] Ib */
            self.regs.byteregs[regdh] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B7 MOV self.regs.byteregs[regbh] Ib */
            self.regs.byteregs[regbh] = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.add_cycles(CYCLES_80186[TimingType::MovRi8 as usize]);
        }
    }
    #[inline]
    pub fn xB8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B8 MOV eAX Iv */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regax] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xB9(&mut self, databus: &mut DataBus) {
        unsafe {
            /* B9 MOV eCX Iv */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regcx] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBA(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BA MOV eDX Iv */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regdx] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBB(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BB MOV eBX Iv */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.regs.wordregs[regbx] = self.oper1;
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBC(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BC MOV eSP Iv */
            self.regs.wordregs[regsp] = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBD(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BD MOV eBP Iv */
            self.regs.wordregs[regbp] = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBE(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BE MOV eSI Iv */
            self.regs.wordregs[regsi] = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xBF(&mut self, databus: &mut DataBus) {
        unsafe {
            /* BF MOV eDI Iv */
            self.regs.wordregs[regdi] = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.add_cycles(CYCLES_80186[TimingType::MovRi16 as usize]);
        }
    }
    #[inline]
    pub fn xC0(&mut self, databus: &mut DataBus) {
        /* C0 GRP2 byte imm8 (80186+) */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        self.oper2b = databus.read_segment_u8(self.segregs[regcs], self.ip);
        self.step_ip(1);
        let v = self.op_grp2_8(self.oper2b);
        self.writerm8(databus, self.rm, v);
        let count = (self.oper2b & 0x1f) as u64;
        self.add_cycles_m(
            CYCLES_80186[TimingType::RotRegBase as usize],
            CYCLES_80186[TimingType::RotM8Base as usize],
        );
        self.add_cycles(CYCLES_80186[TimingType::RotRegBit as usize] * count);
    }
    #[inline]
    pub fn xC1(&mut self, databus: &mut DataBus) {
        /* C1 GRP2 word imm8 (80186+) */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        self.oper2 = databus.read_segment_u8(self.segregs[regcs], self.ip) as u16;
        self.step_ip(1);
        let v = self.op_grp2_16(self.oper2 as u8);
        self.writerm16(databus, self.rm, v);
        let count = (self.oper2 as u8 & 0x1f) as u64;
        self.add_cycles_m(
            CYCLES_80186[TimingType::RotRegBase as usize],
            CYCLES_80186[TimingType::RotM16Base as usize],
        );
        self.add_cycles(CYCLES_80186[TimingType::RotRegBit as usize] * count);
    }
    #[inline]
    pub fn xC2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* C2 RET Iw */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.ip = self.pop(databus);
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1);
            self.add_cycles(CYCLES_80186[TimingType::RetNearImm as usize]);
        }
    }
    #[inline]
    pub fn xC3(&mut self, databus: &mut DataBus) {
        /* C3 RET */
        let v = self.pop(databus);
        self.ip = v;
        self.add_cycles(CYCLES_80186[TimingType::RetNear as usize]);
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
        self.add_cycles(CYCLES_80186[TimingType::LoadPtr as usize]);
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
        self.add_cycles(CYCLES_80186[TimingType::LoadPtr as usize]);
    }
    #[inline]
    pub fn xC6(&mut self, databus: &mut DataBus) {
        /* MOV Eb Ib */
        self.modregrm(databus);
        let v = databus.read_segment_u8(self.segregs[regcs], self.ip);
        self.writerm8(databus, self.rm, v);
        self.step_ip(1);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRi8 as usize],
            CYCLES_80186[TimingType::MovMi8 as usize],
        );
    }
    #[inline]
    pub fn xC7(&mut self, databus: &mut DataBus) {
        /* MOV Ev Iv */
        self.modregrm(databus);
        let v = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.writerm16(databus, self.rm, v);
        self.step_ip(2);
        self.add_cycles_m(
            CYCLES_80186[TimingType::MovRi16 as usize],
            CYCLES_80186[TimingType::MovMi16 as usize],
        );
    }
    pub fn xC8(&mut self, databus: &mut DataBus) {
        unsafe {
            /* ENTER (80186+) */
            self.stacksize = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.step_ip(2);
            self.nestlev = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            let level = self.nestlev as u64;
            if level == 0 {
                self.add_cycles(CYCLES_80186[TimingType::Enter0 as usize]);
            } else if level == 1 {
                self.add_cycles(CYCLES_80186[TimingType::Enter1 as usize]);
            } else {
                self.add_cycles(CYCLES_80186[TimingType::EnterBase as usize]);
                self.add_cycles(CYCLES_80186[TimingType::EnterCount as usize] * level);
            }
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
        self.add_cycles(CYCLES_80186[TimingType::Leave as usize]);
    }
    #[inline]
    pub fn xCA(&mut self, databus: &mut DataBus) {
        unsafe {
            /* RETF Iw */
            self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
            self.ip = self.pop(databus);
            self.segregs[regcs] = self.pop(databus) as u16;
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(self.oper1 as u16);
        }
        self.add_cycles(CYCLES_80186[TimingType::RetFarImm as usize]);
    }
    #[inline]
    pub fn xCB(&mut self, databus: &mut DataBus) {
        /* RETF */
        self.ip = self.pop(databus);
        self.segregs[regcs] = self.pop(databus) as u16;
        self.add_cycles(CYCLES_80186[TimingType::RetFar as usize]);
    }
    #[inline]
    pub fn xCC(&mut self, databus: &mut DataBus) {
        /* INT 3 */
        self.intcall(databus, 3);
        self.add_cycles(CYCLES_80186[TimingType::Int3 as usize]);
    }
    #[inline]
    pub fn xCD(&mut self, databus: &mut DataBus) {
        /* INT Ib */
        self.oper1b = databus.read_segment_u8(self.segregs[regcs], self.ip);
        self.step_ip(1);
        self.intcall(databus, self.oper1b);
        self.add_cycles(CYCLES_80186[TimingType::IntImm as usize]);
    }
    #[inline]
    pub fn xCE(&mut self, databus: &mut DataBus) {
        /* INTO */
        if self.of != 0 {
            self.intcall(databus, 4);
            self.add_cycles(CYCLES_80186[TimingType::IntoT as usize]);
        } else {
            self.add_cycles(CYCLES_80186[TimingType::IntoNt as usize]);
        }
    }
    #[inline]
    pub fn xCF(&mut self, databus: &mut DataBus) {
        /* IRET */
        self.ip = self.pop(databus);
        self.segregs[regcs] = self.pop(databus) as u16;
        let v = self.pop(databus);
        self.perse_flags_word(v);
        self.add_cycles(CYCLES_80186[TimingType::Iret as usize]);
    }
    #[inline]
    pub fn xD0(&mut self, databus: &mut DataBus) {
        /* GRP2 Eb 1 */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        let v = self.op_grp2_8(1);
        self.writerm8(databus, self.rm, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::RotReg1 as usize],
            CYCLES_80186[TimingType::RotM8_1 as usize],
        );
    }
    #[inline]
    pub fn xD1(&mut self, databus: &mut DataBus) {
        /* GRP2 Ev 1 */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        let v = self.op_grp2_16(1);
        self.writerm16(databus, self.rm, v);
        self.add_cycles_m(
            CYCLES_80186[TimingType::RotReg1 as usize],
            CYCLES_80186[TimingType::RotM16_1 as usize],
        );
    }
    #[inline]
    pub fn xD2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* GRP2 Eb cpu->regs.byteregs[regcl] */
            self.modregrm(databus);
            self.oper1b = self.readrm8(databus, self.rm);
            let v = self.op_grp2_8(self.regs.byteregs[regcl]);
            self.writerm8(databus, self.rm, v);
            self.add_cycles_m(
                CYCLES_80186[TimingType::RotRegBase as usize],
                CYCLES_80186[TimingType::RotM8Base as usize],
            );
            self.add_cycles(
                CYCLES_80186[TimingType::RotRegBit as usize]
                    * ((self.regs.byteregs[regcl] & 0x1f) as u64),
            );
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
            self.add_cycles_m(
                CYCLES_80186[TimingType::RotRegBase as usize],
                CYCLES_80186[TimingType::RotM16Base as usize],
            );
            self.add_cycles(
                CYCLES_80186[TimingType::RotRegBit as usize]
                    * ((self.regs.byteregs[regcl] & 0x1f) as u64),
            );
        }
    }
    pub fn xD4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* AAM I0 */
            self.oper1 = databus.read_segment_u8(self.segregs[regcs], self.ip) as u16;
            self.step_ip(1);
            if self.oper1 == 0 {
                self.intcall(databus, 0);
            } /* division by zero */
            self.regs.byteregs[regah] = (self.regs.byteregs[regal] as u16 / self.oper1) as u8;
            self.regs.byteregs[regal] = (self.regs.byteregs[regal] as u16 % self.oper1) as u8;
            self.flag_szp16(self.regs.wordregs[regax]);
            self.add_cycles(CYCLES_80186[TimingType::Aam as usize]);
        }
    }
    pub fn xD5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* AAD I0 */
            self.oper1 = databus.read_segment_u8(self.segregs[regcs], self.ip) as u16;
            self.step_ip(1);
            let v1 = self.regs.byteregs[regah] as u16;
            let v2 = self.regs.byteregs[regal] as u16;
            self.regs.byteregs[regal] = (v1.wrapping_mul(self.oper1).wrapping_add(v2) & 255) as u8;
            self.regs.byteregs[regah] = 0;
            self.flag_szp16(v1.wrapping_mul(self.oper1).wrapping_add(v2));
            self.sf = 0;
            self.add_cycles(CYCLES_80186[TimingType::Aad as usize]);
        }
    }
    #[inline]
    pub fn xD6(&mut self) {
        /* SALC */
        unsafe {
            /* D6 XLAT on V20/V30, SALC on 8086/8088 */
            self.regs.byteregs[regal] = if self.cf == 1 { 0xFF } else { 0 };
            self.add_cycles(CYCLES_80186[TimingType::AluRr8 as usize]);
        }
    }
    #[inline]
    pub fn xD7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* XLAT */
            self.regs.byteregs[regal] = databus.read8(
                (self.useseg as u32)
                    .wrapping_mul(16)
                    .wrapping_add(self.regs.wordregs[regbx] as u32)
                    .wrapping_add(self.regs.byteregs[regal] as u32),
            );
            self.add_cycles(CYCLES_80186[TimingType::Xlat as usize]);
        }
    }
    #[inline]
    pub fn xD8_DF(&mut self, databus: &mut DataBus) {
        /* escape to x87 FPU (unsupported) */
        self.modregrm(databus);
        self.add_cycles(CYCLES_80186[TimingType::Nop as usize]);
    }
    #[inline]
    pub fn xE0(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOPNZ Jb */
            self.temp16 =
                Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf == 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
                self.add_cycles(CYCLES_80186[TimingType::LoopT as usize]);
            } else {
                self.add_cycles(CYCLES_80186[TimingType::LoopNt as usize]);
            }
        }
    }
    #[inline]
    pub fn xE1(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOPZ Jb */
            self.temp16 =
                Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if (self.regs.wordregs[regcx] != 0) && (self.zf != 0) {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
                self.add_cycles(CYCLES_80186[TimingType::LoopeT as usize]);
            } else {
                self.add_cycles(CYCLES_80186[TimingType::LoopeNt as usize]);
            }
        }
    }
    #[inline]
    pub fn xE2(&mut self, databus: &mut DataBus) {
        unsafe {
            /* LOOP Jb */
            self.temp16 =
                Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            self.regs.wordregs[regcx] = self.regs.wordregs[regcx].wrapping_sub(1);
            if self.regs.wordregs[regcx] != 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
                self.add_cycles(CYCLES_80186[TimingType::LoopT as usize]);
            } else {
                self.add_cycles(CYCLES_80186[TimingType::LoopNt as usize]);
            }
        }
    }
    #[inline]
    pub fn xE3(&mut self, databus: &mut DataBus) {
        unsafe {
            /* JCXZ Jb */
            self.temp16 =
                Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
            self.step_ip(1);
            if self.regs.wordregs[regcx] == 0 {
                self.ip = self.ip.wrapping_add(self.temp16 as u16);
                self.add_cycles(CYCLES_80186[TimingType::JcxzT as usize]);
            } else {
                self.add_cycles(CYCLES_80186[TimingType::JcxzNt as usize]);
            }
        }
    }
    #[inline]
    pub fn xE4(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN self.regs.byteregs[regal] Ib */
            self.oper1b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.byteregs[regal] = databus.read_port_u8(self.oper1b as u16);
            self.add_cycles(CYCLES_80186[TimingType::InImm8 as usize]);
        }
    }
    #[inline]
    pub fn xE5(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN eAX Ib */
            self.oper1b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            self.regs.wordregs[regax] = databus.read_port_u16(self.oper1b as u16);
            self.add_cycles(CYCLES_80186[TimingType::InImm16 as usize]);
        }
    }
    #[inline]
    pub fn xE6(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT Ib self.regs.byteregs[regal] */
            self.oper1b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            databus.write_port_u8(self.oper1b as u16, self.regs.byteregs[regal]);
            self.add_cycles(CYCLES_80186[TimingType::OutImm8 as usize]);
        }
    }
    #[inline]
    pub fn xE7(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT Ib eAX */
            self.oper1b = databus.read_segment_u8(self.segregs[regcs], self.ip);
            self.step_ip(1);
            databus.write_port_u16(self.oper1b as u16, self.regs.wordregs[regax]);
            self.add_cycles(CYCLES_80186[TimingType::OutImm16 as usize]);
        }
    }
    #[inline]
    pub fn xE8(&mut self, databus: &mut DataBus) {
        /* CALL Jv */
        self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.push(databus, self.ip);
        self.ip = self.ip.wrapping_add(self.oper1);
        self.add_cycles(CYCLES_80186[TimingType::CallNear as usize]);
    }
    #[inline]
    pub fn xE9(&mut self, databus: &mut DataBus) {
        /* JMP Jv */
        self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.ip = self.ip.wrapping_add(self.oper1);
        self.add_cycles(CYCLES_80186[TimingType::JmpNear as usize]);
    }
    #[inline]
    pub fn xEA(&mut self, databus: &mut DataBus) {
        /* JMP Ap */
        self.oper1 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.step_ip(2);
        self.oper2 = databus.read_segment_u16(self.segregs[regcs], self.ip);
        self.ip = self.oper1;
        self.segregs[regcs] = self.oper2;
        self.add_cycles(CYCLES_80186[TimingType::JmpFar as usize]);
    }
    #[inline]
    pub fn xEB(&mut self, databus: &mut DataBus) {
        /* JMP Jb */
        self.oper1 = Self::signext(databus.read_segment_u8(self.segregs[regcs], self.ip)) as u16;
        self.step_ip(1);
        self.ip = self.ip.wrapping_add(self.oper1);
        self.add_cycles(CYCLES_80186[TimingType::JmpShort as usize]);
    }
    #[inline]
    pub fn xEC(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN self.regs.byteregs[regal] regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.byteregs[regal] = databus.read_port_u8(self.oper1);
            self.add_cycles(CYCLES_80186[TimingType::InDx8 as usize]);
        }
    }
    #[inline]
    pub fn xED(&mut self, databus: &mut DataBus) {
        unsafe {
            /* IN eAX regdx */
            self.oper1 = self.regs.wordregs[regdx];
            self.regs.wordregs[regax] = databus.read_port_u16(self.oper1);
            self.add_cycles(CYCLES_80186[TimingType::InDx16 as usize]);
        }
    }
    #[inline]
    pub fn xEE(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT regdx self.regs.byteregs[regal] */
            self.oper1 = self.regs.wordregs[regdx];
            databus.write_port_u8(self.oper1, self.regs.byteregs[regal]);
            self.add_cycles(CYCLES_80186[TimingType::OutDx8 as usize]);
        }
    }
    #[inline]
    pub fn xEF(&mut self, databus: &mut DataBus) {
        unsafe {
            /* OUT regdx eAX */
            self.oper1 = self.regs.wordregs[regdx];
            databus.write_port_u16(self.oper1, self.regs.wordregs[regax]);
            self.add_cycles(CYCLES_80186[TimingType::OutDx16 as usize]);
        }
    }
    #[inline]
    pub fn xF0(&mut self) {
        /* LOCK */
        self.add_cycles(CYCLES_80186[TimingType::Nop as usize]);
    }
    #[inline]
    pub fn xF4(&mut self) {
        /* HLT */
        self.hltstate = true;
        self.add_cycles(CYCLES_80186[TimingType::Hlt as usize]);
    }
    #[inline]
    pub fn xF5(&mut self) {
        /* CMC */
        self.cf = if self.cf == 0 { 1 } else { 0 };
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xF6(&mut self, databus: &mut DataBus) {
        /* GRP3a Eb */
        self.modregrm(databus);
        self.oper1b = self.readrm8(databus, self.rm);
        unsafe {
            self.oper1 = Self::signext(self.oper1b) as u16;
            self.oper2 = Self::signext(self.oper2b) as u16;

            match self.reg {
                0 | 1 => {
                    /* TEST */
                    self.flag_log8(
                        self.oper1b & databus.read_segment_u8(self.segregs[regcs], self.ip),
                    );
                    self.ip = self.ip.wrapping_add(1);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::AluRi8 as usize],
                        CYCLES_80186[TimingType::AluMi8Ro as usize],
                    );
                }
                2 => {
                    /* NOT */
                    self.res8 = !self.oper1b;
                    self.writerm8(databus, self.rm, self.res8);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::NegnotR8 as usize],
                        CYCLES_80186[TimingType::NegnotM8 as usize],
                    );
                }
                3 => {
                    /* NEG */
                    self.res8 = (!self.oper1b).wrapping_add(1);
                    self.flag_sub8(0, self.oper1b);
                    self.cf = if self.res8 == 0 { 0 } else { 1 };
                    self.writerm8(databus, self.rm, self.res8);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::NegnotR8 as usize],
                        CYCLES_80186[TimingType::NegnotM8 as usize],
                    );
                }
                4 => {
                    /* MUL */
                    self.temp1 = self.oper1b as u32 * self.regs.byteregs[regal] as u32;
                    self.regs.wordregs[regax] = (self.temp1 & 0xFFFF) as u16;
                    self.flag_szp8(self.temp1 as u8);
                    if self.regs.byteregs[regah] != 0 {
                        self.cf = 1;
                        self.of = 1;
                    } else {
                        self.cf = 0;
                        self.of = 0;
                    }
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::MulR8 as usize],
                        CYCLES_80186[TimingType::MulM8 as usize],
                    );
                }
                5 => {
                    /* IMUL */
                    self.oper1 = Self::signext(self.oper1b) as u16;
                    self.temp1 = Self::signext(self.regs.byteregs[regal]) as u32;
                    self.temp2 = self.oper1 as u32;
                    if (self.temp1 & 0x80) == 0x80 {
                        self.temp1 |= 0xFFFFFF00;
                    }
                    if (self.temp2 & 0x80) == 0x80 {
                        self.temp2 |= 0xFFFFFF00;
                    }
                    self.temp3 = self.temp1.wrapping_mul(self.temp2);
                    self.flag_szp8(self.temp3 as u8);
                    self.regs.wordregs[regax] = (self.temp3 & 0xFFFF) as u16;
                    self.cf = if (self.temp3 & 0xFF00) == 0 { 0 } else { 1 };
                    self.of = self.cf;
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::ImulR8 as usize],
                        CYCLES_80186[TimingType::ImulM8 as usize],
                    );
                }
                6 => {
                    /* DIV */
                    self.op_div8(databus, self.regs.wordregs[regax], self.oper1b);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::DivR8 as usize],
                        CYCLES_80186[TimingType::DivM8 as usize],
                    );
                }
                7 => {
                    /* IDIV */
                    self.op_idiv8(databus, self.regs.wordregs[regax], self.oper1b);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::IdivR8 as usize],
                        CYCLES_80186[TimingType::IdivM8 as usize],
                    );
                }
                _ => {}
            }
        }
    }
    #[inline]
    pub fn xF7(&mut self, databus: &mut DataBus) {
        /* GRP3b Ev */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        unsafe {
            match self.reg {
                0 | 1 => {
                    /* test */
                    self.flag_log16(
                        self.oper1 & databus.read_segment_u16(self.segregs[regcs], self.ip),
                    );
                    self.ip = self.ip.wrapping_add(2);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::AluRi16 as usize],
                        CYCLES_80186[TimingType::AluMi16Ro as usize],
                    );
                }
                2 => {
                    /* not */
                    self.res16 = !self.oper1;
                    self.writerm16(databus, self.rm, self.res16);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::NegnotR16 as usize],
                        CYCLES_80186[TimingType::NegnotM16 as usize],
                    );
                }
                3 => {
                    /* neg */
                    self.res16 = (!self.oper1).wrapping_add(1);
                    self.flag_sub16(0, self.oper1);
                    self.cf = if self.res16 != 0 { 1 } else { 0 };
                    self.writerm16(databus, self.rm, self.res16);
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::NegnotR16 as usize],
                        CYCLES_80186[TimingType::NegnotM16 as usize],
                    );
                }
                4 => {
                    /* mul */
                    self.temp1 = self.oper1 as u32 * self.regs.wordregs[regax] as u32;
                    self.regs.wordregs[regax] = (self.temp1 & 0xffff) as u16;
                    self.regs.wordregs[regdx] = (self.temp1 >> 16) as u16;
                    self.flag_szp16(self.temp1 as u16);
                    if self.regs.wordregs[regdx] != 0 {
                        self.cf = 1;
                        self.of = 1;
                    } else {
                        self.cf = 0;
                        self.of = 0;
                    }
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::MulR16 as usize],
                        CYCLES_80186[TimingType::MulM16 as usize],
                    );
                }
                5 => {
                    /* imul */
                    self.temp1 = self.regs.wordregs[regax] as u32;
                    self.temp2 = self.oper1 as u32;
                    if (self.temp1 & 0x8000) != 0 {
                        self.temp1 |= 0xffff0000;
                    }
                    if (self.temp2 & 0x8000) != 0 {
                        self.temp2 |= 0xffff0000;
                    }
                    self.temp3 = self.temp1.wrapping_mul(self.temp2);
                    self.regs.wordregs[regax] = (self.temp3 & 0xffff) as u16;
                    self.regs.wordregs[regdx] = (self.temp3 >> 16) as u16;

                    let ax = self.regs.wordregs[regax];
                    let dx = self.regs.wordregs[regdx];
                    if (dx == 0 && (ax & 0x8000) == 0) || (dx == 0xFFFF && (ax & 0x8000) != 0) {
                        self.cf = 0;
                        self.of = 0;
                    } else {
                        self.cf = 1;
                        self.of = 1;
                    }
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::ImulR16 as usize],
                        CYCLES_80186[TimingType::ImulM16 as usize],
                    );
                }
                6 => {
                    /* div */
                    self.op_div16(
                        databus,
                        (self.regs.wordregs[regdx] as u32) << 16 | self.regs.wordregs[regax] as u32,
                        self.oper1,
                    );
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::DivR16 as usize],
                        CYCLES_80186[TimingType::DivM16 as usize],
                    );
                }
                7 => {
                    /* idiv */
                    self.op_idiv16(
                        databus,
                        (self.regs.wordregs[regdx] as u32) << 16 | self.regs.wordregs[regax] as u32,
                        self.oper1,
                    );
                    self.add_cycles_m(
                        CYCLES_80186[TimingType::IdivR16 as usize],
                        CYCLES_80186[TimingType::IdivM16 as usize],
                    );
                }
                _ => {}
            }
        }
    }
    #[inline]
    pub fn xF8(&mut self) {
        /* CLC */
        self.cf = 0;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xF9(&mut self) {
        /* STC */
        self.cf = 1;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xFA(&mut self) {
        /* CLI */
        self.ifl = 0;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xFB(&mut self) {
        /* STI */
        self.ifl = 1;
        self.skip_intr = true;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xFC(&mut self) {
        /* CLD */
        self.df = 0;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
    }
    #[inline]
    pub fn xFD(&mut self) {
        /* STD */
        self.df = 1;
        self.add_cycles(CYCLES_80186[TimingType::FlagOps as usize]);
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
        self.add_cycles_m(
            CYCLES_80186[TimingType::IncdecR8 as usize],
            CYCLES_80186[TimingType::IncdecM8 as usize],
        );
    }
    #[inline]
    pub fn xFF(&mut self, databus: &mut DataBus) {
        /* GRP5 Ev */
        self.modregrm(databus);
        self.oper1 = self.readrm16(databus, self.rm);
        match self.reg {
            0 => {
                /* inc ev */
                self.oper2 = 1;
                self.tempcf = self.cf;
                self.op_add16();
                self.cf = self.tempcf;
                self.writerm16(databus, self.rm, self.res16);
                self.add_cycles_m(
                    CYCLES_80186[TimingType::IncdecR16 as usize],
                    CYCLES_80186[TimingType::IncdecM16 as usize],
                );
            }
            1 => {
                /* dec ev */
                self.oper2 = 1;
                self.tempcf = self.cf;
                self.op_sub16();
                self.cf = self.tempcf;
                self.writerm16(databus, self.rm, self.res16);
                self.add_cycles_m(
                    CYCLES_80186[TimingType::IncdecR16 as usize],
                    CYCLES_80186[TimingType::IncdecM16 as usize],
                );
            }
            2 => {
                /* call ev */
                self.push(databus, self.ip);
                self.ip = self.oper1;
                self.add_cycles_m(
                    CYCLES_80186[TimingType::CallR16 as usize],
                    CYCLES_80186[TimingType::CallM16 as usize],
                );
            }
            3 => {
                /* call mp */
                self.push(databus, self.segregs[regcs]);
                self.push(databus, self.ip);
                self.calculate_effective_address(self.rm);
                let v1 = databus.read8(self.ea) as u16;
                let v2 = (databus.read8(self.ea.wrapping_add(1)) as u16) << 8;
                self.ip = v1 | v2;
                let v3 = databus.read8(self.ea.wrapping_add(2)) as u16;
                let v4 = (databus.read8(self.ea.wrapping_add(3)) as u16) << 8;
                self.segregs[regcs] = v3 | v4;
                self.add_cycles(CYCLES_80186[TimingType::CallM32 as usize]);
            }
            4 => {
                /* jmp ev */
                self.ip = self.oper1;
                self.add_cycles_m(
                    CYCLES_80186[TimingType::JmpR16 as usize],
                    CYCLES_80186[TimingType::JmpM16 as usize],
                );
            }
            5 => {
                /* jmp mp */
                self.calculate_effective_address(self.rm);
                let v1 = databus.read8(self.ea) as u16;
                let v2 = (databus.read8(self.ea.wrapping_add(1)) as u16) << 8;
                self.ip = v1 | v2;
                let v3 = databus.read8(self.ea.wrapping_add(2)) as u16;
                let v4 = (databus.read8(self.ea.wrapping_add(3)) as u16) << 8;
                self.segregs[regcs] = v3 | v4;
                self.add_cycles(CYCLES_80186[TimingType::JmpM32 as usize]);
            }
            6 => {
                /* push ev */
                self.push(databus, self.oper1);
                self.add_cycles_m(
                    CYCLES_80186[TimingType::PushR16 as usize],
                    CYCLES_80186[TimingType::PushM16 as usize],
                );
            }
            _ => {}
        }
    }
}

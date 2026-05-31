#![allow(unused)]

use crate::{
    machine::MACHINE_t, memory_map::MemoryError, memory_map::MemoryMap, ports::Ports,
    ports::PortsPair,
};

pub const regax: usize = 0;
pub const regcx: usize = 1;
pub const regdx: usize = 2;
pub const regbx: usize = 3;
pub const regsp: usize = 4;
pub const regbp: usize = 5;
pub const regsi: usize = 6;
pub const regdi: usize = 7;
pub const reges: usize = 0;
pub const regcs: usize = 1;
pub const regss: usize = 2;
pub const regds: usize = 3;
pub const regal: usize = 0;
pub const regah: usize = 1;
pub const regcl: usize = 2;
pub const regch: usize = 3;
pub const regdl: usize = 4;
pub const regdh: usize = 5;
pub const regbl: usize = 6;
pub const regbh: usize = 7;

#[derive(Copy, Clone)]
pub(super) union _bytewordregs_ {
    pub(super) wordregs: [u16; 8usize],
    pub(super) byteregs: [u8; 16usize],
}

pub struct Cpu {
    pub(super) regs: _bytewordregs_,
    pub(super) opcode: u8,
    pub(super) segoverride: u8,
    pub(super) reptype: u8,
    pub(super) hltstate: u8,
    pub(super) segregs: [u16; 4usize],
    pub(super) savecs: u16,
    pub(super) saveip: u16,
    pub(super) ip: u16,
    pub(super) useseg: u16,
    pub(super) oldsp: u16,
    pub(super) tempcf: u8,
    pub(super) oldcf: u8,
    pub(super) cf: u8,
    pub(super) pf: u8,
    pub(super) af: u8,
    pub(super) zf: u8,
    pub(super) sf: u8,
    pub(super) tf: u8,
    pub(super) ifl: u8,
    pub(super) df: u8,
    pub(super) of: u8,
    pub(super) mode: u8,
    pub(super) reg: u8,
    pub(super) rm: u8,
    pub(super) oper1: u16,
    pub(super) oper2: u16,
    pub(super) res16: u16,
    pub(super) disp16: u16,
    pub(super) temp16: u16,
    pub(super) dummy: u16,
    pub(super) stacksize: u16,
    pub(super) frametemp: u16,
    pub(super) oper1b: u8,
    pub(super) oper2b: u8,
    pub(super) res8: u8,
    pub(super) disp8: u8,
    pub(super) temp8: u8,
    pub(super) nestlev: u8,
    pub(super) addrbyte: u8,
    pub(super) temp1: u32,
    pub(super) temp2: u32,
    pub(super) temp3: u32,
    pub(super) temp4: u32,
    pub(super) temp5: u32,
    pub(super) temp32: u32,
    pub(super) tempaddr32: u32,
    pub(super) ea: u32,
    pub(super) result: i32,
    pub(super) trap_toggle: u16,
    pub(super) totalexec: u64,
    pub(super) firstip: u16,
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu {
            regs: _bytewordregs_ {
                wordregs: [0; 8usize],
            },
            opcode: 0,
            segoverride: 0,
            reptype: 0,
            hltstate: 0,
            segregs: [0; 4usize],
            savecs: 0,
            saveip: 0,
            ip: 0,
            useseg: 0,
            oldsp: 0,
            tempcf: 0,
            oldcf: 0,
            cf: 0,
            pf: 0,
            af: 0,
            zf: 0,
            sf: 0,
            tf: 0,
            ifl: 0,
            df: 0,
            of: 0,
            mode: 0,
            reg: 0,
            rm: 0,
            oper1: 0,
            oper2: 0,
            res16: 0,
            disp16: 0,
            temp16: 0,
            dummy: 0,
            stacksize: 0,
            frametemp: 0,
            oper1b: 0,
            oper2b: 0,
            res8: 0,
            disp8: 0,
            temp8: 0,
            nestlev: 0,
            addrbyte: 0,
            temp1: 0,
            temp2: 0,
            temp3: 0,
            temp4: 0,
            temp5: 0,
            temp32: 0,
            tempaddr32: 0,
            ea: 0,
            result: 0,
            trap_toggle: 0,
            totalexec: 0,
            firstip: 0,
        }
    }

    pub fn segbase(x: u16) -> u32 {
        (x as u32) << 4
    }

    pub fn register8(&self, reg: usize) -> u8 {
        unsafe { self.regs.byteregs[reg] }
    }

    pub fn set_register8(&mut self, reg: usize, value: u8) {
        unsafe {
            self.regs.byteregs[reg] = value;
        }
    }

    pub fn register16(&self, reg: usize) -> u16 {
        unsafe { self.regs.wordregs[reg] }
    }

    pub fn set_register16(&mut self, reg: usize, value: u16) {
        unsafe {
            self.regs.wordregs[reg] = value;
        }
    }

    pub fn cf(&self) -> u8 {
        self.cf
    }

    pub fn ip(&self) -> u16 {
        self.ip
    }

    pub fn ifl(&self) -> u8 {
        self.ifl
    }

    pub fn trap_toggle(&self) -> u16 {
        self.trap_toggle
    }

    pub fn segregs(&self, reg: usize) -> u16 {
        self.segregs[reg]
    }

    pub fn set_segregs(&mut self, reg: usize, value: u16) {
        self.segregs[reg] = value;
    }

    pub fn set_cf(&mut self, value: u8) {
        self.cf = value;
    }

    pub fn set_hltstate(&mut self, value: u8) {
        self.hltstate = value;
    }

    pub fn set_ip(&mut self, value: u16) {
        self.ip = value;
    }

    pub fn set_ifl(&mut self, value: u8) {
        self.ifl = value;
    }

    pub fn set_tf(&mut self, value: u8) {
        self.tf = value;
    }

    pub fn set_trap_toggle(&mut self, value: u16) {
        self.trap_toggle = value;
    }

    pub fn tf(&self) -> u8 {
        self.tf
    }

    pub fn hltstate(&self) -> u8 {
        self.hltstate
    }

    pub fn firstip(&self) -> u16 {
        self.firstip
    }

    pub fn increase_totalexec(&mut self) {
        self.totalexec += 1;
    }

    pub fn set_reptype(&mut self, value: u8) {
        self.reptype = value
    }

    pub fn set_segoverride(&mut self, value: u8) {
        self.segoverride = value;
    }

    pub fn set_useseg(&mut self, value: u16) {
        self.useseg = value;
    }

    pub fn set_firstip(&mut self, value: u16) {
        self.firstip = value;
    }

    pub fn set_savecs(&mut self, value: u16) {
        self.savecs = value;
    }

    pub fn set_saveip(&mut self, value: u16) {
        self.saveip = value;
    }

    pub fn set_opcode(&mut self, value: u8) {
        self.opcode = value;
    }

    pub fn set_df(&mut self, value: u8) {
        self.df = value;
    }

    pub fn reset(&mut self) {
        self.segregs[regcs] = 0xFFFF;
        self.ip = 0x0000;
        self.hltstate = 0;
        self.trap_toggle = 0;
    }

    pub fn step_ip(&mut self, x: u16) {
        self.ip += x;
    }

    pub fn build_flags_word(&self) -> u16 {
        2 | self.cf as u16
            | (self.pf as u16) << 2
            | (self.af as u16) << 4
            | (self.zf as u16) << 6
            | (self.sf as u16) << 7
            | (self.tf as u16) << 8
            | (self.ifl as u16) << 9
            | (self.df as u16) << 10
            | (self.of as u16) << 11
    }

    // pub fn execute(&mut self, machine: &mut MACHINE_t) {
    //     unsafe {
    //         let execloops = machine.instructionsperloop();
    //         let mut loopcount: u32 = 0;
    //         while loopcount < execloops {
    //             if self.trap_toggle != 0 {
    //                 machine.intcall(1);
    //             }
    //             self.trap_toggle = if self.tf != 0 { 1 } else { 0 };
    //             if self.hltstate != 0 {
    //                 loopcount += 1;
    //                 continue;
    //             }
    //             self.reptype = 0;
    //             self.segoverride = 0;
    //             self.useseg = self.segregs[regds];
    //             self.firstip = self.ip;

    //             let mut docontinue = false;
    //             while !docontinue {
    //                 self.segregs[regcs] = self.segregs[regcs] & 0xFFFF;
    //                 self.ip = self.ip & 0xFFFF;
    //                 self.savecs = self.segregs[regcs];
    //                 self.saveip = self.ip;
    //                 self.opcode = Self::mem8(machine, self.segregs[regcs], self.ip);
    //                 self.step_ip(1);

    //                 match self.opcode {
    //                     /* segment prefix check */
    //                     0x2E => self.x2E(),
    //                     0x3E => self.x3E(),
    //                     0x26 => self.x26(),
    //                     0x36 => self.x36(),
    //                     /* repetition prefix check */
    //                     0xF3 => self.xF3(),
    //                     0xF2 => self.xF2(),
    //                     _ => {
    //                         docontinue = true;
    //                     }
    //                 }
    //             }
    //             self.totalexec += 1;

    //             match self.opcode {
    //                 0x0 => self.x00(machine),
    //                 0x1 => self.x01(machine),
    //                 0x2 => self.x02(machine),
    //                 0x3 => self.x03(machine),
    //                 0x4 => self.x04(machine),
    //                 0x5 => self.x05(machine),
    //                 0x6 => self.push(machine, self.segregs[reges]), /* 06 PUSH self.segregs[reges] */
    //                 0x7 => self.segregs[reges] = self.pop(machine), /* 07 POP self.segregs[reges] */
    //                 0x8 => self.x08(machine),
    //                 0x9 => self.x09(machine),
    //                 0xA => self.x0A(machine),
    //                 0xB => self.x0B(machine),
    //                 0xC => self.x0C(machine),
    //                 0xD => self.x0D(machine),
    //                 0xE => self.push(machine, self.segregs[regcs]), /* 0E PUSH self.segregs[regcs] */
    //                 0x10 => self.x10(machine),
    //                 0x11 => self.x11(machine),
    //                 0x12 => self.x12(machine),
    //                 0x13 => self.x13(machine),
    //                 0x14 => self.x14(machine),
    //                 0x15 => self.x15(machine),
    //                 0x16 => self.push(machine, self.segregs[regss]), /* 16 PUSH self.segregs[regss] */
    //                 0x17 => self.segregs[regss] = self.pop(machine), /* 17 POP self.segregs[regss] */
    //                 0x18 => self.x18(machine),
    //                 0x19 => self.x19(machine),
    //                 0x1A => self.x1A(machine),
    //                 0x1B => self.x1B(machine),
    //                 0x1C => self.x1C(machine),
    //                 0x1D => self.x1D(machine),
    //                 0x1E => self.push(machine, self.segregs[regds]), /* 1E PUSH self.segregs[regds] */
    //                 0x1F => self.segregs[regds] = self.pop(machine), /* 1F POP self.segregs[regds] */
    //                 0x20 => self.x20(machine),
    //                 0x21 => self.x21(machine),
    //                 0x22 => self.x22(machine),
    //                 0x23 => self.x23(machine),
    //                 0x24 => self.x24(machine),
    //                 0x25 => self.x25(machine),
    //                 0x27 => self.x27(),
    //                 0x28 => self.x28(machine),
    //                 0x29 => self.x29(machine),
    //                 0x2A => self.x2A(machine),
    //                 0x2B => self.x2B(machine),
    //                 0x2C => self.x2C(machine),
    //                 0x2D => self.x2D(machine),
    //                 0x2F => self.x2F(),
    //                 0x30 => self.x30(machine),
    //                 0x31 => self.x31(machine),
    //                 0x32 => self.x32(machine),
    //                 0x33 => self.x33(machine),
    //                 0x34 => self.x34(machine),
    //                 0x35 => self.x35(machine),
    //                 0x37 => self.x37(),
    //                 0x38 => self.x38(machine),
    //                 0x39 => self.x39(machine),
    //                 0x3A => self.x3A(machine),
    //                 0x3B => self.x3B(machine),
    //                 0x3C => self.x3C(machine),
    //                 0x3D => self.x3D(machine),
    //                 0x3F => self.x3F(),
    //                 0x40 => self.x40(),
    //                 0x41 => self.x41(),
    //                 0x42 => self.x42(),
    //                 0x43 => self.x43(),
    //                 0x44 => self.x44(),
    //                 0x45 => self.x45(),
    //                 0x46 => self.x46(),
    //                 0x47 => self.x47(),
    //                 0x48 => self.x48(),
    //                 0x49 => self.x49(),
    //                 0x4A => self.x4A(),
    //                 0x4B => self.x4B(),
    //                 0x4C => self.x4C(),
    //                 0x4D => self.x4D(),
    //                 0x4E => self.x4E(),
    //                 0x4F => self.x4F(),
    //                 0x50 => self.push(machine, self.regs.wordregs[regax]), /* 50 PUSH eAX */
    //                 0x51 => self.push(machine, self.regs.wordregs[regcx]), /* 51 PUSH eCX */
    //                 0x52 => self.push(machine, self.regs.wordregs[regdx]), /* 52 PUSH eDX */
    //                 0x53 => self.push(machine, self.regs.wordregs[regbx]), /* 53 PUSH eBX */
    //                 0x54 => self.push(machine, self.regs.wordregs[regsp] - 2), /* 54 PUSH eSP */
    //                 0x55 => self.push(machine, self.regs.wordregs[regbp]), /* 55 PUSH eBP */
    //                 0x56 => self.push(machine, self.regs.wordregs[regsi]), /* 56 PUSH eSI */
    //                 0x57 => self.push(machine, self.regs.wordregs[regdi]), /* 57 PUSH eDI */
    //                 0x58 => self.regs.wordregs[regax] = self.pop(machine), /* 58 POP eAX */
    //                 0x59 => self.regs.wordregs[regcx] = self.pop(machine), /* 59 POP eCX */
    //                 0x5A => self.regs.wordregs[regdx] = self.pop(machine), /* 5A POP eDX */
    //                 0x5B => self.regs.wordregs[regbx] = self.pop(machine), /* 5B POP eBX */
    //                 0x5C => self.regs.wordregs[regsp] = self.pop(machine), /* 5C POP eSP */
    //                 0x5D => self.regs.wordregs[regbp] = self.pop(machine), /* 5D POP eBP */
    //                 0x5E => self.regs.wordregs[regsi] = self.pop(machine), /* 5E POP eSI */
    //                 0x5F => self.regs.wordregs[regdi] = self.pop(machine), /* 5F POP eDI */
    //                 0x60 => self.x60(machine),
    //                 0x61 => self.x61(machine),
    //                 0x62 => self.x62(machine),
    //                 0x68 => self.x68(machine),
    //                 0x69 => self.x69(machine),
    //                 0x6A => self.x6A(machine),
    //                 0x6B => self.x6B(machine),
    //                 0x6C => self.x6C(machine, &mut loopcount),
    //                 0x6D => self.x6D(machine, &mut loopcount),
    //                 0x6E => self.x6E(machine, &mut loopcount),
    //                 0x6F => self.x6F(machine, &mut loopcount),
    //                 0x70 => self.x70(machine),
    //                 0x71 => self.x71(machine),
    //                 0x72 => self.x72(machine),
    //                 0x73 => self.x73(machine),
    //                 0x74 => self.x74(machine),
    //                 0x75 => self.x75(machine),
    //                 0x76 => self.x76(machine),
    //                 0x77 => self.x77(machine),
    //                 0x78 => self.x78(machine),
    //                 0x79 => self.x79(machine),
    //                 0x7A => self.x7A(machine),
    //                 0x7B => self.x7B(machine),
    //                 0x7C => self.x7C(machine),
    //                 0x7D => self.x7D(machine),
    //                 0x7E => self.x7E(machine),
    //                 0x7F => self.x7F(machine),
    //                 0x80 | 0x82 => self.x8082(machine),
    //                 0x81 | 0x83 => self.x8183(machine),
    //                 0x84 => self.x84(machine),
    //                 0x85 => self.x85(machine),
    //                 0x86 => self.x86(machine),
    //                 0x87 => self.x87(machine),
    //                 0x88 => self.x88(machine),
    //                 0x89 => self.x89(machine),
    //                 0x8A => self.x8A(machine),
    //                 0x8B => self.x8B(machine),
    //                 0x8C => self.x8C(machine),
    //                 0x8D => self.x8D(machine),
    //                 0x8E => self.x8E(machine),
    //                 0x8F => self.x8F(machine),
    //                 0x90 => { /* 90 NOP */ }
    //                 0x91 => self.x91(),
    //                 0x92 => self.x92(),
    //                 0x93 => self.x93(),
    //                 0x94 => self.x94(),
    //                 0x95 => self.x95(),
    //                 0x96 => self.x96(),
    //                 0x97 => self.x97(),
    //                 0x98 => self.x98(),
    //                 0x99 => self.x99(),
    //                 0x9A => self.x9A(machine),
    //                 0x9B => { /* 9B WAIT */ }
    //                 0x9C => self.push(machine, self.build_flags_word() | 0xF800), /* 9C PUSHF */
    //                 0x9D => self.x9D(machine),
    //                 0x9E => self.x9E(),
    //                 0x9F => self.x9F(),
    //                 0xA0 => self.xA0(machine),
    //                 0xA1 => self.xA1(machine),
    //                 0xA2 => self.xA2(machine),
    //                 0xA3 => self.xA3(machine),
    //                 0xA4 => self.xA4(machine, &mut loopcount),
    //                 0xA5 => self.xA5(machine, &mut loopcount),
    //                 0xA6 => self.xA6(machine, &mut loopcount),
    //                 0xA7 => self.xA7(machine, &mut loopcount),
    //                 0xA8 => self.xA8(machine),
    //                 0xA9 => self.xA9(machine),
    //                 0xAA => self.xAA(machine, &mut loopcount),
    //                 0xAB => self.xAB(machine, &mut loopcount),
    //                 0xAC => self.xAC(machine, &mut loopcount),
    //                 0xAD => self.xAD(machine, &mut loopcount),
    //                 0xAE => self.xAE(machine, &mut loopcount),
    //                 0xAF => self.xAF(machine, &mut loopcount),
    //                 0xB0 => self.xB0(machine),
    //                 0xB1 => self.xB1(machine),
    //                 0xB2 => self.xB2(machine),
    //                 0xB3 => self.xB3(machine),
    //                 0xB4 => self.xB4(machine),
    //                 0xB5 => self.xB5(machine),
    //                 0xB6 => self.xB6(machine),
    //                 0xB7 => self.xB7(machine),
    //                 0xB8 => self.xB8(machine),
    //                 0xB9 => self.xB9(machine),
    //                 0xBA => self.xBA(machine),
    //                 0xBB => self.xBB(machine),
    //                 0xBC => self.xBC(machine),
    //                 0xBD => self.xBD(machine),
    //                 0xBE => self.xBE(machine),
    //                 0xBF => self.xBF(machine),
    //                 0xC0 => self.xC0(machine),
    //                 0xC1 => self.xC1(machine),
    //                 0xC2 => self.xC2(machine),
    //                 0xC3 => self.ip = self.pop(machine), /* C3 RET */
    //                 0xC4 => self.xC4(machine),
    //                 0xC5 => self.xC5(machine),
    //                 0xC6 => self.xC6(machine),
    //                 0xC7 => self.xC7(machine),
    //                 0xC8 => self.xC8(machine),
    //                 0xC9 => self.xC9(machine),
    //                 0xCA => self.xCA(machine),
    //                 0xCB => self.xCB(machine),
    //                 0xCC => machine.intcall(3), /* INT 3 */
    //                 0xCD => self.xCD(machine),
    //                 0xCE => self.xCE(machine),
    //                 0xCF => self.xCF(machine),
    //                 0xD0 => self.xD0(machine),
    //                 0xD1 => self.xD1(machine),
    //                 0xD2 => self.xD2(machine),
    //                 0xD3 => self.xD3(machine),
    //                 0xD4 => self.xD4(machine),
    //                 0xD5 => self.xD5(machine),
    //                 0xD6 => {} /* D6 XLAT on V20/V30, SALC on 8086/8088 */
    //                 0xD7 => self.xD7(machine),
    //                 0xD8 | 0xD9 | 0xDA | 0xDB | 0xDC | 0xDE | 0xDD | 0xDF => {
    //                     /* escape to x87 FPU (unsupported) */
    //                     self.modregrm(machine);
    //                 }
    //                 0xE0 => self.xE0(machine),
    //                 0xE1 => self.xE1(machine),
    //                 0xE2 => self.xE2(machine),
    //                 0xE3 => self.xE3(machine),
    //                 0xE4 => self.xE4(machine),
    //                 0xE5 => self.xE5(machine),
    //                 0xE6 => self.xE6(machine),
    //                 0xE7 => self.xE7(machine),
    //                 0xE8 => self.xE8(machine),
    //                 0xE9 => self.xE9(machine),
    //                 0xEA => self.xEA(machine),
    //                 0xEB => self.xEB(machine),
    //                 0xEC => self.xEC(machine),
    //                 0xED => self.xED(machine),
    //                 0xEE => self.xEE(machine),
    //                 0xEF => self.xEF(machine),
    //                 0xF0 => { /* LOCK */ }
    //                 0xF4 => self.hltstate = 1, /* HLT */
    //                 0xF5 => self.cf = if self.cf == 0 { 1 } else { 0 }, /* CMC */
    //                 0xF6 => self.xF6(machine),
    //                 0xF7 => self.xF7(machine),
    //                 0xF8 => self.cf = 0,  /* CLC */
    //                 0xF9 => self.cf = 1,  /* STC */
    //                 0xFA => self.ifl = 0, /* CLI */
    //                 0xFB => self.ifl = 1, /* STI */
    //                 0xFC => self.df = 0,  /* CLD */
    //                 0xFD => self.df = 1,  /* STD */
    //                 0xFE => self.xFE(machine),
    //                 0xFF => self.xFF(machine),
    //                 _ => {
    //                     machine.intcall(6); /* trip invalid opcode exception. this occurs on the 80186+, 8086/8088 CPUs treat them as NOPs. */
    //                     /* technically they aren't exactly like NOPs in most cases, but for our pursoses, that's accurate enough. */
    //                     println!(
    //                         "[CPU] Invalid opcode exception at {:04X}:{:04X}",
    //                         self.segregs[regcs], self.firstip
    //                     );
    //                 }
    //             }
    //             loopcount += 1; // remove this when replace while to for.
    //         }
    //     }
    // }
}

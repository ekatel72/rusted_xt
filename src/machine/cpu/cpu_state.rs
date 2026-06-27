#![allow(unused)]

use crate::machine::{
    _Machine,
    memory_map::{MemoryError, MemoryMap},
    ports::{Ports, PortsPair},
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
    pub(super) segoverride: bool,
    pub(super) reptype: u8,
    pub(super) hltstate: bool,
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
    pub(super) trap_toggle: bool,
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
            segoverride: false,
            reptype: 0,
            hltstate: false,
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
            trap_toggle: false,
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

    pub fn trap_toggle(&self) -> bool {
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

    pub fn set_hltstate(&mut self, value: bool) {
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

    pub fn set_trap_toggle(&mut self, value: bool) {
        self.trap_toggle = value;
    }

    pub fn tf(&self) -> u8 {
        self.tf
    }

    pub fn hltstate(&self) -> bool {
        self.hltstate
    }

    pub fn firstip(&self) -> u16 {
        self.firstip
    }

    pub fn totalexec(&self) -> u64 {
        self.totalexec
    }

    pub fn increase_totalexec(&mut self) {
        self.totalexec += 1;
    }

    pub fn reptype(&mut self) -> u8 {
        self.reptype
    }

    pub fn set_reptype(&mut self, value: u8) {
        self.reptype = value
    }

    pub fn set_segoverride(&mut self, value: bool) {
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
        self.hltstate = false;
        self.trap_toggle = false;
    }

    pub fn step_ip(&mut self, x: u16) {
        self.ip = self.ip.wrapping_add(x);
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
}

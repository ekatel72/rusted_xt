#![allow(unused)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

/* these come from the Intel 80186 datasheet */
pub(super) const CYCLES_80186: [u64; 189] = [
    45, 28, /* exception, IRET */
    0, 2, 4, 3, /* INTs */
    2, /* segment overrides */
    2, 2, 3, /* flag operations */
    8, 7, 19, 15, /* arithmetic adjusts */
    4, 4, /* decimal adjusts */
    2, 4, /* sign extension */
    2, 18, 6, 2, 6, 11, /* misc */
    14, 14, 14, /* direct JMPs */
    11, 17, 26, /* indirect JMPs */
    15, 23, /* direct CALLs */
    13, 19, 38, /* indirect CALLs */
    16, 22, 18, 25, /* returns */
    4, 13, 5, 15, /* conditional JMPs */
    6, 16, 6, 16, /* loops */
    10, 10, 8, 8, /* port reads */
    9, 9, 7, 7, /* port writes */
    2, 9, 12, /* move, 8-bit */
    3, 12, /* move, 8-bit immediate */
    2, 9, 12, /* move, 16-bit */
    4, 13, /* move, 16-bit immediate */
    8, 8, 9, 9, /* move, AL/AX memory */
    2, 11, 2, 11, /* move, segment registers */
    4, 17, /* exchange, 8-bit */
    4, 17, 3, /* exchange, 16-bit */
    10, 16, 9, 9, /* pushes */
    10, 20, 8, 8, /* pops */
    3, 10, 10, /* ALU ops, 8-bit */
    4, 16, 10, /* ALU ops, 8-bit immediate */
    3, 10, 10, /* ALU ops, 16-bit */
    4, 16, 10, /* ALU ops, 16-bit immediate */
    4, 16, 10, /* ALU ops, 16-bit w/8-bit immediate */
    26, 35, 32, 41, /* MUL */
    25, 34, 31, 40, /* IMUL */
    29, 38, 35, 44, /* DIV */
    44, 53, 50, 59, /* IDIV */
    3, 3, 15, 15, /* INC/DEC */
    3, 3, 10, 10, /* NEG/NOT */
    2, 5, 1, /* reg shift/rotate */
    15, 17, 1, /* m8 shift/rotate */
    15, 17, 1, /* m16 shift/rotate */
    22, 5, 22, /* CMPS 8-bit */
    22, 5, 22, /* CMPS 16-bit */
    15, 5, 15, /* SCAS 8-bit */
    15, 5, 15, /* SCAS 16-bit */
    12, 6, 11, /* LODS 8-bit */
    12, 6, 11, /* LODS 16-bit */
    10, 6, 9, /* STOS 8-bit */
    10, 6, 9, /* STOS 16-bit */
    14, 8, 8, /* MOVS 8-bit */
    14, 8, 8, /* MOVS 16-bit */
    14, 8, 8, /* (80186) INS 8-bit */
    14, 8, 8, /* (80186) INS 16-bit */
    14, 8, 8, /* (80186) OUTS 8-bit */
    14, 8, 8, /* (80186) OUTS 16-bit */
    14, 68, 83, /* (80186) PUSH immediate, PUSHA/POPA */
    22, 29, /* (80186) IMUL immediate 8-bit */
    25, 32, /* (80186) IMUL immediate 16-bit */
    15, 25, 4, 16, 8,  /* (80186) ENTER/LEAVE */
    33, /* (80186) BOUND */
];
/* these come from the MAME Project */
#[repr(u8)]
#[derive(Copy, Clone)]
pub(super) enum TimingType {
    Exception = 0,
    Iret = 1,
    Int3,
    IntImm,
    IntoNt,
    IntoT,
    Override,
    FlagOps,
    Lahf,
    Sahf,
    Aaa,
    Aas,
    Aam,
    Aad,
    Daa,
    Das,
    Cbw,
    Cwd,
    Hlt,
    LoadPtr,
    Lea,
    Nop,
    Wait,
    Xlat,
    JmpShort,
    JmpNear,
    JmpFar,
    JmpR16,
    JmpM16,
    JmpM32,
    CallNear,
    CallFar,
    CallR16,
    CallM16,
    CallM32,
    RetNear,
    RetFar,
    RetNearImm,
    RetFarImm,
    JccNt,
    JccT,
    JcxzNt,
    JcxzT,
    LoopNt,
    LoopT,
    LoopeNt,
    LoopeT,
    InImm8,
    InImm16,
    InDx8,
    InDx16,
    OutImm8,
    OutImm16,
    OutDx8,
    OutDx16,
    MovRr8,
    MovRm8,
    MovMr8,
    MovRi8,
    MovMi8,
    MovRr16,
    MovRm16,
    MovMr16,
    MovRi16,
    MovMi16,
    MovAm8,
    MovAm16,
    MovMa8,
    MovMa16,
    MovSr,
    MovSm,
    MovRs,
    MovMs,
    XchgRr8,
    XchgRm8,
    XchgRr16,
    XchgRm16,
    XchgAr16,
    PushR16,
    PushM16,
    PushSeg,
    Pushf,
    PopR16,
    PopM16,
    PopSeg,
    Popf,
    AluRr8,
    AluRm8,
    AluMr8,
    AluRi8,
    AluMi8,
    AluMi8Ro,
    AluRr16,
    AluRm16,
    AluMr16,
    AluRi16,
    AluMi16,
    AluMi16Ro,
    AluR16i8,
    AluM16i8,
    AluM16i8Ro,
    MulR8,
    MulR16,
    MulM8,
    MulM16,
    ImulR8,
    ImulR16,
    ImulM8,
    ImulM16,
    DivR8,
    DivR16,
    DivM8,
    DivM16,
    IdivR8,
    IdivR16,
    IdivM8,
    IdivM16,
    IncdecR8,
    IncdecR16,
    IncdecM8,
    IncdecM16,
    NegnotR8,
    NegnotR16,
    NegnotM8,
    NegnotM16,
    RotReg1,
    RotRegBase,
    RotRegBit,
    RotM8_1,
    RotM8Base,
    RotM8Bit,
    RotM16_1,
    RotM16Base,
    RotM16Bit,
    Cmps8,
    RepCmps8Base,
    RepCmps8Count,
    Cmps16,
    RepCmps16Base,
    RepCmps16Count,
    Scas8,
    RepScas8Base,
    RepScas8Count,
    Scas16,
    RepScas16Base,
    RepScas16Count,
    Lods8,
    RepLods8Base,
    RepLods8Count,
    Lods16,
    RepLods16Base,
    RepLods16Count,
    Stos8,
    RepStos8Base,
    RepStos8Count,
    Stos16,
    RepStos16Base,
    RepStos16Count,
    Movs8,
    RepMovs8Base,
    RepMovs8Count,
    Movs16,
    RepMovs16Base,
    RepMovs16Count,
    Ins8,
    RepIns8Base,
    RepIns8Count,
    Ins16,
    RepIns16Base,
    RepIns16Count,
    Outs8,
    RepOuts8Base,
    RepOuts8Count,
    Outs16,
    RepOuts16Base,
    RepOuts16Count,
    PushImm,
    Pusha,
    Popa,
    ImulRri8,
    ImulRmi8,
    ImulRri16,
    ImulRmi16,
    Enter0,
    Enter1,
    EnterBase,
    EnterCount,
    Leave,
    Bound,
}

use crate::machine::{
    memory_map::{MemoryError, MemoryMap},
    ports::{Ports, PortsPair},
    Machine,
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
    pub(super) cycles: u64,
    pub(super) skip_intr: bool,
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
            cycles: 0,
            skip_intr: false,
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

    pub fn skip_intr(&mut self) -> bool {
        if self.skip_intr {
            self.skip_intr = false;
            return true;
        }
        false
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

    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    pub fn add_cycles(&mut self, cycles: u64) {
        self.cycles += cycles;
    }

    pub fn add_cycles_m(&mut self, reg_cyl: u64, mem_cyl: u64) {
        let cycles = if self.mode == 0b11 { reg_cyl } else { mem_cyl };
        self.cycles += cycles;
    }
}

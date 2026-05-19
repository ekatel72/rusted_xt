#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use std::{cell::RefCell, collections::VecDeque, rc::Rc};

use crate::cpu::ports::PortsPair;
use crate::cpu::{memory_map::MemoryMap, ports::Ports};
use crate::machine::{MACHINE_t, Machine};
use crate::types::{ReadB, ReadW, WriteB, WriteW};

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
pub union _bytewordregs_ {
    pub wordregs: [u16; 8usize],
    pub byteregs: [u8; 16usize],
}

pub struct CPU_t {
    pub regs: _bytewordregs_,
    pub opcode: u8,
    pub segoverride: u8,
    pub reptype: u8,
    pub hltstate: u8,
    pub segregs: [u16; 4usize],
    pub savecs: u16,
    pub saveip: u16,
    pub ip: u16,
    pub useseg: u16,
    pub oldsp: u16,
    pub tempcf: u8,
    pub oldcf: u8,
    pub cf: u8,
    pub pf: u8,
    pub af: u8,
    pub zf: u8,
    pub sf: u8,
    pub tf: u8,
    pub ifl: u8,
    pub df: u8,
    pub of: u8,
    pub mode: u8,
    pub reg: u8,
    pub rm: u8,
    pub oper1: u16,
    pub oper2: u16,
    pub res16: u16,
    pub disp16: u16,
    pub temp16: u16,
    pub dummy: u16,
    pub stacksize: u16,
    pub frametemp: u16,
    pub oper1b: u8,
    pub oper2b: u8,
    pub res8: u8,
    pub disp8: u8,
    pub temp8: u8,
    pub nestlev: u8,
    pub addrbyte: u8,
    pub temp1: u32,
    pub temp2: u32,
    pub temp3: u32,
    pub temp4: u32,
    pub temp5: u32,
    pub temp32: u32,
    pub tempaddr32: u32,
    pub ea: u32,
    pub result: i32,
    pub trap_toggle: u16,
    pub totalexec: u64,
    pub firstip: u16,
    pub int_callback: [Option<Rc<RefCell<dyn FnMut(&mut MACHINE_t, u8)>>>; 256usize],
    pub ports: Ports,
    pub memmap: MemoryMap,
}

impl CPU_t {
    pub fn new() -> CPU_t {
        CPU_t {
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
            int_callback: [const { None }; 256usize],
            ports: Ports::new(),
            memmap: MemoryMap::new(),
        }
    }

    pub fn register_ports_cbs(
        &mut self,
        start: u32,
        mut readb: VecDeque<Option<ReadB>>,
        mut readw: VecDeque<Option<ReadW>>,
        mut writeb: VecDeque<Option<WriteB>>,
        mut writew: VecDeque<Option<WriteW>>,
    ) {
        self.ports
            .register_callbacks(start, readb, readw, writeb, writew);
    }

    pub fn reqister_ranges(
        &mut self,
        read8_pair: PortsPair,
        read16_pair: Option<PortsPair>,
        write8_pair: Option<PortsPair>,
        write16_pair: Option<PortsPair>,
    ) {
        self.ports
            .reqister_ranges(read8_pair, read16_pair, write8_pair, write16_pair);
    }
}

#![allow(unused)]

use serde::{Serialize, Serializer};

pub const CF_MASK: u16 = 0b000000000001;
pub const PF_MASK: u16 = 0b000000000100;
pub const AF_MASK: u16 = 0b000000010000;
pub const ZF_MASK: u16 = 0b000001000000;
pub const SF_MASK: u16 = 0b000010000000;
pub const TF_MASK: u16 = 0b000100000000;
pub const IF_MASK: u16 = 0b001000000000;
pub const DF_MASK: u16 = 0b010000000000;
pub const OF_MASK: u16 = 0b100000000000;

pub const MS_HAS_8259: u16 = 0b000000000001;
#[repr(C)]
#[derive(Copy, Clone)]
pub union Register {
    pub word: u16,
    pub byte: [u8; 2usize],
}
impl Serialize for Register {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Safely access the word value for serialization
        let value = unsafe { self.word };
        serializer.serialize_u16(value)
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union EFlags {
    pub bits: u16,
}
impl Serialize for EFlags {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Safely access the bits value for serialization
        let value = unsafe { self.bits };
        serializer.serialize_u16(value)
    }
}
#[repr(C)]
#[derive(Copy, Clone, Serialize)]
pub struct CpuState {
    pub prefix: u8,
    pub opcode: u8,
    pub a_reg: Register,
    pub c_reg: Register,
    pub d_reg: Register,
    pub b_reg: Register,
    pub code_seg: u16,
    pub data_seg: u16,
    pub stack_seg: u16,
    pub extra_seg: u16,
    pub stack_ptr: u16,
    pub base_ptr: u16,
    pub src_idx: u16,
    pub dst_idx: u16,
    pub inst_ptr: u16,
    pub flags: EFlags,
    pub stack: [u8; 16],
    pub post_code: u8,
    pub mod_reg_rm: u8,
}
#[repr(C)]
#[derive(Copy, Clone, Serialize, Default)]
pub struct Pic8259State {
    pub imr: u8,
    pub irr: u8,
    pub isr: u8,
    pub icw_step: u8,
    pub icw: [u8; 5usize],
    pub ocw: [u8; 5usize],
    pub int_offset: u8,
    pub readmode: u8,
}

#[repr(C)]
#[derive(Copy, Clone, Serialize)]
pub struct MachineState {
    pub cpu_state: CpuState,
    pub has_pic_state: bool,
    pub pic_state: Pic8259State,
}
unsafe extern "C" {
    pub fn ms_create_machine_state(opt_flags: u16) -> MachineState;
    pub fn ms_write_model_log(state: *mut MachineState);
    pub fn ms_write_prototype_log(state: *mut MachineState);
}

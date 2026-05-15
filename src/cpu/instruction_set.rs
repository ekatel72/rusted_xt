#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::{
    cpu::types::{
        CPU_t, regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regdh, regdi,
        regdl, regdx, regsi, regsp, regss,
    },
    machine::MACHINE_t,
};

pub static byteregtable: [u8; 8] = [
    regal as u8,
    regcl as u8,
    regdl as u8,
    regbl as u8,
    regah as u8,
    regch as u8,
    regdh as u8,
    regbh as u8,
];

pub static parity: [u8; 0x100] = [
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
];

pub fn cpu_readw(machine: &mut MACHINE_t, addr32: u32) -> u16 {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).memmap.read(machine, addr32) as u16
            | ((*cpu).memmap.read(machine, addr32 + 1) as u16) << 8
    }
}

pub fn cpu_writew(machine: &mut MACHINE_t, addr32: u32, value: u16) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).memmap.write(machine, addr32, value as u8);
        (*cpu).memmap.write(machine, addr32 + 1, (value >> 8) as u8);
    }
}

pub fn flag_szp8(cpu: *mut CPU_t, value: u8) {
    unsafe {
        (*cpu).zf = (value == 0) as u8; /* set or clear zero flag */
        (*cpu).sf = ((value & 0x80) != 0) as u8; /* set or clear sign flag */
        (*cpu).pf = parity[value as usize]; /* retrieve parity state from lookup table */
    }
}

pub fn flag_szp16(cpu: *mut CPU_t, value: u16) {
    unsafe {
        (*cpu).zf = (value == 0) as u8; /* set or clear zero flag */
        (*cpu).sf = ((value & 0x8000) != 0) as u8; /* set or clear sign flag */
        (*cpu).pf = parity[(value & 255) as usize]; /* retrieve parity state from lookup table */
    }
}

pub fn flag_log8(cpu: *mut CPU_t, value: u8) {
    unsafe {
        flag_szp8(cpu, value);
        (*cpu).cf = 0;
        (*cpu).of = 0; /* bitwise logic ops always clear carry and overflow */
    }
}

pub fn flag_log16(cpu: *mut CPU_t, value: u16) {
    unsafe {
        flag_szp16(cpu, value);
        (*cpu).cf = 0;
        (*cpu).of = 0; /* bitwise logic ops always clear carry and overflow */
    }
}

pub fn flag_adc8(cpu: *mut CPU_t, v1: u8, v2: u8, v3: u8) {
    /* v1 = destination operand, v2 = source operand, v3 = carry flag */
    unsafe {
        let dst: u16 = v1 as u16 + v2 as u16 + v3 as u16;
        flag_szp8(cpu, dst as u8);
        (*cpu).of = (((dst ^ v1 as u16) & (dst ^ v2 as u16) & 0x80) == 0x80) as u8; /* set or clear overflow flag */
        (*cpu).cf = ((dst & 0xFF00) != 0) as u8; /* set or clear carry flag */
        (*cpu).af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8; /* set or clear auxilliary flag */
    }
}

pub fn flag_adc16(cpu: *mut CPU_t, v1: u16, v2: u16, v3: u16) {
    unsafe {
        let dst: u32 = v1 as u32 + v2 as u32 + v3 as u32;
        flag_szp16(cpu, dst as u16);
        (*cpu).of = ((((dst ^ v1 as u32) & (dst ^ v2 as u32)) & 0x8000) == 0x8000) as u8;
        (*cpu).cf = ((dst & 0xFFFF0000) != 0) as u8;
        (*cpu).af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_add8(cpu: *mut CPU_t, v1: u8, v2: u8) {
    /* v1 = destination operand, v2 = source operand */
    unsafe {
        let dst = v1 as u16 + v2 as u16;
        flag_szp8(cpu, dst as u8);
        (*cpu).cf = ((dst & 0xFF00) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u16) & (dst ^ v2 as u16) & 0x80) == 0x80) as u8;
        (*cpu).af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_add16(cpu: *mut CPU_t, v1: u16, v2: u16) {
    /* v1 = destination operand, v2 = source operand */
    unsafe {
        let dst = v1 as u32 + v2 as u32;
        flag_szp16(cpu, dst as u16);
        (*cpu).cf = ((dst & 0xFFFF0000) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u32) & (dst ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        (*cpu).af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_sbb8(cpu: *mut CPU_t, v1: u8, v2: u8, v3: u8) {
    /* v1 = destination operand, v2 = source operand, v3 = carry flag */
    unsafe {
        let v2 = v2 + v3;
        let dst = v1 as u16 - v2 as u16;
        flag_szp8(cpu, dst as u8);
        (*cpu).cf = ((dst & 0xFF00) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u16) & (v1 as u16 ^ v2 as u16) & 0x80) == 0x80) as u8;
        (*cpu).af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_sbb16(cpu: *mut CPU_t, v1: u16, v2: u16, v3: u16) {
    /* v1 = destination operand, v2 = source operand, v3 = carry flag */
    unsafe {
        let v2 = v2.wrapping_add(v3);
        let dst = (v1 as u32).wrapping_sub(v2 as u32);
        flag_szp16(cpu, dst as u16);
        (*cpu).cf = ((dst & 0xFFFF0000) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u32) & (v1 as u32 ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        (*cpu).af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_sub8(cpu: *mut CPU_t, v1: u8, v2: u8) {
    /* v1 = destination operand, v2 = source operand */
    unsafe {
        let dst = (v1 as u16).wrapping_sub(v2 as u16);
        flag_szp8(cpu, dst as u8);
        (*cpu).cf = ((dst & 0xFF00) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u16) & (v1 as u16 ^ v2 as u16) & 0x80) == 0x80) as u8;
        (*cpu).af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn flag_sub16(cpu: *mut CPU_t, v1: u16, v2: u16) {
    /* v1 = destination operand, v2 = source operand */
    unsafe {
        let dst = (v1 as u32).wrapping_sub(v2 as u32);
        flag_szp16(cpu, dst as u16);
        (*cpu).cf = ((dst & 0xFFFF0000) != 0) as u8;
        (*cpu).of = (((dst ^ v1 as u32) & (v1 as u32 ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        (*cpu).af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }
}

pub fn op_adc8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu)
            .oper1b
            .wrapping_add((*cpu).oper2b)
            .wrapping_add((*cpu).cf);
        flag_adc8(cpu, (*cpu).oper1b, (*cpu).oper2b, (*cpu).cf);
    }
}

pub fn op_adc16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu)
            .oper1
            .wrapping_add((*cpu).oper2)
            .wrapping_add((*cpu).cf as u16);
        flag_adc16(cpu, (*cpu).oper1, (*cpu).oper2, (*cpu).cf as u16);
    }
}

pub fn op_add8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b.wrapping_add((*cpu).oper2b);
        flag_add8(cpu, (*cpu).oper1b, (*cpu).oper2b);
    }
}

pub fn op_add16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu).oper1.wrapping_add((*cpu).oper2);
        flag_add16(cpu, (*cpu).oper1, (*cpu).oper2);
    }
}

pub fn op_and8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b & (*cpu).oper2b;
        flag_log8(cpu, (*cpu).res8);
    }
}

pub fn op_and16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu).oper1 & (*cpu).oper2;
        flag_log16(cpu, (*cpu).res16);
    }
}

pub fn op_or8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b | (*cpu).oper2b;
        flag_log8(cpu, (*cpu).res8);
    }
}

pub fn op_or16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu).oper1 | (*cpu).oper2;
        flag_log16(cpu, (*cpu).res16);
    }
}

pub fn op_xor8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b ^ (*cpu).oper2b;
        flag_log8(cpu, (*cpu).res8);
    }
}

pub fn op_xor16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu).oper1 ^ (*cpu).oper2;
        flag_log16(cpu, (*cpu).res16);
    }
}

pub fn op_sub8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b.wrapping_sub((*cpu).oper2b);
        flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
    }
}

pub fn op_sub16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu).oper1.wrapping_sub((*cpu).oper2);
        flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
    }
}

pub fn op_sbb8(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res8 = (*cpu).oper1b - ((*cpu).oper2b + (*cpu).cf);
        flag_sbb8(cpu, (*cpu).oper1b, (*cpu).oper2b, (*cpu).cf);
    }
}

pub fn op_sbb16(cpu: *mut CPU_t) {
    unsafe {
        (*cpu).res16 = (*cpu)
            .oper1
            .wrapping_sub((*cpu).oper2.wrapping_add((*cpu).cf as u16));
        flag_sbb16(cpu, (*cpu).oper1, (*cpu).oper2, (*cpu).cf as u16);
    }
}

pub fn getea(cpu: *mut CPU_t, rmval: u8) {
    unsafe {
        let mut tempea: u32 = 0;

        match (*cpu).mode {
            0 => match rmval {
                0 => {
                    tempea = (*cpu).regs.wordregs[regbx] as u32 + (*cpu).regs.wordregs[regsi] as u32
                }
                1 => {
                    tempea = (*cpu).regs.wordregs[regbx] as u32 + (*cpu).regs.wordregs[regdi] as u32
                }
                2 => {
                    tempea = (*cpu).regs.wordregs[regbp] as u32 + (*cpu).regs.wordregs[regsi] as u32
                }
                3 => {
                    tempea = (*cpu).regs.wordregs[regbp] as u32 + (*cpu).regs.wordregs[regdi] as u32
                }
                4 => tempea = (*cpu).regs.wordregs[regsi] as u32,
                5 => tempea = (*cpu).regs.wordregs[regdi] as u32,
                6 => tempea = (*cpu).disp16 as u32,
                7 => tempea = (*cpu).regs.wordregs[regbx] as u32,
                _ => {}
            },
            1 | 2 => match rmval {
                0 => {
                    tempea = (*cpu).regs.wordregs[regbx] as u32
                        + (*cpu).regs.wordregs[regsi] as u32
                        + (*cpu).disp16 as u32
                }
                1 => {
                    tempea = (*cpu).regs.wordregs[regbx] as u32
                        + (*cpu).regs.wordregs[regdi] as u32
                        + (*cpu).disp16 as u32
                }
                2 => {
                    tempea = (*cpu).regs.wordregs[regbp] as u32
                        + (*cpu).regs.wordregs[regsi] as u32
                        + (*cpu).disp16 as u32
                }
                3 => {
                    tempea = (*cpu).regs.wordregs[regbp] as u32
                        + (*cpu).regs.wordregs[regdi] as u32
                        + (*cpu).disp16 as u32
                }
                4 => tempea = (*cpu).regs.wordregs[regsi] as u32 + (*cpu).disp16 as u32,
                5 => tempea = (*cpu).regs.wordregs[regdi] as u32 + (*cpu).disp16 as u32,
                6 => tempea = (*cpu).regs.wordregs[regbp] as u32 + (*cpu).disp16 as u32,
                7 => tempea = (*cpu).regs.wordregs[regbx] as u32 + (*cpu).disp16 as u32,
                _ => {}
            },
            _ => {}
        }

        (*cpu).ea = (tempea & 0xFFFF) + (((*cpu).useseg as u32) << 4);
    }
}

pub fn push(machine: &mut MACHINE_t, pushval: u16) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).regs.wordregs[regsp] = (*cpu).regs.wordregs[regsp].wrapping_sub(2);
        cpu_writew(
            machine,
            (((*cpu).segregs[regss] as u32) << 4).wrapping_add((*cpu).regs.wordregs[regsp] as u32),
            pushval,
        );
    }
}

pub fn pop(machine: &mut MACHINE_t) -> u16 {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        let tempval: u16 = cpu_readw(
            machine,
            (((*cpu).segregs[regss] as u32) << 4).wrapping_add((*cpu).regs.wordregs[regsp] as u32),
        );
        (*cpu).regs.wordregs[regsp] = (*cpu).regs.wordregs[regsp].wrapping_add(2);
        tempval
    }
}

pub fn cpu_reset(cpu: *mut CPU_t) {
    unsafe {
        for i in 0..256 {
            (*cpu).int_callback[i] = None;
        }
        (*cpu).segregs[regcs] = 0xFFFF;
        (*cpu).ip = 0x0000;
        (*cpu).hltstate = 0;
        (*cpu).trap_toggle = 0;
    }
}

pub fn readrm16(machine: &mut MACHINE_t, rmval: u8) -> u16 {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if (*cpu).mode < 3 {
            getea(cpu, rmval);
            return (*cpu).memmap.read(machine, (*cpu).ea) as u16
                | (((*cpu).memmap.read(machine, (*cpu).ea.wrapping_add(1)) as u16) << 8);
        }
        (*cpu).regs.wordregs[rmval as usize]
    }
}

pub fn readrm8(machine: &mut MACHINE_t, rmval: u8) -> u8 {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if (*cpu).mode < 3 {
            getea(cpu, rmval);
            return (*cpu).memmap.read(machine, (*cpu).ea);
        }
        (*cpu).regs.byteregs[byteregtable[rmval as usize] as usize]
    }
}

pub fn writerm16(machine: &mut MACHINE_t, rmval: u8, value: u16) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if (*cpu).mode < 3 {
            getea(cpu, rmval);
            (*cpu)
                .memmap
                .write(machine, (*cpu).ea, (value & 0xFF) as u8);
            (*cpu)
                .memmap
                .write(machine, (*cpu).ea.wrapping_add(1), (value >> 8) as u8);
        } else {
            (*cpu).regs.wordregs[rmval as usize] = value;
        }
    }
}

pub fn writerm8(machine: &mut MACHINE_t, rmval: u8, value: u8) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if (*cpu).mode < 3 {
            getea(cpu, rmval);
            (*cpu).memmap.write(machine, (*cpu).ea, value);
        } else {
            (*cpu).regs.byteregs[byteregtable[rmval as usize] as usize] = value;
        }
    }
}

pub fn op_grp2_8(cpu: *mut CPU_t, cnt: u8) -> u8 {
    unsafe {
        let mut s: u16;
        let mut oldcf: u16;
        let mut msb: u16;

        s = (*cpu).oper1b as u16;
        let cnt = cnt & 0x1F;

        match (*cpu).reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=cnt as u16 {
                    (*cpu).cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = s << 1;
                    s = s | ((*cpu).cf as u16);
                }
                (*cpu).of = if cnt == 1 {
                    if ((s & 0x80) != 0) && ((*cpu).cf != 0) {
                        1
                    } else {
                        0
                    }
                } else {
                    0
                };
            }
            1 => {
                /* ROR r/m8 */
                for _ in 1..=cnt as u16 {
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | (((*cpu).cf as u16) << 7);
                }
                if cnt == 1 {
                    (*cpu).of = ((s >> 7) ^ ((s >> 6) & 1)) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=cnt as u16 {
                    oldcf = (*cpu).cf as u16;
                    (*cpu).cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = s << 1;
                    s = s | oldcf;
                }
                if cnt == 1 {
                    (*cpu).of = ((*cpu).cf as u16 ^ ((s >> 7) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=cnt as u16 {
                    oldcf = (*cpu).cf as u16;
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | (oldcf << 7);
                }
                if cnt == 1 {
                    (*cpu).of = (((s >> 7) ^ ((s >> 6) & 1)) & 0xFF) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=cnt as u16 {
                    (*cpu).cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = (s << 1) & 0xFF;
                }
                (*cpu).of = if (cnt == 1) && (((*cpu).cf as u16) == (s >> 7)) {
                    0
                } else {
                    1
                };
                flag_szp8(cpu, s as u8);
            }
            5 => {
                /* SHR r/m8 */
                (*cpu).of = if (cnt == 1) && ((s & 0x80) != 0) {
                    1
                } else {
                    0
                };
                for _ in 1..=cnt as u16 {
                    (*cpu).cf = (s & 1) as u8;
                    s = s >> 1;
                }
                flag_szp8(cpu, s as u8);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=cnt as u16 {
                    msb = s & 0x80;
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | msb;
                }
                (*cpu).of = 0;
                flag_szp8(cpu, s as u8);
            }
            _ => {}
        }

        (s & 0xFF) as u8
    }
}

pub fn op_grp2_16(cpu: *mut CPU_t, cnt: u8) -> u16 {
    unsafe {
        let mut s: u32 = (*cpu).oper1 as u32;
        let mut oldcf: u32;
        let mut msb: u32;
        let cnt = cnt & 0x1F;

        match (*cpu).reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=cnt as u32 {
                    (*cpu).cf = ((s & 0x8000) != 0) as u8;
                    s = s << 1;
                    s = s | (*cpu).cf as u32;
                }
                if cnt == 1 {
                    (*cpu).of = ((*cpu).cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            1 => {
                /* ROR r/m8 */
                for _ in 1..=cnt as u32 {
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | (((*cpu).cf as u32) << 15);
                }
                if cnt == 1 {
                    (*cpu).of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=cnt as u32 {
                    oldcf = (*cpu).cf as u32;
                    (*cpu).cf = ((s & 0x8000) != 0) as u8;
                    s = s << 1;
                    s = s | oldcf;
                }
                if cnt == 1 {
                    (*cpu).of = ((*cpu).cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=cnt as u32 {
                    oldcf = (*cpu).cf as u32;
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | (oldcf << 15);
                }
                if cnt == 1 {
                    (*cpu).of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=cnt as u32 {
                    (*cpu).cf = ((s & 0x8000) != 0) as u8;
                    s = (s << 1) & 0xFFFF;
                }
                (*cpu).of = if cnt == 1 && (*cpu).cf as u32 == (s >> 15) {
                    0
                } else {
                    1
                };
                flag_szp16(cpu, s as u16);
            }
            5 => {
                /* SHR r/m8 */
                (*cpu).of = if cnt == 1 && (s & 0x8000) != 0 { 1 } else { 0 };
                for _ in 1..=cnt as u32 {
                    (*cpu).cf = (s & 1) as u8;
                    s = s >> 1;
                }
                flag_szp16(cpu, s as u16);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=cnt as u32 {
                    msb = s & 0x8000;
                    (*cpu).cf = (s & 1) as u8;
                    s = (s >> 1) | msb;
                }
                (*cpu).of = 0;
                flag_szp16(cpu, s as u16);
            }
            _ => {}
        }
        (s & 0xFFFF) as u16
    }
}

pub fn op_div8(machine: &mut MACHINE_t, valdiv: u16, divisor: u8) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if divisor == 0 {
            cpu_intcall(machine, 0);
            return;
        }

        if (valdiv / divisor as u16) > 0xFF {
            cpu_intcall(machine, 0);
            return;
        }

        (*cpu).regs.byteregs[regah] = (valdiv % divisor as u16) as u8;
        (*cpu).regs.byteregs[regal] = (valdiv / divisor as u16) as u8;
    }
}

pub fn op_idiv8(machine: &mut MACHINE_t, valdiv: u16, divisor: u8) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        let s1: u16;
        let s2: u16;
        let d1: u16;
        let d2: u16;
        let sign: bool;

        if divisor == 0 {
            cpu_intcall(machine, 0);
            return;
        }

        s1 = valdiv;
        s2 = divisor as u16;
        sign = ((s1 ^ s2) & 0x8000) != 0;
        let s1 = if s1 < 0x8000 { s1 } else { (!s1 + 1) & 0xffff };
        let s2 = if s2 < 0x8000 { s2 } else { (!s2 + 1) & 0xffff };
        d1 = s1 / s2;
        d2 = s1 % s2;
        if (d1 & 0xFF00) != 0 {
            cpu_intcall(machine, 0);
            return;
        }

        let d1 = if sign { (!d1 + 1) & 0xff } else { d1 };
        let d2 = if sign { (!d2 + 1) & 0xff } else { d2 };

        (*cpu).regs.byteregs[regah] = d2 as u8;
        (*cpu).regs.byteregs[regal] = d1 as u8;
    }
}

pub fn makeflagsword(x: *mut CPU_t) -> u16 {
    unsafe {
        2 | (*x).cf as u16
            | ((*x).pf as u16) << 2
            | ((*x).af as u16) << 4
            | ((*x).zf as u16) << 6
            | ((*x).sf as u16) << 7
            | ((*x).tf as u16) << 8
            | ((*x).ifl as u16) << 9
            | ((*x).df as u16) << 10
            | ((*x).of as u16) << 11
    }
}

pub fn StepIP(mycpu: *mut CPU_t, x: u16) {
    unsafe {
        (*mycpu).ip += x;
    }
}

pub fn segbase(x: u16) -> u32 {
    (x as u32) << 4
}

pub fn getmem16(machine: &mut MACHINE_t, x: u16, y: u16) -> u16 {
    cpu_readw(machine, segbase(x) + y as u32)
}

pub fn cpu_interruptCheck(machine: &mut MACHINE_t) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        /* get next interrupt from the i8259, if any */
        let i8259 = &mut machine.i8259;
        if (*cpu).trap_toggle == 0 && ((*cpu).ifl != 0 && (i8259.irr() & !i8259.imr()) != 0) {
            (*cpu).hltstate = 0;
            let nextintr = i8259.nextintr();
            cpu_intcall(machine, nextintr);
        }
    }
}

pub fn cpu_intcall(machine: &mut MACHINE_t, intnum: u8) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if let Some(elem) = (*cpu).int_callback[intnum as usize].as_mut() {
            let mut cb = elem.borrow_mut();
            cb(machine, intnum);
            return;
        }
        push(machine, makeflagsword(cpu));
        push(machine, (*cpu).segregs[regcs]);
        push(machine, (*cpu).ip);
        (*cpu).segregs[regcs] = getmem16(machine, 0, (intnum.wrapping_mul(4) + 2) as u16);
        (*cpu).ip = getmem16(machine, 0, (intnum.wrapping_mul(4)) as u16);
        (*cpu).ifl = 0;
        (*cpu).tf = 0;
    }
}

pub fn getmem8(machine: &mut MACHINE_t, x: u16, y: u16) -> u8 {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).memmap.read(machine, segbase(x) + y as u32)
    }
}

pub fn signext(value: u8) -> i16 {
    value as i8 as i16
}

pub fn putmem8(machine: &mut MACHINE_t, x: u16, y: u16, z: u8) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).memmap.write(machine, segbase(x) + y as u32, z);
    }
}

pub fn putmem16(machine: &mut MACHINE_t, x: u16, y: u16, z: u16) {
    cpu_writew(machine, segbase(x) + y as u32, z);
}

pub fn signext32(value: i16) -> i32 {
    value as i32
}

pub fn getreg16(mycpu: *mut CPU_t, regid: u8) -> u16 {
    unsafe { (*mycpu).regs.wordregs[regid as usize] }
}

pub fn getreg8(mycpu: *mut CPU_t, regid: u8) -> u8 {
    unsafe { (*mycpu).regs.byteregs[byteregtable[regid as usize] as usize] }
}

pub fn putreg16(mycpu: *mut CPU_t, regid: u8, writeval: u16) {
    unsafe { (*mycpu).regs.wordregs[regid as usize] = writeval }
}

pub fn putreg8(mycpu: *mut CPU_t, regid: u8, writeval: u16) {
    unsafe {
        (*mycpu).regs.byteregs[byteregtable[regid as usize] as usize] = writeval as u8;
    }
}

pub fn getsegreg(mycpu: *mut CPU_t, regid: u8) -> u16 {
    unsafe { (*mycpu).segregs[regid as usize] }
}

pub fn putsegreg(mycpu: *mut CPU_t, regid: u8, writeval: u16) {
    unsafe { (*mycpu).segregs[regid as usize] = writeval }
}

pub fn decodeflagsword(x: *mut CPU_t, y: u16) {
    unsafe {
        let tmp = y;
        (*x).cf = (tmp & 1) as u8;
        (*x).pf = ((tmp >> 2) & 1) as u8;
        (*x).af = ((tmp >> 4) & 1) as u8;
        (*x).zf = ((tmp >> 6) & 1) as u8;
        (*x).sf = ((tmp >> 7) & 1) as u8;
        (*x).tf = ((tmp >> 8) & 1) as u8;
        (*x).ifl = ((tmp >> 9) & 1) as u8;
        (*x).df = ((tmp >> 10) & 1) as u8;
        (*x).of = ((tmp >> 11) & 1) as u8;
    }
}

pub fn modregrm(machine: &mut MACHINE_t) {
    unsafe {
        let x: *mut CPU_t = machine.cpu_ptr();
        (*x).addrbyte = getmem8(machine, (*x).segregs[regcs], (*x).ip);
        StepIP(x, 1);
        (*x).mode = (*x).addrbyte >> 6;
        (*x).reg = ((*x).addrbyte >> 3) & 7;
        (*x).rm = (*x).addrbyte & 7;
        match (*x).mode {
            0 => {
                if (*x).rm == 6 {
                    (*x).disp16 = getmem16(machine, (*x).segregs[regcs], (*x).ip);
                    StepIP(x, 2);
                }
                if (((*x).rm == 2) || ((*x).rm == 3)) && (*x).segoverride == 0 {
                    (*x).useseg = (*x).segregs[regss];
                }
            }
            1 => {
                (*x).disp16 = signext(getmem8(machine, (*x).segregs[regcs], (*x).ip)) as u16;
                StepIP(x, 1);
                if (((*x).rm == 2) || ((*x).rm == 3) || ((*x).rm == 6)) && (*x).segoverride == 0 {
                    (*x).useseg = (*x).segregs[regss];
                }
            }
            2 => {
                (*x).disp16 = getmem16(machine, (*x).segregs[regcs], (*x).ip);
                StepIP(x, 2);
                if (((*x).rm == 2) || ((*x).rm == 3) || ((*x).rm == 6)) && (*x).segoverride == 0 {
                    (*x).useseg = (*x).segregs[regss];
                }
            }
            _ => {
                (*x).disp8 = 0;
                (*x).disp16 = 0;
            }
        }
    }
}

pub fn op_grp3_8(machine: &mut MACHINE_t) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        (*cpu).oper1 = signext((*cpu).oper1b) as u16;
        (*cpu).oper2 = signext((*cpu).oper2b) as u16;

        match (*cpu).reg {
            0 | 1 => {
                /* TEST */
                flag_log8(
                    cpu,
                    (*cpu).oper1b & getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip),
                );
                (*cpu).ip = (*cpu).ip.wrapping_add(1);
            }
            2 => {
                /* NOT */
                (*cpu).res8 = !(*cpu).oper1b;
            }
            3 => {
                /* NEG */
                (*cpu).res8 = (!(*cpu).oper1b).wrapping_add(1);
                flag_sub8(cpu, 0, (*cpu).oper1b);
                (*cpu).cf = if (*cpu).res8 == 0 { 0 } else { 1 };
            }
            4 => {
                /* MUL */
                (*cpu).temp1 = (*cpu).oper1b as u32 * (*cpu).regs.byteregs[regal] as u32;
                (*cpu).regs.wordregs[regax] = ((*cpu).temp1 & 0xFFFF) as u16;
                flag_szp8(cpu, (*cpu).temp1 as u8);
                if (*cpu).regs.byteregs[regah] != 0 {
                    (*cpu).cf = 1;
                    (*cpu).of = 1;
                } else {
                    (*cpu).cf = 0;
                    (*cpu).of = 0;
                }
            }
            5 => {
                /* IMUL */
                (*cpu).oper1 = signext((*cpu).oper1b) as u16;
                (*cpu).temp1 = signext((*cpu).regs.byteregs[regal]) as u32;
                (*cpu).temp2 = (*cpu).oper1 as u32;
                if ((*cpu).temp1 & 0x80) == 0x80 {
                    (*cpu).temp1 |= 0xFFFFFF00;
                }
                if ((*cpu).temp2 & 0x80) == 0x80 {
                    (*cpu).temp2 |= 0xFFFFFF00;
                }
                (*cpu).temp3 = (((*cpu).temp1 as i32 * (*cpu).temp2 as i32) as u32) & 0xFFFF;
                (*cpu).regs.wordregs[regax] = ((*cpu).temp3 & 0xFFFF) as u16;
                if (*cpu).regs.byteregs[regah] != 0 {
                    (*cpu).cf = 1;
                    (*cpu).of = 1;
                } else {
                    (*cpu).cf = 0;
                    (*cpu).of = 0;
                }
            }
            6 => {
                /* DIV */
                op_div8(machine, (*cpu).regs.wordregs[regax], (*cpu).oper1b);
            }
            7 => {
                /* IDIV */
                op_idiv8(machine, (*cpu).regs.wordregs[regax], (*cpu).oper1b);
            }
            _ => {}
        }
    }
}

pub fn op_div16(machine: &mut MACHINE_t, valdiv: u32, divisor: u16) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        if divisor == 0 {
            cpu_intcall(machine, 0);
            return;
        }

        if (valdiv / divisor as u32) > 0xFFFF {
            cpu_intcall(machine, 0);
            return;
        }

        (*cpu).regs.wordregs[regdx] = (valdiv % divisor as u32) as u16;
        (*cpu).regs.wordregs[regax] = (valdiv / divisor as u32) as u16;
    }
}

pub fn op_idiv16(machine: &mut MACHINE_t, valdiv: u32, divisor: u16) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        let mut d1: u32;
        let mut d2: u32;
        let mut s1: u32;
        let mut s2: u32;
        let sign: bool;

        if divisor == 0 {
            cpu_intcall(machine, 0);
            return;
        }

        s1 = valdiv;
        s2 = divisor as u32;
        s2 = if (s2 & 0x8000) != 0 {
            s2 | 0xffff0000
        } else {
            s2
        };
        sign = ((s1 ^ s2) & 0x80000000) != 0;
        s1 = if s1 < 0x80000000 {
            s1
        } else {
            (!s1 + 1) & 0xffffffff
        };
        s2 = if s2 < 0x80000000 {
            s2
        } else {
            (!s2 + 1) & 0xffffffff
        };
        d1 = s1 / s2;
        d2 = s1 % s2;
        if (d1 & 0xFFFF0000) != 0 {
            cpu_intcall(machine, 0);
            return;
        }

        if sign {
            d1 = (!d1.wrapping_add(1)) & 0xffff;
            d2 = (!d2.wrapping_add(1)) & 0xffff;
        }

        (*cpu).regs.wordregs[regax] = d1 as u16;
        (*cpu).regs.wordregs[regdx] = d2 as u16;
    }
}

pub fn op_grp3_16(machine: &mut MACHINE_t) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        match (*cpu).reg {
            0 | 1 => {
                /* test */
                flag_log16(
                    cpu,
                    (*cpu).oper1 & getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip),
                );
                (*cpu).ip = (*cpu).ip.wrapping_add(2);
            }
            2 => {
                /* not */
                (*cpu).res16 = !(*cpu).oper1;
            }
            3 => {
                /* neg */
                (*cpu).res16 = (!(*cpu).oper1).wrapping_add(1);
                flag_sub16(cpu, 0, (*cpu).oper1);
                (*cpu).cf = if (*cpu).res16 != 0 { 1 } else { 0 };
            }
            4 => {
                /* mul */
                (*cpu).temp1 = (*cpu).oper1 as u32 * (*cpu).regs.wordregs[regax] as u32;
                (*cpu).regs.wordregs[regax] = ((*cpu).temp1 & 0xffff) as u16;
                (*cpu).regs.wordregs[regdx] = ((*cpu).temp1 >> 16) as u16;
                flag_szp16(cpu, (*cpu).temp1 as u16);
                if (*cpu).regs.wordregs[regdx] != 0 {
                    (*cpu).cf = 1;
                    (*cpu).of = 1;
                } else {
                    (*cpu).cf = 0;
                    (*cpu).of = 0;
                }
            }
            5 => {
                /* imul */
                (*cpu).temp1 = (*cpu).regs.wordregs[regax] as u32;
                (*cpu).temp2 = (*cpu).oper1 as u32;
                if ((*cpu).temp1 & 0x8000) != 0 {
                    (*cpu).temp1 |= 0xffff0000;
                }
                if ((*cpu).temp2 & 0x8000) != 0 {
                    (*cpu).temp2 |= 0xffff0000;
                }
                (*cpu).temp3 = (*cpu).temp1.wrapping_mul((*cpu).temp2);
                (*cpu).regs.wordregs[regax] = ((*cpu).temp3 & 0xffff) as u16;
                (*cpu).regs.wordregs[regdx] = ((*cpu).temp3 >> 16) as u16;
                if (*cpu).regs.wordregs[regdx] != 0 {
                    (*cpu).cf = 1;
                    (*cpu).of = 1;
                } else {
                    (*cpu).cf = 0;
                    (*cpu).of = 0;
                }
            }
            6 => {
                /* div */
                op_div16(
                    machine,
                    ((*cpu).regs.wordregs[regdx] as u32) << 16 | (*cpu).regs.wordregs[regax] as u32,
                    (*cpu).oper1,
                );
            }
            7 => {
                /* idiv */
                op_idiv16(
                    machine,
                    ((*cpu).regs.wordregs[regdx] as u32) << 16 | (*cpu).regs.wordregs[regax] as u32,
                    (*cpu).oper1,
                );
            }
            _ => {}
        }
    }
}

pub fn cpu_registerIntCallback(
    cpu: *mut CPU_t,
    interrupt: u8,
    cb: Rc<RefCell<dyn FnMut(&mut MACHINE_t, u8)>>,
) {
    unsafe {
        (*cpu).int_callback[interrupt as usize] = Some(cb);
    }
}

pub fn op_grp5(machine: &mut MACHINE_t) {
    unsafe {
        let cpu: *mut CPU_t = machine.cpu_ptr();
        match (*cpu).reg {
            0 => {
                /* inc ev */
                (*cpu).oper2 = 1;
                (*cpu).tempcf = (*cpu).cf;
                op_add16(cpu);
                (*cpu).cf = (*cpu).tempcf;
                writerm16(machine, (*cpu).rm, (*cpu).res16);
            }
            1 => {
                /* dec ev */
                (*cpu).oper2 = 1;
                (*cpu).tempcf = (*cpu).cf;
                op_sub16(cpu);
                (*cpu).cf = (*cpu).tempcf;
                writerm16(machine, (*cpu).rm, (*cpu).res16);
            }
            2 => {
                /* call ev */
                push(machine, (*cpu).ip);
                (*cpu).ip = (*cpu).oper1;
            }
            3 => {
                /* call mp */
                push(machine, (*cpu).segregs[regcs]);
                push(machine, (*cpu).ip);
                getea(cpu, (*cpu).rm);
                let mut memmap = (*cpu).memmap.clone();
                (*cpu).ip = memmap.read(machine, (*cpu).ea) as u16
                    | (memmap.read(machine, (*cpu).ea.wrapping_add(1)) as u16) << 8;
                (*cpu).segregs[regcs] = memmap.read(machine, (*cpu).ea.wrapping_add(2)) as u16
                    | (memmap.read(machine, (*cpu).ea.wrapping_add(3)) as u16) << 8;
            }
            4 => {
                /* jmp ev */
                (*cpu).ip = (*cpu).oper1;
            }
            5 => {
                /* jmp mp */
                getea(cpu, (*cpu).rm);
                let mut memmap = (*cpu).memmap.clone();
                (*cpu).ip = memmap.read(machine, (*cpu).ea) as u16
                    | (memmap.read(machine, (*cpu).ea.wrapping_add(1)) as u16) << 8;
                (*cpu).segregs[regcs] = memmap.read(machine, (*cpu).ea.wrapping_add(2)) as u16
                    | (memmap.read(machine, (*cpu).ea.wrapping_add(3)) as u16) << 8;
            }
            6 => {
                /* push ev */
                push(machine, (*cpu).oper1);
            }
            _ => {}
        }
    }
}

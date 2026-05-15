#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::{
    cpu::{
        instruction_set::*,
        types::{
            regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regcx, regdh,
            regdi, regdl, regds, regdx, reges, regsi, regsp, regss,
        },
    },
    machine::MACHINE_t,
};

pub fn cpu_exec(machine: &mut MACHINE_t) {
    unsafe {
        let cpu = machine.cpu_ptr();
        let execloops = machine.instructionsperloop();
        let mut loopcount: u32 = 0;
        while loopcount < execloops {
            if (*cpu).trap_toggle != 0 {
                cpu_intcall(machine, 1);
            }
            (*cpu).trap_toggle = if (*cpu).tf != 0 { 1 } else { 0 };
            if (*cpu).hltstate != 0 {
                loopcount += 1;
                continue;
            }
            (*cpu).reptype = 0;
            (*cpu).segoverride = 0;
            (*cpu).useseg = (*cpu).segregs[regds];
            (*cpu).firstip = (*cpu).ip;

            let mut docontinue = false;
            while !docontinue {
                (*cpu).segregs[regcs] = (*cpu).segregs[regcs] & 0xFFFF;
                (*cpu).ip = (*cpu).ip & 0xFFFF;
                (*cpu).savecs = (*cpu).segregs[regcs];
                (*cpu).saveip = (*cpu).ip;
                (*cpu).opcode = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                StepIP(cpu, 1);

                match (*cpu).opcode {
                    /* segment prefix check */
                    0x2E => {
                        /* segment (*cpu).segregs[regcs] */
                        (*cpu).useseg = (*cpu).segregs[regcs];
                        (*cpu).segoverride = 1;
                    }
                    0x3E => {
                        /* segment (*cpu).segregs[regds] */
                        (*cpu).useseg = (*cpu).segregs[regds];
                        (*cpu).segoverride = 1;
                    }
                    0x26 => {
                        /* segment (*cpu).segregs[reges] */
                        (*cpu).useseg = (*cpu).segregs[reges];
                        (*cpu).segoverride = 1;
                    }
                    0x36 => {
                        /* segment (*cpu).segregs[regss] */
                        (*cpu).useseg = (*cpu).segregs[regss];
                        (*cpu).segoverride = 1;
                    }
                    /* repetition prefix check */
                    0xF3 => {
                        /* REP/REPE/REPZ */
                        (*cpu).reptype = 1;
                    }
                    0xF2 => {
                        /* REPNE/REPNZ */
                        (*cpu).reptype = 2;
                    }
                    _ => {
                        docontinue = true;
                    }
                }
            }
            (*cpu).totalexec += 1;

            match (*cpu).opcode {
                0x0 => {
                    /* 00 ADD Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_add8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x1 => {
                    /* 01 ADD Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_add16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x2 => {
                    /* 02 ADD Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_add8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x3 => {
                    /* 03 ADD Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_add16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x4 => {
                    /* 04 ADD (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_add8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x5 => {
                    /* 05 ADD (*cpu).regs.wordregs[regax] Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_add16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x6 => {
                    /* 06 PUSH (*cpu).segregs[reges] */
                    push(machine, (*cpu).segregs[reges]);
                }
                0x7 => {
                    /* 07 POP (*cpu).segregs[reges] */
                    (*cpu).segregs[reges] = pop(machine);
                }
                0x8 => {
                    /* 08 OR Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_or8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x9 => {
                    /* 09 OR Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_or16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0xA => {
                    /* 0A OR Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_or8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0xB => {
                    /* 0B OR Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_or16(cpu);
                    if (*cpu).oper1 == 0xF802 && (*cpu).oper2 == 0xF802 {
                        (*cpu).sf = 0; /* cheap hack to make Wolf 3D think we're a 286 so it plays */
                    }
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0xC => {
                    /* 0C OR (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_or8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0xD => {
                    /* 0D OR eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_or16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0xE => {
                    /* 0E PUSH (*cpu).segregs[regcs] */
                    push(machine, (*cpu).segregs[regcs]);
                }
                0x10 => {
                    /* 10 ADC Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_adc8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x11 => {
                    /* 11 ADC Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_adc16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x12 => {
                    /* 12 ADC Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_adc8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x13 => {
                    /* 13 ADC Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_adc16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x14 => {
                    /* 14 ADC (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_adc8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x15 => {
                    /* 15 ADC eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_adc16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x16 => {
                    /* 16 PUSH (*cpu).segregs[regss] */
                    push(machine, (*cpu).segregs[regss]);
                }
                0x17 => {
                    /* 17 POP (*cpu).segregs[regss] */
                    (*cpu).segregs[regss] = pop(machine);
                }
                0x18 => {
                    /* 18 SBB Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_sbb8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x19 => {
                    /* 19 SBB Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_sbb16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x1A => {
                    /* 1A SBB Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_sbb8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x1B => {
                    /* 1B SBB Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_sbb16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x1C => {
                    /* 1C SBB (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_sbb8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x1D => {
                    /* 1D SBB eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_sbb16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x1E => {
                    /* 1E PUSH (*cpu).segregs[regds] */
                    push(machine, (*cpu).segregs[regds]);
                }
                0x1F => {
                    /* 1F POP (*cpu).segregs[regds] */
                    (*cpu).segregs[regds] = pop(machine);
                }
                0x20 => {
                    /* 20 AND Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_and8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x21 => {
                    /* 21 AND Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_and16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x22 => {
                    /* 22 AND Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_and8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x23 => {
                    /* 23 AND Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_and16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x24 => {
                    /* 24 AND (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_and8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x25 => {
                    /* 25 AND eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_and16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x27 => {
                    /* 27 DAA */
                    let old_al: u8;
                    old_al = (*cpu).regs.byteregs[regal];
                    if (((*cpu).regs.byteregs[regal] & 0x0F) > 9) || (*cpu).af != 0 {
                        (*cpu).oper1 = (*cpu).regs.byteregs[regal] as u16 + 0x06;
                        (*cpu).regs.byteregs[regal] = ((*cpu).oper1 & 0xFF) as u8;
                        if (*cpu).oper1 & 0xFF00 != 0 {
                            (*cpu).cf = 1;
                        }
                        if ((*cpu).oper1 & 0x000F) < ((old_al as u16) & 0x0F) {
                            (*cpu).af = 1;
                        }
                    }
                    if (((*cpu).regs.byteregs[regal] & 0xF0) > 0x90) || (*cpu).cf != 0 {
                        (*cpu).oper1 = (*cpu).regs.byteregs[regal] as u16 + 0x60;
                        (*cpu).regs.byteregs[regal] = ((*cpu).oper1 & 0xFF) as u8;
                        (*cpu).cf = if (*cpu).oper1 & 0xFF00 != 0 { 1 } else { 0 };
                    }
                    flag_szp8(cpu, (*cpu).regs.byteregs[regal]);
                }
                0x28 => {
                    /* 28 SUB Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_sub8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x29 => {
                    /* 29 SUB Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_sub16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x2A => {
                    /* 2A SUB Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_sub8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x2B => {
                    /* 2B SUB Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_sub16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x2C => {
                    /* 2C SUB (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_sub8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x2D => {
                    /* 2D SUB eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_sub16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x2F => {
                    /* 2F DAS */
                    let old_al: u8;
                    old_al = (*cpu).regs.byteregs[regal];
                    if (((*cpu).regs.byteregs[regal] & 0x0F) > 9) || (*cpu).af != 0 {
                        (*cpu).oper1 = (*cpu).regs.byteregs[regal] as u16 - 0x06;
                        (*cpu).regs.byteregs[regal] = ((*cpu).oper1 & 0xFF) as u8;
                        if (*cpu).oper1 & 0xFF00 != 0 {
                            (*cpu).cf = 1;
                        }
                        if ((*cpu).oper1 & 0x000F) >= (old_al & 0x0F) as u16 {
                            (*cpu).af = 1;
                        }
                    }
                    if ((*cpu).regs.byteregs[regal] & 0xF0) > 0x90 || (*cpu).cf != 0 {
                        (*cpu).oper1 = (*cpu).regs.byteregs[regal] as u16 - 0x60;
                        (*cpu).regs.byteregs[regal] = ((*cpu).oper1 & 0xFF) as u8;
                        (*cpu).cf = if (*cpu).oper1 & 0xFF00 != 0 { 1 } else { 0 };
                    }
                    flag_szp8(cpu, (*cpu).regs.byteregs[regal]);
                }
                0x30 => {
                    /* 30 XOR Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    op_xor8(cpu);
                    writerm8(machine, (*cpu).rm, (*cpu).res8);
                }
                0x31 => {
                    /* 31 XOR Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    op_xor16(cpu);
                    writerm16(machine, (*cpu).rm, (*cpu).res16);
                }
                0x32 => {
                    /* 32 XOR Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    op_xor8(cpu);
                    putreg8(cpu, (*cpu).reg, (*cpu).res8 as u16);
                }
                0x33 => {
                    /* 33 XOR Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    op_xor16(cpu);
                    putreg16(cpu, (*cpu).reg, (*cpu).res16);
                }
                0x34 => {
                    /* 34 XOR (*cpu).regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    op_xor8(cpu);
                    (*cpu).regs.byteregs[regal] = (*cpu).res8;
                }
                0x35 => {
                    /* 35 XOR eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    op_xor16(cpu);
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x37 => {
                    /* 37 AAA ASCII */
                    if (((*cpu).regs.byteregs[regal] & 0xF) > 9) || ((*cpu).af == 1) {
                        (*cpu).regs.wordregs[regax] = (*cpu).regs.wordregs[regax] + 0x106;
                        (*cpu).af = 1;
                        (*cpu).cf = 1;
                    } else {
                        (*cpu).af = 0;
                        (*cpu).cf = 0;
                    }
                    (*cpu).regs.byteregs[regal] = (*cpu).regs.byteregs[regal] & 0xF;
                    flag_szp8(cpu, (*cpu).regs.byteregs[regal]);
                }
                0x38 => {
                    /* 38 CMP Eb Gb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getreg8(cpu, (*cpu).reg);
                    flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                }
                0x39 => {
                    /* 39 CMP Ev Gv */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getreg16(cpu, (*cpu).reg);
                    flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
                }
                0x3A => {
                    /* 3A CMP Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                }
                0x3B => {
                    /* 3B CMP Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
                }
                0x3C => {
                    /* 3C CMP AL Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                }
                0x3D => {
                    /* 3D CMP AX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
                }
                0x3F => {
                    /* 3F AAS ASCII */
                    if (((*cpu).regs.byteregs[regal] & 0xF) > 9) || ((*cpu).af == 1) {
                        (*cpu).regs.wordregs[regax] = (*cpu).regs.wordregs[regax] - 6;
                        (*cpu).regs.byteregs[regah] = (*cpu).regs.byteregs[regah] - 1;
                        (*cpu).af = 1;
                        (*cpu).cf = 1;
                    } else {
                        (*cpu).af = 0;
                        (*cpu).cf = 0;
                    }
                    (*cpu).regs.byteregs[regal] = (*cpu).regs.byteregs[regal] & 0xF;
                }
                0x40 => {
                    /* 40 INC eAX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x41 => {
                    /* 41 INC eCX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regcx];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regcx] = (*cpu).res16;
                }
                0x42 => {
                    /* 42 INC eDX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regdx] = (*cpu).res16;
                }
                0x43 => {
                    /* 43 INC eBX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbx];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regbx] = (*cpu).res16;
                }
                0x44 => {
                    /* 44 INC eSP */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsp];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regsp] = (*cpu).res16;
                }
                0x45 => {
                    /* 45 INC eBP */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbp];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regbp] = (*cpu).res16;
                }
                0x46 => {
                    /* 46 INC eSI */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsi];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regsi] = (*cpu).res16;
                }
                0x47 => {
                    /* 47 INC eDI */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdi];
                    (*cpu).oper2 = 1;
                    op_add16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regdi] = (*cpu).res16;
                }
                0x48 => {
                    /* 48 DEC eAX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regax] = (*cpu).res16;
                }
                0x49 => {
                    /* 49 DEC eCX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regcx];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regcx] = (*cpu).res16;
                }
                0x4A => {
                    /* 4A DEC eDX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regdx] = (*cpu).res16;
                }
                0x4B => {
                    /* 4B DEC eBX */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbx];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regbx] = (*cpu).res16;
                }
                0x4C => {
                    /* 4C DEC eSP */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsp];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regsp] = (*cpu).res16;
                }
                0x4D => {
                    /* 4D DEC eBP */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbp];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regbp] = (*cpu).res16;
                }
                0x4E => {
                    /* 4E DEC eSI */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsi];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regsi] = (*cpu).res16;
                }
                0x4F => {
                    /* 4F DEC eDI */
                    let oldcf = (*cpu).cf;
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdi];
                    (*cpu).oper2 = 1;
                    op_sub16(cpu);
                    (*cpu).cf = oldcf;
                    (*cpu).regs.wordregs[regdi] = (*cpu).res16;
                }
                0x50 => {
                    /* 50 PUSH eAX */
                    push(machine, (*cpu).regs.wordregs[regax]);
                }
                0x51 => {
                    /* 51 PUSH eCX */
                    push(machine, (*cpu).regs.wordregs[regcx]);
                }
                0x52 => {
                    /* 52 PUSH eDX */
                    push(machine, (*cpu).regs.wordregs[regdx]);
                }
                0x53 => {
                    /* 53 PUSH eBX */
                    push(machine, (*cpu).regs.wordregs[regbx]);
                }
                0x54 => {
                    /* 54 PUSH eSP */
                    push(machine, (*cpu).regs.wordregs[regsp] - 2);
                }
                0x55 => {
                    /* 55 PUSH eBP */
                    push(machine, (*cpu).regs.wordregs[regbp]);
                }
                0x56 => {
                    /* 56 PUSH eSI */
                    push(machine, (*cpu).regs.wordregs[regsi]);
                }
                0x57 => {
                    /* 57 PUSH eDI */
                    push(machine, (*cpu).regs.wordregs[regdi]);
                }
                0x58 => {
                    /* 58 POP eAX */
                    (*cpu).regs.wordregs[regax] = pop(machine);
                }
                0x59 => {
                    /* 59 POP eCX */
                    (*cpu).regs.wordregs[regcx] = pop(machine);
                }
                0x5A => {
                    /* 5A POP eDX */
                    (*cpu).regs.wordregs[regdx] = pop(machine);
                }
                0x5B => {
                    /* 5B POP eBX */
                    (*cpu).regs.wordregs[regbx] = pop(machine);
                }
                0x5C => {
                    /* 5C POP eSP */
                    (*cpu).regs.wordregs[regsp] = pop(machine);
                }
                0x5D => {
                    /* 5D POP eBP */
                    (*cpu).regs.wordregs[regbp] = pop(machine);
                }
                0x5E => {
                    /* 5E POP eSI */
                    (*cpu).regs.wordregs[regsi] = pop(machine);
                }
                0x5F => {
                    /* 5F POP eDI */
                    (*cpu).regs.wordregs[regdi] = pop(machine);
                }
                0x60 => {
                    /* 60 PUSHA (80186+) */
                    (*cpu).oldsp = (*cpu).regs.wordregs[regsp];
                    push(machine, (*cpu).regs.wordregs[regax]);
                    push(machine, (*cpu).regs.wordregs[regcx]);
                    push(machine, (*cpu).regs.wordregs[regdx]);
                    push(machine, (*cpu).regs.wordregs[regbx]);
                    push(machine, (*cpu).oldsp);
                    push(machine, (*cpu).regs.wordregs[regbp]);
                    push(machine, (*cpu).regs.wordregs[regsi]);
                    push(machine, (*cpu).regs.wordregs[regdi]);
                }
                0x61 => {
                    /* 61 POPA (80186+) */
                    (*cpu).regs.wordregs[regdi] = pop(machine);
                    (*cpu).regs.wordregs[regsi] = pop(machine);
                    (*cpu).regs.wordregs[regbp] = pop(machine);
                    (*cpu).regs.wordregs[regsp] = (*cpu).regs.wordregs[regsp].wrapping_add(2);
                    (*cpu).regs.wordregs[regbx] = pop(machine);
                    (*cpu).regs.wordregs[regdx] = pop(machine);
                    (*cpu).regs.wordregs[regcx] = pop(machine);
                    (*cpu).regs.wordregs[regax] = pop(machine);
                }
                0x62 => {
                    /* 62 BOUND Gv, Ev (80186+) */
                    modregrm(machine);
                    getea(cpu, (*cpu).rm);
                    if signext32(getreg16(cpu, (*cpu).reg) as i16)
                        < signext32(getmem16(
                            machine,
                            ((*cpu).ea >> 4) as u16,
                            ((*cpu).ea & 15) as u16,
                        ) as i16)
                    {
                        cpu_intcall(machine, 5); //bounds check exception
                    } else {
                        (*cpu).ea = (*cpu).ea.wrapping_add(2);
                        if signext32((getreg16(cpu, (*cpu).reg)) as i16)
                            > signext32(getmem16(
                                machine,
                                ((*cpu).ea >> 4) as u16,
                                ((*cpu).ea & 15) as u16,
                            ) as i16)
                        {
                            cpu_intcall(machine, 5); //bounds check exception
                        }
                    }
                }
                0x68 => {
                    /* 68 PUSH Iv (80186+) */
                    let v = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    push(machine, v);
                    StepIP(cpu, 2);
                }
                0x69 => {
                    /* 69 IMUL Gv Ev Iv (80186+) */
                    modregrm(machine);
                    (*cpu).temp1 = readrm16(machine, (*cpu).rm) as u32;
                    (*cpu).temp2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip) as u32;
                    StepIP(cpu, 2);
                    if ((*cpu).temp1 & 0x8000) == 0x8000 {
                        (*cpu).temp1 = (*cpu).temp1 | 0xFFFF0000;
                    }
                    if ((*cpu).temp2 & 0x8000) == 0x8000 {
                        (*cpu).temp2 = (*cpu).temp2 | 0xFFFF0000;
                    }
                    (*cpu).temp3 = (*cpu).temp1 * (*cpu).temp2;
                    putreg16(cpu, (*cpu).reg, ((*cpu).temp3 & 0xFFFF) as u16);
                    if ((*cpu).temp3 & 0xFFFF0000) != 0 {
                        (*cpu).cf = 1;
                        (*cpu).of = 1;
                    } else {
                        (*cpu).cf = 0;
                        (*cpu).of = 0;
                    }
                }
                0x6A => {
                    /* 6A PUSH Ib (80186+) */
                    let v = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    push(machine, signext(v) as u16);
                    StepIP(cpu, 1);
                }
                0x6B => {
                    /* 6B IMUL Gv Eb Ib (80186+) */
                    modregrm(machine);
                    (*cpu).temp1 = readrm16(machine, (*cpu).rm) as u32;
                    (*cpu).temp2 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as i32 as u32;
                    StepIP(cpu, 1);
                    if ((*cpu).temp1 & 0x8000) == 0x8000 {
                        (*cpu).temp1 = (*cpu).temp1 | 0xFFFF0000;
                    }
                    if ((*cpu).temp2 & 0x8000) == 0x8000 {
                        (*cpu).temp2 = (*cpu).temp2 | 0xFFFF0000;
                    }

                    (*cpu).temp3 = (*cpu).temp1 * (*cpu).temp2;
                    putreg16(cpu, (*cpu).reg, ((*cpu).temp3 & 0xFFFF) as u16);
                    if (*cpu).temp3 & 0xFFFF0000 != 0 {
                        (*cpu).cf = 1;
                        (*cpu).of = 1;
                    } else {
                        (*cpu).cf = 0;
                        (*cpu).of = 0;
                    }
                }
                0x6C => {
                    /* 6E INSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let z = (*cpu).ports.read8(machine, (*cpu).regs.wordregs[regdx]);
                        putmem8(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            z,
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }

                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0x6D => {
                    /* 6F INSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let z = (*cpu).ports.read8(machine, (*cpu).regs.wordregs[regdx]) as u16;
                        putmem16(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            z,
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0x6E => {
                    /* 6E OUTSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let v = getmem8(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        (*cpu).ports.write8(machine, (*cpu).regs.wordregs[regdx], v);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0x6F => {
                    /* 6F OUTSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let v = getmem16(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        (*cpu)
                            .ports
                            .write16(machine, (*cpu).regs.wordregs[regdx], v);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0x70 => {
                    /* 70 JO Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).of != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x71 => {
                    /* 71 JNO Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).of == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x72 => {
                    /* 72 JB Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).cf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x73 => {
                    /* 73 JNB Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).cf == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x74 => {
                    /* 74 JZ Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).zf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x75 => {
                    /* 75 JNZ Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).zf == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x76 => {
                    /* 76 JBE Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).cf != 0 || (*cpu).zf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x77 => {
                    /* 77 JA Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).cf == 0 && (*cpu).zf == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x78 => {
                    /* 78 JS Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).sf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x79 => {
                    /* 79 JNS Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).sf == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7A => {
                    /* 7A JPE Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).pf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7B => {
                    /* 7B JPO Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).pf == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7C => {
                    /* 7C JL Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).sf != (*cpu).of {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7D => {
                    /* 7D JGE Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).sf == (*cpu).of {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7E => {
                    /* 7E JLE Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).sf != (*cpu).of || (*cpu).zf != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x7F => {
                    /* 7F JG Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).zf == 0 && ((*cpu).sf == (*cpu).of) {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16);
                    }
                }
                0x80 | 0x82 => {
                    /* 80/82 GRP1 Eb Ib */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    match (*cpu).reg {
                        0 => op_add8(cpu),
                        1 => op_or8(cpu),
                        2 => op_adc8(cpu),
                        3 => op_sbb8(cpu),
                        4 => op_and8(cpu),
                        5 => op_sub8(cpu),
                        6 => op_xor8(cpu),
                        7 => flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b),
                        _ => {} /* to avoid compiler warnings */
                    }
                    if (*cpu).reg < 7 {
                        writerm8(machine, (*cpu).rm, (*cpu).res8);
                    }
                }
                0x81 | 0x83 => {
                    /* 81 GRP1 Ev Iv / 83 GRP1 Ev Ib */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    if (*cpu).opcode == 0x81 {
                        (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                        StepIP(cpu, 2);
                    } else {
                        (*cpu).oper2 =
                            signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                        StepIP(cpu, 1);
                    }
                    match (*cpu).reg {
                        0 => op_add16(cpu),
                        1 => op_or16(cpu),
                        2 => op_adc16(cpu),
                        3 => op_sbb16(cpu),
                        4 => op_and16(cpu),
                        5 => op_sub16(cpu),
                        6 => op_xor16(cpu),
                        7 => flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2),
                        _ => {} /* to avoid compiler warnings */
                    }
                    if (*cpu).reg < 7 {
                        writerm16(machine, (*cpu).rm, (*cpu).res16);
                    }
                }
                0x84 => {
                    /* 84 TEST Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    (*cpu).oper2b = readrm8(machine, (*cpu).rm);
                    flag_log8(cpu, (*cpu).oper1b & (*cpu).oper2b);
                }
                0x85 => {
                    /* 85 TEST Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    (*cpu).oper2 = readrm16(machine, (*cpu).rm);
                    flag_log16(cpu, (*cpu).oper1 & (*cpu).oper2);
                }
                0x86 => {
                    /* 86 XCHG Gb Eb */
                    modregrm(machine);
                    (*cpu).oper1b = getreg8(cpu, (*cpu).reg);
                    putreg8(cpu, (*cpu).reg, readrm8(machine, (*cpu).rm) as u16);
                    writerm8(machine, (*cpu).rm, (*cpu).oper1b);
                }
                0x87 => {
                    /* 87 XCHG Gv Ev */
                    modregrm(machine);
                    (*cpu).oper1 = getreg16(cpu, (*cpu).reg);
                    putreg16(cpu, (*cpu).reg, readrm16(machine, (*cpu).rm));
                    writerm16(machine, (*cpu).rm, (*cpu).oper1);
                }
                0x88 => {
                    /* 88 MOV Eb Gb */
                    modregrm(machine);
                    writerm8(machine, (*cpu).rm, getreg8(cpu, (*cpu).reg));
                }
                0x89 => {
                    /* 89 MOV Ev Gv */
                    modregrm(machine);
                    writerm16(machine, (*cpu).rm, getreg16(cpu, (*cpu).reg));
                }
                0x8A => {
                    /* 8A MOV Gb Eb */
                    modregrm(machine);
                    putreg8(cpu, (*cpu).reg, readrm8(machine, (*cpu).rm) as u16);
                }
                0x8B => {
                    /* 8B MOV Gv Ev */
                    modregrm(machine);
                    putreg16(cpu, (*cpu).reg, readrm16(machine, (*cpu).rm));
                }
                0x8C => {
                    /* 8C MOV Ew Sw */
                    modregrm(machine);
                    writerm16(machine, (*cpu).rm, getsegreg(cpu, (*cpu).reg));
                }
                0x8D => {
                    /* 8D LEA Gv M */
                    modregrm(machine);
                    getea(cpu, (*cpu).rm);
                    putreg16(
                        cpu,
                        (*cpu).reg,
                        ((*cpu).ea as u32 - segbase((*cpu).useseg)) as u16,
                    );
                }
                0x8E => {
                    /* 8E MOV Sw Ew */
                    modregrm(machine);
                    putsegreg(cpu, (*cpu).reg, readrm16(machine, (*cpu).rm));
                }
                0x8F => {
                    /* 8F POP Ev */
                    modregrm(machine);
                    let v = pop(machine);
                    writerm16(machine, (*cpu).rm, v);
                }
                0x90 => { /* 90 NOP */ }
                0x91 => {
                    /* 91 XCHG eCX eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regcx];
                    (*cpu).regs.wordregs[regcx] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x92 => {
                    /* 92 XCHG eDX eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu).regs.wordregs[regdx] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x93 => {
                    /* 93 XCHG eBX eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbx];
                    (*cpu).regs.wordregs[regbx] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x94 => {
                    /* 94 XCHG eSP eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsp];
                    (*cpu).regs.wordregs[regsp] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x95 => {
                    /* 95 XCHG eBP eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regbp];
                    (*cpu).regs.wordregs[regbp] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x96 => {
                    /* 96 XCHG eSI eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regsi];
                    (*cpu).regs.wordregs[regsi] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x97 => {
                    /* 97 XCHG eDI eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdi];
                    (*cpu).regs.wordregs[regdi] = (*cpu).regs.wordregs[regax];
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0x98 => {
                    /* 98 CBW */
                    if (*cpu).regs.byteregs[regal] & 0x80 == 0x80 {
                        (*cpu).regs.byteregs[regah] = 0xFF;
                    } else {
                        (*cpu).regs.byteregs[regah] = 0;
                    }
                }
                0x99 => {
                    /* 99 CWD */
                    if (*cpu).regs.byteregs[regah] & 0x80 == 0x80 {
                        (*cpu).regs.wordregs[regdx] = 0xFFFF;
                    } else {
                        (*cpu).regs.wordregs[regdx] = 0;
                    }
                }
                0x9A => {
                    /* 9A CALL Ap */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    push(machine, (*cpu).segregs[regcs]);
                    push(machine, (*cpu).ip);
                    (*cpu).ip = (*cpu).oper1;
                    (*cpu).segregs[regcs] = (*cpu).oper2;
                }
                0x9B => { /* 9B WAIT */ }
                0x9C => {
                    /* 9C PUSHF */
                    push(machine, makeflagsword(cpu) | 0xF800);
                }
                0x9D => {
                    /* 9D POPF */
                    (*cpu).temp16 = pop(machine);
                    decodeflagsword(cpu, (*cpu).temp16);
                }
                0x9E => {
                    /* 9E SAHF */
                    decodeflagsword(
                        cpu,
                        (makeflagsword(cpu) & 0xFF00) | (*cpu).regs.byteregs[regah] as u16,
                    );
                }
                0x9F => {
                    /* 9F LAHF */
                    (*cpu).regs.byteregs[regah] = (makeflagsword(cpu) & 0xFF) as u8;
                }
                0xA0 => {
                    /* A0 MOV (*cpu).regs.byteregs[regal] Ob */
                    let y = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    (*cpu).regs.byteregs[regal] = getmem8(machine, (*cpu).useseg, y);
                    StepIP(cpu, 2);
                }
                0xA1 => {
                    /* A1 MOV (*cpu).regs.wordregs[regax] Ov */
                    let y = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    (*cpu).oper1 = getmem16(machine, (*cpu).useseg, y);
                    StepIP(cpu, 2);
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0xA2 => {
                    /* A2 MOV Ob (*cpu).regs.byteregs[regal] */
                    let y = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    putmem8(machine, (*cpu).useseg, y, (*cpu).regs.byteregs[regal]);
                    StepIP(cpu, 2);
                }
                0xA3 => {
                    /* A3 MOV Ov (*cpu).regs.wordregs[regax] */
                    let y = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    putmem16(machine, (*cpu).useseg, y, (*cpu).regs.wordregs[regax]);
                    StepIP(cpu, 2);
                }
                0xA4 => {
                    /* A4 MOVSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let z = getmem8(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        putmem8(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            z,
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xA5 => {
                    /* A5 MOVSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        let z = getmem16(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        putmem16(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            z,
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xA6 => {
                    /* A6 CMPSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).oper1b =
                            getmem8(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        (*cpu).oper2b =
                            getmem8(machine, (*cpu).segregs[reges], (*cpu).regs.wordregs[regdi]);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(1);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        if (*cpu).reptype == 1 && (*cpu).zf == 0 {
                            break;
                        } else if (*cpu).reptype == 2 && (*cpu).zf != 0 {
                            break;
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xA7 => {
                    /* A7 CMPSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).oper1 =
                            getmem16(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        (*cpu).oper2 =
                            getmem16(machine, (*cpu).segregs[reges], (*cpu).regs.wordregs[regdi]);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(2);
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        if (*cpu).reptype == 1 && (*cpu).zf == 0 {
                            break;
                        }
                        if (*cpu).reptype == 2 && (*cpu).zf != 0 {
                            break;
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xA8 => {
                    /* A8 TEST cpu->regs.byteregs[regal] Ib */
                    (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    flag_log8(cpu, (*cpu).oper1b & (*cpu).oper2b);
                }
                0xA9 => {
                    /* A9 TEST eAX Iv */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    flag_log16(cpu, (*cpu).oper1 & (*cpu).oper2);
                }
                0xAA => {
                    /* AA STOSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        putmem8(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            (*cpu).regs.byteregs[regal],
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xAB => {
                    /* AB STOSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        putmem16(
                            machine,
                            (*cpu).segregs[reges],
                            (*cpu).regs.wordregs[regdi],
                            (*cpu).regs.wordregs[regax],
                        );
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xAC => {
                    /* AC LODSB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).regs.byteregs[regal] =
                            getmem8(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xAD => {
                    /* AD LODSW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).oper1 =
                            getmem16(machine, (*cpu).useseg, (*cpu).regs.wordregs[regsi]);
                        (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regsi] =
                                (*cpu).regs.wordregs[regsi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xAE => {
                    /* AE SCASB */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).oper1b = (*cpu).regs.byteregs[regal];
                        (*cpu).oper2b =
                            getmem8(machine, (*cpu).segregs[reges], (*cpu).regs.wordregs[regdi]);
                        flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(1);
                        } else {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(1);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        if (*cpu).reptype == 1 && (*cpu).zf == 0 {
                            break;
                        } else if (*cpu).reptype == 2 && (*cpu).zf != 0 {
                            break;
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xAF => {
                    /* AF SCASW */
                    loop {
                        if (*cpu).reptype != 0 && ((*cpu).regs.wordregs[regcx] == 0) {
                            break;
                        }
                        (*cpu).oper1 = (*cpu).regs.wordregs[regax];
                        (*cpu).oper2 =
                            getmem16(machine, (*cpu).segregs[reges], (*cpu).regs.wordregs[regdi]);
                        flag_sub16(cpu, (*cpu).oper1, (*cpu).oper2);
                        if (*cpu).df != 0 {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_sub(2);
                        } else {
                            (*cpu).regs.wordregs[regdi] =
                                (*cpu).regs.wordregs[regdi].wrapping_add(2);
                        }
                        if (*cpu).reptype != 0 {
                            (*cpu).regs.wordregs[regcx] =
                                (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                        }
                        if (*cpu).reptype == 1 && (*cpu).zf == 0 {
                            break;
                        } else if (*cpu).reptype == 2 && (*cpu).zf != 0 {
                            break;
                        }
                        loopcount = loopcount.wrapping_add(1);
                        if (*cpu).reptype == 0 {
                            break;
                        }
                        (*cpu).ip = (*cpu).firstip;
                        break;
                    }
                }
                0xB0 => {
                    /* B0 MOV cpu->regs.byteregs[regal] Ib */
                    (*cpu).regs.byteregs[regal] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB1 => {
                    /* B1 MOV cpu->regs.byteregs[regcl] Ib */
                    (*cpu).regs.byteregs[regcl] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB2 => {
                    /* B2 MOV cpu->regs.byteregs[regdl] Ib */
                    (*cpu).regs.byteregs[regdl] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB3 => {
                    /* B3 MOV cpu->regs.byteregs[regbl] Ib */
                    (*cpu).regs.byteregs[regbl] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB4 => {
                    /* B4 MOV cpu->regs.byteregs[regah] Ib */
                    (*cpu).regs.byteregs[regah] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB5 => {
                    /* B5 MOV cpu->regs.byteregs[regch] Ib */
                    (*cpu).regs.byteregs[regch] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB6 => {
                    /* B6 MOV cpu->regs.byteregs[regdh] Ib */
                    (*cpu).regs.byteregs[regdh] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB7 => {
                    /* B7 MOV cpu->regs.byteregs[regbh] Ib */
                    (*cpu).regs.byteregs[regbh] =
                        getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                }
                0xB8 => {
                    /* B8 MOV eAX Iv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).regs.wordregs[regax] = (*cpu).oper1;
                }
                0xB9 => {
                    /* B9 MOV eCX Iv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).regs.wordregs[regcx] = (*cpu).oper1;
                }
                0xBA => {
                    /* BA MOV eDX Iv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).regs.wordregs[regdx] = (*cpu).oper1;
                }
                0xBB => {
                    /* BB MOV eBX Iv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).regs.wordregs[regbx] = (*cpu).oper1;
                }
                0xBC => {
                    /* BC MOV eSP Iv */
                    (*cpu).regs.wordregs[regsp] =
                        getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                }
                0xBD => {
                    /* BD MOV eBP Iv */
                    (*cpu).regs.wordregs[regbp] =
                        getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                }
                0xBE => {
                    /* BE MOV eSI Iv */
                    (*cpu).regs.wordregs[regsi] =
                        getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                }
                0xBF => {
                    /* BF MOV eDI Iv */
                    (*cpu).regs.wordregs[regdi] =
                        getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                }
                0xC0 => {
                    /* C0 GRP2 byte imm8 (80186+) */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    writerm8(machine, (*cpu).rm, op_grp2_8(cpu, (*cpu).oper2b));
                }
                0xC1 => {
                    /* C1 GRP2 word imm8 (80186+) */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    (*cpu).oper2 = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip) as u16;
                    StepIP(cpu, 1);
                    writerm16(machine, (*cpu).rm, op_grp2_16(cpu, (*cpu).oper2 as u8));
                }
                0xC2 => {
                    /* C2 RET Iw */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    (*cpu).ip = pop(machine);
                    (*cpu).regs.wordregs[regsp] =
                        (*cpu).regs.wordregs[regsp].wrapping_add((*cpu).oper1);
                }
                0xC3 => {
                    /* C3 RET */
                    (*cpu).ip = pop(machine);
                }
                0xC4 => {
                    /* C4 LES Gv Mp */
                    modregrm(machine);
                    getea(cpu, (*cpu).rm);
                    let mut memmap = (*cpu).memmap.clone();
                    let v1 = memmap.read(machine, (*cpu).ea);
                    let v2 = memmap.read(machine, (*cpu).ea.wrapping_add(1));
                    putreg16(
                        cpu,
                        (*cpu).reg,
                        (v2 as u16).wrapping_mul(256).wrapping_add(v1 as u16),
                    );
                    let v3 = memmap.read(machine, (*cpu).ea.wrapping_add(2));
                    let v4 = memmap.read(machine, (*cpu).ea.wrapping_add(3));
                    (*cpu).segregs[reges] = (v4 as u16).wrapping_mul(256).wrapping_add(v3 as u16);
                }
                0xC5 => {
                    /* LDS Gv Mp */
                    modregrm(machine);
                    getea(cpu, (*cpu).rm);
                    let mut memmap = (*cpu).memmap.clone();
                    putreg16(
                        cpu,
                        (*cpu).reg,
                        (memmap.read(machine, (*cpu).ea.wrapping_add(1)) as u16)
                            .wrapping_mul(256)
                            .wrapping_add(memmap.read(machine, (*cpu).ea) as u16),
                    );
                    (*cpu).segregs[regds] = (memmap.read(machine, (*cpu).ea.wrapping_add(3))
                        as u16)
                        .wrapping_mul(256)
                        .wrapping_add(memmap.read(machine, (*cpu).ea.wrapping_add(2)) as u16);
                }
                0xC6 => {
                    /* MOV Eb Ib */
                    modregrm(machine);
                    let v = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    writerm8(machine, (*cpu).rm, v);
                    StepIP(cpu, 1);
                }
                0xC7 => {
                    /* MOV Ev Iv */
                    modregrm(machine);
                    let v = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    writerm16(machine, (*cpu).rm, v);
                    StepIP(cpu, 2);
                }
                0xC8 => {
                    /* ENTER (80186+) */
                    (*cpu).stacksize = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).nestlev = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    push(machine, (*cpu).regs.wordregs[regbp]);
                    (*cpu).frametemp = (*cpu).regs.wordregs[regsp];
                    if (*cpu).nestlev != 0 {
                        let mut temp16: u16 = 1;
                        while temp16 < (*cpu).nestlev as u16 {
                            (*cpu).regs.wordregs[regbp] =
                                (*cpu).regs.wordregs[regbp].wrapping_sub(2);
                            push(machine, (*cpu).regs.wordregs[regbp]);
                            temp16 = temp16.wrapping_add(1);
                        }
                        push(machine, (*cpu).frametemp); //cpu->regs.wordregs[regsp]);
                    }
                    (*cpu).regs.wordregs[regbp] = (*cpu).frametemp;
                    (*cpu).regs.wordregs[regsp] =
                        (*cpu).regs.wordregs[regbp].wrapping_sub((*cpu).stacksize);
                }
                0xC9 => {
                    /* LEAVE (80186+) */
                    (*cpu).regs.wordregs[regsp] = (*cpu).regs.wordregs[regbp];
                    (*cpu).regs.wordregs[regbp] = pop(machine);
                }
                0xCA => {
                    /* RETF Iw */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    (*cpu).ip = pop(machine);
                    (*cpu).segregs[regcs] = pop(machine) as u16;
                    (*cpu).regs.wordregs[regsp] =
                        (*cpu).regs.wordregs[regsp].wrapping_add((*cpu).oper1 as u16);
                }
                0xCB => {
                    /* RETF */
                    (*cpu).ip = pop(machine);
                    (*cpu).segregs[regcs] = pop(machine) as u16;
                }
                0xCC => {
                    /* INT 3 */
                    cpu_intcall(machine, 3);
                }
                0xCD => {
                    /* INT Ib */
                    (*cpu).oper1b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    cpu_intcall(machine, (*cpu).oper1b);
                }
                0xCE => {
                    /* INTO */
                    if (*cpu).of != 0 {
                        cpu_intcall(machine, 4);
                    }
                }
                0xCF => {
                    /* IRET */
                    (*cpu).ip = pop(machine);
                    (*cpu).segregs[regcs] = pop(machine) as u16;
                    decodeflagsword(cpu, pop(machine));
                    /*
                     * if (net.enabled) net.canrecv = 1;
                     */
                }
                0xD0 => {
                    /* GRP2 Eb 1 */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    writerm8(machine, (*cpu).rm, op_grp2_8(cpu, 1));
                }
                0xD1 => {
                    /* GRP2 Ev 1 */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    writerm16(machine, (*cpu).rm, op_grp2_16(cpu, 1));
                }
                0xD2 => {
                    /* GRP2 Eb cpu->regs.byteregs[regcl] */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    writerm8(
                        machine,
                        (*cpu).rm,
                        op_grp2_8(cpu, (*cpu).regs.byteregs[regcl]),
                    );
                }
                0xD3 => {
                    /* GRP2 Ev cpu->regs.byteregs[regcl] */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    writerm16(
                        machine,
                        (*cpu).rm,
                        op_grp2_16(cpu, (*cpu).regs.byteregs[regcl]),
                    );
                }
                0xD4 => {
                    /* AAM I0 */
                    (*cpu).oper1 = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).oper1 == 0 {
                        cpu_intcall(machine, 0);
                    } /* division by zero */
                    (*cpu).regs.byteregs[regah] =
                        ((*cpu).regs.byteregs[regal] as u16 / (*cpu).oper1) as u8;
                    (*cpu).regs.byteregs[regal] =
                        ((*cpu).regs.byteregs[regal] as u16 % (*cpu).oper1) as u8;
                    flag_szp16(cpu, (*cpu).regs.wordregs[regax]);
                }
                0xD5 => {
                    /* AAD I0 */
                    (*cpu).oper1 = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip) as u16;
                    StepIP(cpu, 1);
                    let v1 = (*cpu).regs.byteregs[regah] as u16;
                    let v2 = (*cpu).regs.byteregs[regal] as u16;
                    (*cpu).regs.byteregs[regal] =
                        (v1.wrapping_mul((*cpu).oper1).wrapping_add(v2) & 255) as u8;
                    (*cpu).regs.byteregs[regah] = 0;
                    flag_szp16(cpu, v1.wrapping_mul((*cpu).oper1).wrapping_add(v2));
                    (*cpu).sf = 0;
                }
                0xD6 => {} /* D6 XLAT on V20/V30, SALC on 8086/8088 */
                0xD7 => {
                    /* XLAT */
                    let mut memmap = (*cpu).memmap.clone();
                    (*cpu).regs.byteregs[regal] = memmap.read(
                        machine,
                        (*cpu).useseg as u32 * 16
                            + (*cpu).regs.wordregs[regbx] as u32
                            + (*cpu).regs.byteregs[regal] as u32,
                    );
                }
                0xD8 | 0xD9 | 0xDA | 0xDB | 0xDC | 0xDE | 0xDD | 0xDF => {
                    /* escape to x87 FPU (unsupported) */
                    modregrm(machine);
                }
                0xE0 => {
                    /* LOOPNZ Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    (*cpu).regs.wordregs[regcx] = (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                    if ((*cpu).regs.wordregs[regcx] != 0) && ((*cpu).zf == 0) {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16 as u16);
                    }
                }
                0xE1 => {
                    /* LOOPZ Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    (*cpu).regs.wordregs[regcx] = (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                    if ((*cpu).regs.wordregs[regcx] != 0) && ((*cpu).zf != 0) {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16 as u16);
                    }
                }
                0xE2 => {
                    /* LOOP Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    (*cpu).regs.wordregs[regcx] = (*cpu).regs.wordregs[regcx].wrapping_sub(1);
                    if (*cpu).regs.wordregs[regcx] != 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16 as u16);
                    }
                }
                0xE3 => {
                    /* JCXZ Jb */
                    (*cpu).temp16 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    if (*cpu).regs.wordregs[regcx] == 0 {
                        (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).temp16 as u16);
                    }
                }
                0xE4 => {
                    /* IN cpu->regs.byteregs[regal] Ib */
                    (*cpu).oper1b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    (*cpu).regs.byteregs[regal] = (*cpu).ports.read8(machine, (*cpu).oper1b as u16);
                }
                0xE5 => {
                    /* IN eAX Ib */
                    (*cpu).oper1b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    (*cpu).regs.wordregs[regax] =
                        (*cpu).ports.read16(machine, (*cpu).oper1b as u16);
                }
                0xE6 => {
                    /* OUT Ib cpu->regs.byteregs[regal] */
                    (*cpu).oper1b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    (*cpu)
                        .ports
                        .write8(machine, (*cpu).oper1b as u16, (*cpu).regs.byteregs[regal]);
                }
                0xE7 => {
                    /* OUT Ib eAX */
                    (*cpu).oper1b = getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 1);
                    (*cpu).ports.write16(
                        machine,
                        (*cpu).oper1b as u16,
                        (*cpu).regs.wordregs[regax],
                    );
                }
                0xE8 => {
                    /* CALL Jv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    push(machine, (*cpu).ip);
                    (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).oper1);
                }
                0xE9 => {
                    /* JMP Jv */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).oper1);
                }
                0xEA => {
                    /* JMP Ap */
                    (*cpu).oper1 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    StepIP(cpu, 2);
                    (*cpu).oper2 = getmem16(machine, (*cpu).segregs[regcs], (*cpu).ip);
                    (*cpu).ip = (*cpu).oper1;
                    (*cpu).segregs[regcs] = (*cpu).oper2;
                }
                0xEB => {
                    /* JMP Jb */
                    (*cpu).oper1 =
                        signext(getmem8(machine, (*cpu).segregs[regcs], (*cpu).ip)) as u16;
                    StepIP(cpu, 1);
                    (*cpu).ip = (*cpu).ip.wrapping_add((*cpu).oper1);
                }
                0xEC => {
                    /* IN cpu->regs.byteregs[regal] regdx */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu).regs.byteregs[regal] = (*cpu).ports.read8(machine, (*cpu).oper1);
                }
                0xED => {
                    /* IN eAX regdx */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu).regs.wordregs[regax] = (*cpu).ports.read16(machine, (*cpu).oper1);
                }
                0xEE => {
                    /* OUT regdx cpu->regs.byteregs[regal] */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu)
                        .ports
                        .write8(machine, (*cpu).oper1, (*cpu).regs.byteregs[regal]);
                }
                0xEF => {
                    /* OUT regdx eAX */
                    (*cpu).oper1 = (*cpu).regs.wordregs[regdx];
                    (*cpu)
                        .ports
                        .write16(machine, (*cpu).oper1, (*cpu).regs.wordregs[regax]);
                }
                0xF0 => { /* LOCK */ }
                0xF4 => {
                    /* HLT */
                    (*cpu).hltstate = 1;
                }
                0xF5 => {
                    /* CMC */
                    (*cpu).cf = if (*cpu).cf == 0 { 1 } else { 0 };
                }
                0xF6 => {
                    /* GRP3a Eb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    op_grp3_8(machine);
                    if ((*cpu).reg > 1) && ((*cpu).reg < 4) {
                        writerm8(machine, (*cpu).rm, (*cpu).res8);
                    }
                }
                0xF7 => {
                    /* GRP3b Ev */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    op_grp3_16(machine);
                    if ((*cpu).reg > 1) && ((*cpu).reg < 4) {
                        writerm16(machine, (*cpu).rm, (*cpu).res16);
                    }
                }
                0xF8 => {
                    /* CLC */
                    (*cpu).cf = 0;
                }
                0xF9 => {
                    /* STC */
                    (*cpu).cf = 1;
                }
                0xFA => {
                    /* CLI */
                    (*cpu).ifl = 0;
                }
                0xFB => {
                    /* STI */
                    (*cpu).ifl = 1;
                }
                0xFC => {
                    /* CLD */
                    (*cpu).df = 0;
                }
                0xFD => {
                    /* STD */
                    (*cpu).df = 1;
                }
                0xFE => {
                    /* GRP4 Eb */
                    modregrm(machine);
                    (*cpu).oper1b = readrm8(machine, (*cpu).rm);
                    (*cpu).oper2b = 1;
                    if (*cpu).reg == 0 {
                        (*cpu).tempcf = (*cpu).cf;
                        (*cpu).res8 = (*cpu).oper1b.wrapping_add((*cpu).oper2b);
                        flag_add8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                        (*cpu).cf = (*cpu).tempcf;
                        writerm8(machine, (*cpu).rm, (*cpu).res8);
                    } else {
                        (*cpu).tempcf = (*cpu).cf;
                        (*cpu).res8 = (*cpu).oper1b.wrapping_sub((*cpu).oper2b);
                        flag_sub8(cpu, (*cpu).oper1b, (*cpu).oper2b);
                        (*cpu).cf = (*cpu).tempcf;
                        writerm8(machine, (*cpu).rm, (*cpu).res8);
                    }
                }
                0xFF => {
                    /* GRP5 Ev */
                    modregrm(machine);
                    (*cpu).oper1 = readrm16(machine, (*cpu).rm);
                    op_grp5(machine);
                }
                _ => {
                    cpu_intcall(machine, 6); /* trip invalid opcode exception. this occurs on the 80186+, 8086/8088 CPUs treat them as NOPs. */
                    /* technically they aren't exactly like NOPs in most cases, but for our pursoses, that's accurate enough. */
                    println!(
                        "[CPU] Invalid opcode exception at {:04X}:{:04X}",
                        (*cpu).segregs[regcs],
                        (*cpu).firstip
                    );
                }
            }
            loopcount += 1; // remove this when replace while to for.
        }
    }
}

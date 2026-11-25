// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported to Rust and modified from XTulator (`XTulator/cpu/cpu.c`).
// Original work: Copyright (C) 2020 Mike Chambers (GPL-2.0-or-later).

use super::cpu_state::{
    Cpu, REG_AH, REG_AL, REG_AX, REG_BH, REG_BL, REG_BP, REG_BX, REG_CH, REG_CL, REG_CS, REG_DH,
    REG_DI, REG_DL, REG_DX, REG_ES, REG_SI, REG_SP, REG_SS,
};
use crate::machine::{
    data_bus::DataBus,
    modules::disk::bios_disk::{DiskAccessError, DiskReadRequest, SECTOR_SIZE},
};

const BYTE_REG_TABLE: [u8; 8] = [
    REG_AL as u8,
    REG_CL as u8,
    REG_DL as u8,
    REG_BL as u8,
    REG_AH as u8,
    REG_CH as u8,
    REG_DH as u8,
    REG_BH as u8,
];

const PARITY: [u8; 0x100] = [
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0,
    0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 0, 1,
];

const INTCALL_CYCLES: u64 = 44;

impl Cpu {
    pub(crate) fn mod_reg_rm(&mut self, data_bus: &mut DataBus) {
        self.addr_byte = data_bus.read_segment_u8(self.seg_regs[REG_CS], self.ip);
        self.step_ip(1);
        self.mode = self.addr_byte >> 6;
        self.reg = (self.addr_byte >> 3) & 7;
        self.rm = self.addr_byte & 7;
        match self.mode {
            0 => {
                if self.rm == 6 {
                    self.disp_16 = data_bus.read_segment_u16(self.seg_regs[REG_CS], self.ip);
                    self.step_ip(2);
                }
                if ((self.rm == 2) || (self.rm == 3)) && !self.seg_override {
                    self.use_seg = self.seg_regs[REG_SS];
                }
            }
            1 => {
                self.disp_16 =
                    Self::sign_ext(data_bus.read_segment_u8(self.seg_regs[REG_CS], self.ip)) as u16;
                self.step_ip(1);
                if ((self.rm == 2) || (self.rm == 3) || (self.rm == 6)) && !self.seg_override {
                    self.use_seg = self.seg_regs[REG_SS];
                }
            }
            2 => {
                self.disp_16 = data_bus.read_segment_u16(self.seg_regs[REG_CS], self.ip);
                self.step_ip(2);
                if ((self.rm == 2) || (self.rm == 3) || (self.rm == 6)) && !self.seg_override {
                    self.use_seg = self.seg_regs[REG_SS];
                }
            }
            _ => {
                self.disp_16 = 0;
            }
        }
    }

    pub(crate) fn int_call(&mut self, data_bus: &mut DataBus, int_num: u8) {
        self.add_cycles(INTCALL_CYCLES);
        match int_num {
            0x13 => {
                self.int_13h(data_bus);
                return;
            }
            0x19 => {
                self.int_19h(data_bus);
                return;
            }
            _ => {}
        }
        self.push(data_bus, self.build_flags_word());
        self.push(data_bus, self.seg_regs(REG_CS));
        self.push(data_bus, self.ip());
        let addr = (int_num as u16).wrapping_mul(4).wrapping_add(2);
        let cs = data_bus.read_segment_u16(0, addr);
        self.set_seg_regs(REG_CS, cs);
        let ip = data_bus.read_segment_u16(0, (int_num as u16).wrapping_mul(4));
        self.set_ip(ip);
        self.set_ifl(0);
        self.set_tf(0);
    }

    pub(crate) fn raise_fault(&mut self, data_bus: &mut DataBus, int_num: u8) {
        self.set_ip(self.first_ip());
        self.int_call(data_bus, int_num);
    }

    pub(crate) fn push(&mut self, data_bus: &mut DataBus, push_val: u16) {
        unsafe {
            self.regs.word_regs[REG_SP] = self.regs.word_regs[REG_SP].wrapping_sub(2);
            let addr32 = ((self.seg_regs[REG_SS] as u32) << 4)
                .wrapping_add(self.regs.word_regs[REG_SP] as u32);
            data_bus.write16(addr32, push_val);
        }
    }

    pub(crate) fn pop(&mut self, data_bus: &mut DataBus) -> u16 {
        unsafe {
            let temp_val: u16 = data_bus.read16(
                ((self.seg_regs[REG_SS] as u32) << 4)
                    .wrapping_add(self.regs.word_regs[REG_SP] as u32),
            );
            self.regs.word_regs[REG_SP] = self.regs.word_regs[REG_SP].wrapping_add(2);
            temp_val
        }
    }

    pub(super) fn int_13h(&mut self, data_bus: &mut DataBus) {
        let orig_dl = self.register_8(REG_DL);
        let mut cur_disk = orig_dl;
        if (cur_disk & 0x80) != 0 {
            cur_disk -= 126;
        }
        if cur_disk > 3 {
            self.set_cf(1);
            self.set_register_8(REG_AH, 1);
            return;
        }

        match self.register_8(REG_AH) {
            0 => {
                // reset disk system
                self.set_register_8(REG_AH, 0);
                self.set_cf(0);
            }
            1 => {
                // return last status
                self.set_register_8(REG_AH, data_bus.bios_disk_last_ah());
                self.set_cf(data_bus.bios_disk_last_cf());
                return;
            }
            2 => {
                // read sector(s) into memory
                let inserted = data_bus.bios_disk_inserted(cur_disk as usize);
                if inserted {
                    let cyl = (self.register_8(REG_CH) as u16)
                        + (((self.register_8(REG_CL) as u16) >> 6) << 8);
                    let sect = (self.register_8(REG_CL) as u16) & 63;
                    let head = self.register_8(REG_DH) as u16;
                    let sectcount = self.register_8(REG_AL) as u16;

                    let req = DiskReadRequest {
                        drive_num: cur_disk,
                        dstseg: self.seg_regs(REG_ES),
                        dstoff: self.register_16(REG_BX),
                        cyl,
                        sect,
                        head,
                        sectcount,
                    };
                    match data_bus.bios_disk_read(req) {
                        Ok((data, start_addr, cur_sect)) => {
                            for (addr, val) in (start_addr..).zip(data) {
                                data_bus.write8(addr, val);
                            }
                            self.set_register_8(REG_AL, cur_sect as u8);
                            self.set_cf(0);
                            self.set_register_8(REG_AH, 0);
                        }
                        Err(e) => {
                            log::warn!("{:?}", e);
                            let err_code = match e {
                                DiskAccessError::NotInserted => 0x80,
                                DiskAccessError::Sector0 | DiskAccessError::InvalidOffset => 0x04,
                            };
                            self.set_register_8(REG_AL, 0);
                            self.set_cf(1);
                            self.set_register_8(REG_AH, err_code);
                        }
                    }
                } else {
                    self.set_cf(1);
                    self.set_register_8(REG_AH, 1);
                }
            }
            3 => {
                // write sector(s) from memory
                let inserted = data_bus.bios_disk_inserted(cur_disk as usize);
                if inserted {
                    let cyl = (self.register_8(REG_CH) as u16)
                        + (((self.register_8(REG_CL) as u16) >> 6) << 8);
                    let sect = (self.register_8(REG_CL) as u16) & 63;
                    let head = self.register_8(REG_DH) as u16;
                    let sectcount = self.register_8(REG_AL) as u16;
                    let dstseg = self.seg_regs(REG_ES) as u32;
                    let dstoff = self.register_16(REG_BX) as u32;
                    let mut dst_addr = (dstseg << 4) + dstoff;

                    let mut data: Vec<u8> = Vec::new();
                    for _ in 0..sectcount {
                        let mut buf = vec![0u8; SECTOR_SIZE as usize];
                        for item in buf.iter_mut().take(SECTOR_SIZE as usize) {
                            *item = data_bus.read8(dst_addr);
                            dst_addr += 1;
                        }
                        data.append(&mut buf);
                    }
                    match data_bus.bios_disk_write(data, cur_disk, cyl, sect, head) {
                        Ok(_) => {
                            self.set_register_8(REG_AL, sectcount as u8);
                            self.set_cf(0);
                            self.set_register_8(REG_AH, 0);
                        }
                        Err(e) => {
                            log::warn!("{:?}", e);
                            let err_code = match e {
                                DiskAccessError::NotInserted => 0x80,
                                DiskAccessError::Sector0 | DiskAccessError::InvalidOffset => 0x04,
                            };
                            self.set_register_8(REG_AL, 0);
                            self.set_cf(1);
                            self.set_register_8(REG_AH, err_code);
                        }
                    }
                } else {
                    self.set_cf(1);
                    self.set_register_8(REG_AH, 1);
                }
            }
            4 | 5 => {
                // format track
                self.set_cf(0);
                self.set_register_8(REG_AH, 0);
            }
            8 => {
                // get drive parameters
                let disk = data_bus.bios_disk_disk_ref(cur_disk as usize);
                if disk.inserted {
                    let max_cyl = disk.cyls.saturating_sub(1).min(1023);
                    let max_head = disk.heads.saturating_sub(1);
                    let max_sect = (disk.sects & 0x3F) as u8;
                    self.set_cf(0);
                    self.set_register_8(REG_AH, 0);
                    self.set_register_8(REG_CH, (max_cyl & 0xFF) as u8);
                    self.set_register_8(REG_CL, max_sect | (((max_cyl >> 8) as u8 & 0x03) << 6));
                    self.set_register_8(REG_DH, max_head as u8);
                    if cur_disk < 2 {
                        self.set_register_8(REG_BL, 4);
                        self.set_register_8(REG_DL, 2);
                    } else {
                        self.set_register_8(REG_DL, data_bus.bios_disk_num_hdds());
                    }
                } else {
                    self.set_cf(1);
                    self.set_register_8(REG_AH, 0xAA);
                }
            }
            _ => {
                self.set_cf(1);
            }
        }

        data_bus.set_bios_disk_last_ah(self.register_8(REG_AH));
        data_bus.set_bios_disk_last_cf(self.cf());

        if (orig_dl & 0x80) != 0 {
            let ah = self.register_8(REG_AH);
            data_bus.write8(0x474, ah);
        }
    }

    pub(super) fn int_19h(&mut self, data_bus: &mut DataBus) {
        let count = data_bus.bios_disk_num_hdds();
        data_bus.write8(0x475, count);

        //put "STI" and then "JMP -1" code at bootloader location in case nothing gets read from disk
        data_bus.write8(0x07C00, 0xFB);
        data_bus.write8(0x07C01, 0xEB);
        data_bus.write8(0x07C02, 0xFE);
        self.set_register_8(REG_DL, data_bus.bios_disk_boot_drive() as u8);
        let cond = self.register_8(REG_DL) & 0x80;
        let drive_num = if cond != 0 {
            self.register_8(REG_DL) - 126
        } else {
            self.register_8(REG_DL)
        };

        let req = DiskReadRequest {
            drive_num,
            dstseg: 0x0000,
            dstoff: 0x7C00,
            cyl: 0,
            sect: 1,
            head: 0,
            sectcount: 1,
        };
        let res = data_bus.bios_disk_read(req);
        match res {
            Ok((data, start_addr, cur_sect)) => {
                for (addr, val) in (start_addr..).zip(data) {
                    data_bus.write8(addr, val);
                }
                self.set_register_8(REG_AL, cur_sect as u8);
                self.set_register_8(REG_AH, 0);
                self.set_cf(0);
            }
            Err(e) => {
                log::warn!("{:?}", e)
            }
        }
        self.set_seg_regs(REG_CS, 0x0000);
        self.set_ip(0x7C00);
    }

    pub(super) fn read_rm_8(&mut self, data_bus: &mut DataBus, rm_val: u8) -> u8 {
        unsafe {
            if self.mode < 3 {
                self.calculate_effective_address(rm_val);
                return data_bus.read8(self.ea);
            }
            self.regs.byte_regs[BYTE_REG_TABLE[rm_val as usize] as usize]
        }
    }

    pub(super) fn calculate_effective_address(&mut self, rm_val: u8) {
        unsafe {
            let mut temp_ea: u32 = 0;
            let disp16 = self.disp_16 as u32;
            let mode = self.mode;
            match mode {
                0 => match rm_val {
                    0 => {
                        let bx = self.regs.word_regs[REG_BX] as u32;
                        let si = self.regs.word_regs[REG_SI] as u32;
                        temp_ea = bx + si;
                    }
                    1 => {
                        let bx = self.regs.word_regs[REG_BX] as u32;
                        let di = self.regs.word_regs[REG_DI] as u32;
                        temp_ea = bx + di;
                    }
                    2 => {
                        let bp = self.regs.word_regs[REG_BP] as u32;
                        let si = self.regs.word_regs[REG_SI] as u32;
                        temp_ea = bp + si;
                    }
                    3 => {
                        let bp = self.regs.word_regs[REG_BP] as u32;
                        let di = self.regs.word_regs[REG_DI] as u32;
                        temp_ea = bp + di;
                    }
                    4 => temp_ea = self.regs.word_regs[REG_SI] as u32,
                    5 => temp_ea = self.regs.word_regs[REG_DI] as u32,
                    6 => temp_ea = disp16,
                    7 => temp_ea = self.regs.word_regs[REG_BX] as u32,
                    _ => {}
                },
                1 | 2 => match rm_val {
                    0 => {
                        let bx = self.regs.word_regs[REG_BX] as u32;
                        let si = self.regs.word_regs[REG_SI] as u32;
                        temp_ea = bx + si + disp16;
                    }
                    1 => {
                        let bx = self.regs.word_regs[REG_BX] as u32;
                        let di = self.regs.word_regs[REG_DI] as u32;
                        temp_ea = bx + di + disp16;
                    }
                    2 => {
                        let bp = self.regs.word_regs[REG_BP] as u32;
                        let si = self.regs.word_regs[REG_SI] as u32;
                        temp_ea = bp + si + disp16;
                    }
                    3 => {
                        let bp = self.regs.word_regs[REG_BP] as u32;
                        let di = self.regs.word_regs[REG_DI] as u32;
                        temp_ea = bp + di + disp16;
                    }
                    4 => temp_ea = self.regs.word_regs[REG_SI] as u32 + disp16,
                    5 => temp_ea = self.regs.word_regs[REG_DI] as u32 + disp16,
                    6 => temp_ea = self.regs.word_regs[REG_BP] as u32 + disp16,
                    7 => temp_ea = self.regs.word_regs[REG_BX] as u32 + disp16,
                    _ => {}
                },
                _ => {}
            }

            let useseg = self.use_seg as u32;
            self.ea = (temp_ea & 0xFFFF) + (useseg << 4);
        }
    }

    pub(super) fn op_add8(&mut self) {
        let oper1b = self.oper1b;
        let oper2b = self.oper2b;
        self.res8 = oper1b.wrapping_add(oper2b);
        self.flag_add8(oper1b, oper2b);
    }

    pub(super) fn flag_add8(&mut self, v1: u8, v2: u8) {
        /* v1 = destination operand, v2 = source operand */
        let dst = v1 as u16 + v2 as u16;
        self.flag_szp8(dst as u8);
        self.cf = ((dst & 0xFF00) != 0) as u8;
        self.of = (((dst ^ v1 as u16) & (dst ^ v2 as u16) & 0x80) == 0x80) as u8;
        self.af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn flag_szp8(&mut self, value: u8) {
        self.zf = (value == 0) as u8; /* set or clear zero flag */
        self.sf = ((value & 0x80) != 0) as u8; /* set or clear sign flag */
        self.pf = PARITY[value as usize]; /* retrieve parity state from lookup table */
    }

    pub(super) fn write_rm_8(&mut self, data_bus: &mut DataBus, rm_val: u8, value: u8) {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rm_val);
                data_bus.write8(self.ea, value);
            } else {
                self.regs.byte_regs[BYTE_REG_TABLE[rm_val as usize] as usize] = value;
            }
        }
    }

    #[inline]
    pub(super) fn op_add16(&mut self) {
        self.res16 = self.oper1.wrapping_add(self.oper2);
        self.flag_add16(self.oper1, self.oper2);
    }

    pub(super) fn flag_add16(&mut self, v1: u16, v2: u16) {
        /* v1 = destination operand, v2 = source operand */
        let dst = v1 as u32 + v2 as u32;
        self.flag_szp16(dst as u16);
        self.cf = ((dst & 0xFFFF0000) != 0) as u8;
        self.of = (((dst ^ v1 as u32) & (dst ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        self.af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn flag_szp16(&mut self, value: u16) {
        self.zf = (value == 0) as u8; /* set or clear zero flag */
        self.sf = ((value & 0x8000) != 0) as u8; /* set or clear sign flag */
        self.pf = PARITY[(value & 255) as usize]; /* retrieve parity state from lookup table */
    }

    pub(super) fn write_rm_16(&mut self, data_bus: &mut DataBus, rm_val: u8, value: u16) {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rm_val);
                data_bus.write16(self.ea, value);
            } else {
                self.regs.word_regs[rm_val as usize] = value;
            }
        }
    }

    pub(super) fn read_rm_16(&mut self, data_bus: &mut DataBus, rm_val: u8) -> u16 {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rm_val);
                return data_bus.read16(self.ea);
            }
            self.regs.word_regs[rm_val as usize]
        }
    }

    #[inline]
    pub(super) fn modrm_reg_16(&self, reg_id: u8) -> u16 {
        unsafe { self.regs.word_regs[reg_id as usize] }
    }

    #[inline]
    pub(super) fn modrm_reg_8(&mut self, reg_id: u8) -> u8 {
        unsafe { self.regs.byte_regs[BYTE_REG_TABLE[reg_id as usize] as usize] }
    }

    #[inline]
    pub(super) fn sign_ext(value: u8) -> i16 {
        value as i8 as i16
    }

    #[inline]
    pub(super) fn set_modrm_reg_8(&mut self, reg_id: u8, write_val: u16) {
        unsafe {
            self.regs.byte_regs[BYTE_REG_TABLE[reg_id as usize] as usize] = write_val as u8;
        }
    }
    #[inline]
    pub(super) fn set_modrm_reg_16(&mut self, reg_id: u8, write_val: u16) {
        unsafe { self.regs.word_regs[reg_id as usize] = write_val }
    }

    #[inline]
    pub(super) fn op_or8(&mut self) {
        self.res8 = self.oper1b | self.oper2b;
        self.flag_log8(self.res8);
    }

    #[inline]
    pub(super) fn flag_log8(&mut self, value: u8) {
        self.flag_szp8(value);
        self.cf = 0;
        self.of = 0; /* bitwise logic ops always clear carry and overflow */
    }

    #[inline]
    pub(super) fn op_or16(&mut self) {
        self.res16 = self.oper1 | self.oper2;
        self.flag_log16(self.res16);
    }

    #[inline]
    pub(super) fn flag_log16(&mut self, value: u16) {
        self.flag_szp16(value);
        self.cf = 0;
        self.of = 0; /* bitwise logic ops always clear carry and overflow */
    }

    #[inline]
    pub(super) fn op_adc8(&mut self) {
        self.res8 = self.oper1b.wrapping_add(self.oper2b).wrapping_add(self.cf);
        self.flag_adc8(self.oper1b, self.oper2b, self.cf);
    }

    #[inline]
    pub(super) fn op_adc16(&mut self) {
        self.res16 = self
            .oper1
            .wrapping_add(self.oper2)
            .wrapping_add(self.cf as u16);
        self.flag_adc16(self.oper1, self.oper2, self.cf as u16);
    }

    #[inline]
    pub(super) fn flag_adc8(&mut self, v1: u8, v2: u8, v3: u8) {
        /* v1 = destination operand, v2 = source operand, v3 = carry flag */
        let dst: u16 = v1 as u16 + v2 as u16 + v3 as u16;
        self.flag_szp8(dst as u8);
        self.of = (((dst ^ v1 as u16) & (dst ^ v2 as u16) & 0x80) == 0x80) as u8; /* set or clear overflow flag */
        self.cf = ((dst & 0xFF00) != 0) as u8; /* set or clear carry flag */
        self.af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8; /* set or clear auxilliary flag */
    }

    #[inline]
    pub(super) fn flag_adc16(&mut self, v1: u16, v2: u16, v3: u16) {
        let dst: u32 = v1 as u32 + v2 as u32 + v3 as u32;
        self.flag_szp16(dst as u16);
        self.of = ((((dst ^ v1 as u32) & (dst ^ v2 as u32)) & 0x8000) == 0x8000) as u8;
        self.cf = ((dst & 0xFFFF0000) != 0) as u8;
        self.af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn op_sbb8(&mut self) {
        self.res8 = self.oper1b.wrapping_sub(self.oper2b.wrapping_add(self.cf));
        self.flag_sbb8(self.oper1b, self.oper2b, self.cf);
    }

    pub(super) fn flag_sbb8(&mut self, v1: u8, v2: u8, v3: u8) {
        /* v1 = destination operand, v2 = source operand, v3 = carry flag */
        let sub = v2 as u16 + v3 as u16;
        let dst = (v1 as u16).wrapping_sub(sub);
        self.flag_szp8(dst as u8);
        self.cf = ((dst & 0xFF00) != 0) as u8;
        self.of = (((dst ^ v1 as u16) & (v1 as u16 ^ sub) & 0x80) == 0x80) as u8;
        self.af = (((v1 as u16 ^ sub ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn op_sbb16(&mut self) {
        self.res16 = self
            .oper1
            .wrapping_sub(self.oper2.wrapping_add(self.cf as u16));
        self.flag_sbb16(self.oper1, self.oper2, self.cf as u16);
    }

    pub(super) fn flag_sbb16(&mut self, v1: u16, v2: u16, v3: u16) {
        /* v1 = destination operand, v2 = source operand, v3 = carry flag */
        let sub = v2 as u32 + v3 as u32;
        let dst = (v1 as u32).wrapping_sub(sub);
        self.flag_szp16(dst as u16);
        self.cf = ((dst & 0xFFFF0000) != 0) as u8;
        self.of = (((dst ^ v1 as u32) & (v1 as u32 ^ sub) & 0x8000) == 0x8000) as u8;
        self.af = (((v1 as u32 ^ sub ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn op_and8(&mut self) {
        self.res8 = self.oper1b & self.oper2b;
        self.flag_log8(self.res8);
    }

    #[inline]
    pub(super) fn op_and16(&mut self) {
        self.res16 = self.oper1 & self.oper2;
        self.flag_log16(self.res16);
    }

    #[inline]
    pub(super) fn op_sub8(&mut self) {
        self.res8 = self.oper1b.wrapping_sub(self.oper2b);
        self.flag_sub8(self.oper1b, self.oper2b);
    }

    pub(super) fn flag_sub8(&mut self, v1: u8, v2: u8) {
        /* v1 = destination operand, v2 = source operand */
        let dst = (v1 as u16).wrapping_sub(v2 as u16);
        self.flag_szp8(dst as u8);
        self.cf = ((dst & 0xFF00) != 0) as u8;
        self.of = (((dst ^ v1 as u16) & (v1 as u16 ^ v2 as u16) & 0x80) == 0x80) as u8;
        self.af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
    }

    #[inline]
    pub(super) fn op_sub16(&mut self) {
        self.res16 = self.oper1.wrapping_sub(self.oper2);
        self.flag_sub16(self.oper1, self.oper2);
    }

    pub(super) fn flag_sub16(&mut self, v1: u16, v2: u16) {
        /* v1 = destination operand, v2 = source operand */
        let dst = (v1 as u32).wrapping_sub(v2 as u32);
        self.flag_szp16(dst as u16);
        self.cf = ((dst & 0xFFFF0000) != 0) as u8;
        self.of = (((dst ^ v1 as u32) & (v1 as u32 ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        self.af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
    }

    pub(super) fn op_group2_16(&mut self, count: u8) -> u16 {
        let count = count & 0x1F;
        if count == 0 {
            return self.oper1;
        }
        let mut s: u32 = self.oper1 as u32;
        let mut old_cf: u32;
        let mut msb: u32;

        match self.reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=count as u32 {
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s <<= 1;
                    s |= self.cf as u32
                }
                if count == 1 {
                    self.of = (self.cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            1 => {
                /* ROR r/m8 */
                for _ in 1..=count as u32 {
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | ((self.cf as u32) << 15);
                }
                if count == 1 {
                    self.of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=count as u32 {
                    old_cf = self.cf as u32;
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s <<= 1;
                    s |= old_cf;
                }
                if count == 1 {
                    self.of = (self.cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=count as u32 {
                    old_cf = self.cf as u32;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | (old_cf << 15);
                }
                if count == 1 {
                    self.of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=count as u32 {
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s = (s << 1) & 0xFFFF;
                }
                self.of = if count == 1 && self.cf as u32 == (s >> 15) {
                    0
                } else {
                    1
                };
                self.flag_szp16(s as u16);
            }
            5 => {
                /* SHR r/m8 */
                self.of = if count == 1 && (s & 0x8000) != 0 {
                    1
                } else {
                    0
                };
                for _ in 1..=count as u32 {
                    self.cf = (s & 1) as u8;
                    s >>= 1;
                }
                self.flag_szp16(s as u16);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=count as u32 {
                    msb = s & 0x8000;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | msb;
                }
                self.of = 0;
                self.flag_szp16(s as u16);
            }
            _ => {}
        }
        (s & 0xFFFF) as u16
    }

    pub fn op_group2_8(&mut self, count: u8) -> u8 {
        let count = count & 0x1F;
        if count == 0 {
            return self.oper1b;
        }
        let mut s: u16 = self.oper1b as u16;
        let mut old_cf: u16;
        let mut msb: u16;

        match self.reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=count as u16 {
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s <<= 1;
                    s |= self.cf as u16;
                }
                self.of = if count == 1 {
                    if ((s & 0x80) != 0) ^ (self.cf != 0) {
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
                for _ in 1..=count as u16 {
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | ((self.cf as u16) << 7);
                }
                if count == 1 {
                    self.of = ((s >> 7) ^ ((s >> 6) & 1)) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=count as u16 {
                    old_cf = self.cf as u16;
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s <<= 1;
                    s |= old_cf;
                }
                if count == 1 {
                    self.of = (self.cf as u16 ^ ((s >> 7) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=count as u16 {
                    old_cf = self.cf as u16;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | (old_cf << 7);
                }
                if count == 1 {
                    self.of = (((s >> 7) ^ ((s >> 6) & 1)) & 0xFF) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=count as u16 {
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = (s << 1) & 0xFF;
                }
                self.of = if (count == 1) && ((self.cf as u16) == (s >> 7)) {
                    0
                } else {
                    1
                };
                self.flag_szp8(s as u8);
            }
            5 => {
                /* SHR r/m8 */
                self.of = if (count == 1) && ((s & 0x80) != 0) {
                    1
                } else {
                    0
                };
                for _ in 1..=count as u16 {
                    self.cf = (s & 1) as u8;
                    s >>= 1;
                }
                self.flag_szp8(s as u8);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=count as u16 {
                    msb = s & 0x80;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | msb;
                }
                self.of = 0;
                self.flag_szp8(s as u8);
            }
            _ => {}
        }

        (s & 0xFF) as u8
    }

    pub(super) fn op_idiv_8(&mut self, data_bus: &mut DataBus, val_div: u16, divisor: u8) {
        unsafe {
            if divisor == 0 {
                self.raise_fault(data_bus, 0);
                return;
            }

            let dividend = val_div as i16 as i32;
            let divisor = divisor as i8 as i32;
            let quotient = dividend / divisor;
            let remainder = dividend % divisor;
            if !(-128..=127).contains(&quotient) {
                self.raise_fault(data_bus, 0);
                return;
            }

            self.regs.byte_regs[REG_AH] = (remainder as i8) as u8;
            self.regs.byte_regs[REG_AL] = (quotient as i8) as u8;
        }
    }

    pub(super) fn op_div_8(&mut self, data_bus: &mut DataBus, val_div: u16, divisor: u8) {
        unsafe {
            if divisor == 0 {
                self.raise_fault(data_bus, 0);
                return;
            }

            if (val_div / divisor as u16) > 0xFF {
                self.raise_fault(data_bus, 0);
                return;
            }

            self.regs.byte_regs[REG_AH] = (val_div % divisor as u16) as u8;
            self.regs.byte_regs[REG_AL] = (val_div / divisor as u16) as u8;
        }
    }

    pub(super) fn op_idiv_16(&mut self, data_bus: &mut DataBus, val_div: u32, divisor: u16) {
        unsafe {
            if divisor == 0 {
                self.raise_fault(data_bus, 0);
                return;
            }

            let dividend = val_div as i32;
            let divisor = divisor as i16 as i32;
            if dividend == i32::MIN && divisor == -1 {
                self.raise_fault(data_bus, 0);
                return;
            }
            let quotient = dividend / divisor;
            if !(-32768..=32767).contains(&quotient) {
                self.raise_fault(data_bus, 0);
                return;
            }

            self.regs.word_regs[REG_AX] = (quotient & 0xFFFF) as u16;
            self.regs.word_regs[REG_DX] = (dividend % divisor) as u16;
        }
    }

    pub(super) fn op_div_16(&mut self, data_bus: &mut DataBus, val_div: u32, divisor: u16) {
        unsafe {
            if divisor == 0 {
                self.raise_fault(data_bus, 0);
                return;
            }

            if (val_div / divisor as u32) > 0xFFFF {
                self.raise_fault(data_bus, 0);
                return;
            }

            self.regs.word_regs[REG_DX] = (val_div % divisor as u32) as u16;
            self.regs.word_regs[REG_AX] = (val_div / divisor as u32) as u16;
        }
    }

    #[inline]
    pub(super) fn op_xor8(&mut self) {
        self.res8 = self.oper1b ^ self.oper2b;
        self.flag_log8(self.res8);
    }

    #[inline]
    pub(super) fn op_xor16(&mut self) {
        self.res16 = self.oper1 ^ self.oper2;
        self.flag_log16(self.res16);
    }

    pub(super) fn parse_flags_word(&mut self, y: u16) {
        let tmp = y;
        self.cf = (tmp & 1) as u8;
        self.pf = ((tmp >> 2) & 1) as u8;
        self.af = ((tmp >> 4) & 1) as u8;
        self.zf = ((tmp >> 6) & 1) as u8;
        self.sf = ((tmp >> 7) & 1) as u8;
        self.tf = ((tmp >> 8) & 1) as u8;
        self.ifl = ((tmp >> 9) & 1) as u8;
        self.df = ((tmp >> 10) & 1) as u8;
        self.of = ((tmp >> 11) & 1) as u8;
    }

    #[inline]
    pub(super) fn seg_reg(&self, reg_id: u8) -> u16 {
        self.seg_regs[reg_id as usize]
    }

    #[inline]
    pub(super) fn set_seg_reg(&mut self, reg_id: u8, write_val: u16) {
        self.seg_regs[reg_id as usize] = write_val
    }
}

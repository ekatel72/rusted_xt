use super::cpu_state::{
    Cpu, regah, regal, regax, regbh, regbl, regbp, regbx, regch, regcl, regcs, regdh, regdi, regdl,
    regdx, regsi, regsp, regss,
};
use crate::machine::{cpu::reges, data_bus::DataBus, modules::disk::biosdisk::SECTOR_SIZE};

const BYTEREGTABLE: [u8; 8] = [
    regal as u8,
    regcl as u8,
    regdl as u8,
    regbl as u8,
    regah as u8,
    regch as u8,
    regdh as u8,
    regbh as u8,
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

impl Cpu {
    pub(crate) fn modregrm(&mut self, databus: &mut DataBus) {
        let cs = self.segregs[regcs];
        let ip = self.ip;
        self.addrbyte = databus.read_seg8(cs, ip);
        self.step_ip(1);
        let addrbyte = self.addrbyte;
        self.mode = addrbyte >> 6;
        self.reg = (addrbyte >> 3) & 7;
        self.rm = addrbyte & 7;
        let ip = self.ip;
        let rm = self.rm;
        let segoverride = self.segoverride;
        let mode = self.mode;
        match mode {
            0 => {
                if rm == 6 {
                    self.disp16 = databus.read_seg16(cs, ip);
                    self.step_ip(2);
                }
                if ((rm == 2) || (rm == 3)) && segoverride == 0 {
                    let ss = self.segregs[regss];
                    self.useseg = ss;
                }
            }
            1 => {
                self.disp16 = Self::signext(databus.read_seg8(cs, ip)) as u16;
                self.step_ip(1);
                if ((rm == 2) || (rm == 3) || (rm == 6)) && segoverride == 0 {
                    let ss = self.segregs[regss];
                    self.useseg = ss;
                }
            }
            2 => {
                self.disp16 = databus.read_seg16(cs, ip);
                self.step_ip(2);
                if ((rm == 2) || (rm == 3) || (rm == 6)) && segoverride == 0 {
                    let ss = self.segregs[regss];
                    self.useseg = ss;
                }
            }
            _ => {
                self.disp8 = 0;
                self.disp16 = 0;
            }
        }
    }

    pub(crate) fn intcall(&mut self, databus: &mut DataBus, intnum: u8) {
        match intnum {
            0x13 => {
                self.int13h(databus, intnum);
                return;
            }
            0x19 => {
                self.int19h(databus, intnum);
                return;
            }
            _ => {}
        }
        self.push(databus, self.build_flags_word());
        self.push(databus, self.segregs(regcs));
        self.push(databus, self.ip());
        let v = databus.read_seg16(0, (intnum.wrapping_mul(4) + 2) as u16);
        self.set_segregs(regcs, v);
        let ip = databus.read_seg16(0, (intnum.wrapping_mul(4)) as u16);
        self.set_ip(ip);
        self.set_ifl(0);
        self.set_tf(0);
    }

    pub(crate) fn push(&mut self, databus: &mut DataBus, pushval: u16) {
        unsafe {
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_sub(2);
            databus.write16(
                ((self.segregs[regss] as u32) << 4).wrapping_add(self.regs.wordregs[regsp] as u32),
                pushval,
            );
        }
    }

    pub(crate) fn pop(&mut self, databus: &mut DataBus) -> u16 {
        unsafe {
            let tempval: u16 = databus.read16(
                ((self.segregs[regss] as u32) << 4).wrapping_add(self.regs.wordregs[regsp] as u32),
            );
            self.regs.wordregs[regsp] = self.regs.wordregs[regsp].wrapping_add(2);
            tempval
        }
    }

    pub(super) fn int13h(&mut self, databus: &mut DataBus, intnum: u8) {
        if intnum != 0x13 {
            return;
        }
        let mut curdisk: u8;

        curdisk = self.register8(regdl);
        if (curdisk & 0x80) != 0 {
            curdisk = curdisk - 126;
        }
        if curdisk > 3 {
            self.set_cf(1);
            self.set_register8(regah, 1);
            return;
        }

        match self.register8(regah) {
            0 => {
                //reset disk system
                self.set_register8(regah, 0);
                self.set_cf(0); //useless function in an emulator. say success and return.
            }
            1 => {
                //return last status
                self.set_register8(regah, databus.bios_disk_lastah());
                self.set_cf(databus.bios_disk_lastcf());
                return;
            }
            2 => {
                //read sector(s) into memory
                let inserted = databus.bios_disk_inserted(curdisk as usize);
                if inserted {
                    let cyl = (self.register8(regch) as u16)
                        + ((self.register8(regcl) as u16) / 64) * 256;
                    let sect = (self.register8(regcl) as u16) & 63;
                    let head = self.register8(regdh) as u16;
                    let sectcount = self.register8(regal) as u16;

                    if let Ok((data, start_addr, cur_sect)) = databus.bios_disk_read(
                        curdisk,
                        self.segregs(reges),
                        self.register16(regbx),
                        cyl,
                        sect,
                        head,
                        sectcount,
                    ) {
                        for (addr, val) in (start_addr..).zip(data) {
                            databus.write8(addr, val);
                        }
                        self.set_register8(regal, cur_sect as u8);
                    }
                    self.set_cf(0);
                    self.set_register8(regah, 0);
                } else {
                    self.set_cf(1);
                    self.set_register8(regah, 1);
                }
            }
            3 => {
                //write sector(s) from memory
                let inserted = databus.bios_disk_inserted(curdisk as usize);
                if inserted {
                    let cyl = (self.register8(regch) as u16)
                        + ((self.register8(regcl) as u16) / 64) * 256;

                    let sect = (self.register8(regcl) as u16) & 63;
                    let head = self.register8(regdh) as u16;
                    let sectcount = self.register8(regal) as u16;

                    let dstseg = self.register16(regbx) as u32;
                    let dstoff = cyl as u32;
                    let mut dst_addr = (dstseg << 4) + dstoff;
                    let mut data: Vec<u8> = Vec::new();
                    for _ in 0..sectcount {
                        let mut buf = vec![0u8; SECTOR_SIZE as usize];
                        for i in 0..SECTOR_SIZE as usize {
                            buf[i] = databus.read8(dst_addr);
                            dst_addr += 1;
                        }
                        data.append(&mut buf);
                    }
                    if let Ok(_) = databus.bios_disk_write(data, curdisk, cyl, sect, head) {
                        self.set_register8(regal, sectcount as u8);
                    }
                    self.set_cf(0);
                    self.set_register8(regah, 0);
                } else {
                    self.set_cf(1);
                    self.set_register8(regah, 1);
                }
            }
            4 | 5 => {
                //format track
                self.set_cf(0);
                self.set_register8(regah, 0);
            }
            8 => {
                //get drive parameters
                let disk = databus.bios_disk_disk_ref(curdisk as usize);
                if disk.inserted {
                    self.set_cf(0);
                    self.set_register8(regah, 0);
                    self.set_register8(regch, (disk.cyls - 1) as u8);
                    self.set_register8(regcl, (disk.sects & 63) as u8);
                    let v = self.register8(regcl) as u8 + ((disk.cyls / 256) * 64) as u8;
                    self.set_register8(regcl, v);
                    self.set_register8(regdh, (disk.heads - 1) as u8);
                    if curdisk < 2 {
                        self.set_register8(regbl, 4);
                        self.set_register8(regdl, 2);
                    } else {
                        self.set_register8(regdl, databus.bios_disk_num_hdds());
                    }
                } else {
                    self.set_cf(1);
                    self.set_register8(regah, 0xAA);
                }
            }
            _ => {
                self.set_cf(1);
            }
        }

        databus.set_bios_disk_lastah(self.register8(regah));
        databus.set_bios_disk_lastcf(self.cf());

        if (self.register8(regdl) & 0x80) != 0 {
            let ah = self.register8(regah);
            databus.write8(0x474, ah);
        }
    }

    pub(super) fn int19h(&mut self, databus: &mut DataBus, intnum: u8) {
        if intnum != 0x19 {
            return;
        }
        let cnt = databus.bios_disk_num_hdds();
        databus.write8(0x475, cnt);

        //put "STI" and then "JMP -1" code at bootloader location in case nothing gets read from disk
        databus.write8(0x07C00, 0xFB);
        databus.write8(0x07C01, 0xEB);
        databus.write8(0x07C02, 0xFE);
        self.set_register8(regdl, databus.bios_disk_boot_drive() as u8);
        let cond = self.register8(regdl) & 0x80;
        let drive_num = if cond != 0 {
            self.register8(regdl) - 126
        } else {
            self.register8(regdl)
        };

        if let Ok((data, start_addr, cur_sect)) =
            databus.bios_disk_read(drive_num, 0x0000, 0x7C00, 0, 1, 0, 1)
        {
            for (addr, val) in (start_addr..).zip(data) {
                databus.write8(addr, val);
            }
            self.set_register8(regal, cur_sect as u8);
            self.set_register8(regah, 0);
            self.set_cf(0);
        }
        self.set_segregs(regcs, 0x0000);
        self.set_ip(0x7C00);
    }

    pub(super) fn readrm8(&mut self, databus: &mut DataBus, rmval: u8) -> u8 {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rmval);
                let ea = self.ea;
                return databus.read8(ea);
            }
            self.regs.byteregs[BYTEREGTABLE[rmval as usize] as usize]
        }
    }

    pub(super) fn calculate_effective_address(&mut self, rmval: u8) {
        unsafe {
            let mut tempea: u32 = 0;
            let disp16 = self.disp16 as u32;
            let mode = self.mode;
            match mode {
                0 => match rmval {
                    0 => {
                        let bx = self.regs.wordregs[regbx] as u32;
                        let si = self.regs.wordregs[regsi] as u32;
                        tempea = bx + si;
                    }
                    1 => {
                        let bx = self.regs.wordregs[regbx] as u32;
                        let di = self.regs.wordregs[regdi] as u32;
                        tempea = bx + di;
                    }
                    2 => {
                        let bp = self.regs.wordregs[regbp] as u32;
                        let si = self.regs.wordregs[regsi] as u32;
                        tempea = bp + si;
                    }
                    3 => {
                        let bp = self.regs.wordregs[regbp] as u32;
                        let di = self.regs.wordregs[regdi] as u32;
                        tempea = bp + di;
                    }
                    4 => tempea = self.regs.wordregs[regsi] as u32,
                    5 => tempea = self.regs.wordregs[regdi] as u32,
                    6 => tempea = disp16,
                    7 => tempea = self.regs.wordregs[regbx] as u32,
                    _ => {}
                },
                1 | 2 => match rmval {
                    0 => {
                        let bx = self.regs.wordregs[regbx] as u32;
                        let si = self.regs.wordregs[regsi] as u32;
                        tempea = bx + si + disp16;
                    }
                    1 => {
                        let bx = self.regs.wordregs[regbx] as u32;
                        let di = self.regs.wordregs[regdi] as u32;
                        tempea = bx + di + disp16;
                    }
                    2 => {
                        let bp = self.regs.wordregs[regbp] as u32;
                        let si = self.regs.wordregs[regsi] as u32;
                        tempea = bp + si + disp16;
                    }
                    3 => {
                        let bp = self.regs.wordregs[regbp] as u32;
                        let di = self.regs.wordregs[regdi] as u32;
                        tempea = bp + di + disp16;
                    }
                    4 => tempea = self.regs.wordregs[regsi] as u32 + disp16,
                    5 => tempea = self.regs.wordregs[regdi] as u32 + disp16,
                    6 => tempea = self.regs.wordregs[regbp] as u32 + disp16,
                    7 => tempea = self.regs.wordregs[regbx] as u32 + disp16,
                    _ => {}
                },
                _ => {}
            }

            let useseg = self.useseg as u32;
            self.ea = (tempea & 0xFFFF) + (useseg << 4);
        }
    }

    pub(super) fn op_add8(&mut self) {
        let oper1b = self.oper1b;
        let oper2b = self.oper2b;
        let v = oper1b.wrapping_add(oper2b);
        self.res8 = v;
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

    pub(super) fn writerm8(&mut self, databus: &mut DataBus, rmval: u8, value: u8) {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rmval);
                databus.write8(self.ea, value);
            } else {
                self.regs.byteregs[BYTEREGTABLE[rmval as usize] as usize] = value;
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

    pub(super) fn writerm16(&mut self, databus: &mut DataBus, rmval: u8, value: u16) {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rmval);
                databus.write16(self.ea, value);
            } else {
                self.regs.wordregs[rmval as usize] = value;
            }
        }
    }

    pub(super) fn readrm16(&mut self, databus: &mut DataBus, rmval: u8) -> u16 {
        unsafe {
            let mode = self.mode;
            if mode < 3 {
                self.calculate_effective_address(rmval);
                return databus.read16(self.ea);
            }
            self.regs.wordregs[rmval as usize]
        }
    }

    #[inline]
    pub(super) fn reg16(&self, regid: u8) -> u16 {
        unsafe { self.regs.wordregs[regid as usize] }
    }

    #[inline]
    pub(super) fn reg8(&mut self, regid: u8) -> u8 {
        unsafe { self.regs.byteregs[BYTEREGTABLE[regid as usize] as usize] }
    }

    #[inline]
    pub(super) fn signext(value: u8) -> i16 {
        value as i8 as i16
    }

    #[inline]
    pub(super) fn set_reg8(&mut self, regid: u8, writeval: u16) {
        unsafe {
            self.regs.byteregs[BYTEREGTABLE[regid as usize] as usize] = writeval as u8;
        }
    }
    #[inline]
    pub(super) fn set_reg16(&mut self, regid: u8, writeval: u16) {
        unsafe { self.regs.wordregs[regid as usize] = writeval }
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
        self.res8 = self.oper1b - (self.oper2b + self.cf);
        self.flag_sbb8(self.oper1b, self.oper2b, self.cf);
    }

    pub(super) fn flag_sbb8(&mut self, v1: u8, v2: u8, v3: u8) {
        /* v1 = destination operand, v2 = source operand, v3 = carry flag */
        let v2 = v2 + v3;
        let dst = v1 as u16 - v2 as u16;
        self.flag_szp8(dst as u8);
        self.cf = ((dst & 0xFF00) != 0) as u8;
        self.of = (((dst ^ v1 as u16) & (v1 as u16 ^ v2 as u16) & 0x80) == 0x80) as u8;
        self.af = (((v1 as u16 ^ v2 as u16 ^ dst) & 0x10) == 0x10) as u8;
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
        let v2 = v2.wrapping_add(v3);
        let dst = (v1 as u32).wrapping_sub(v2 as u32);
        self.flag_szp16(dst as u16);
        self.cf = ((dst & 0xFFFF0000) != 0) as u8;
        self.of = (((dst ^ v1 as u32) & (v1 as u32 ^ v2 as u32) & 0x8000) == 0x8000) as u8;
        self.af = (((v1 as u32 ^ v2 as u32 ^ dst) & 0x10) == 0x10) as u8;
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

    pub(super) fn op_grp2_16(&mut self, cnt: u8) -> u16 {
        let mut s: u32 = self.oper1 as u32;
        let mut oldcf: u32;
        let mut msb: u32;
        let cnt = cnt & 0x1F;

        match self.reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=cnt as u32 {
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s = s << 1;
                    s = s | self.cf as u32;
                }
                if cnt == 1 {
                    self.of = (self.cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            1 => {
                /* ROR r/m8 */
                for _ in 1..=cnt as u32 {
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | ((self.cf as u32) << 15);
                }
                if cnt == 1 {
                    self.of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=cnt as u32 {
                    oldcf = self.cf as u32;
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s = s << 1;
                    s = s | oldcf;
                }
                if cnt == 1 {
                    self.of = (self.cf as u32 ^ ((s >> 15) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=cnt as u32 {
                    oldcf = self.cf as u32;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | (oldcf << 15);
                }
                if cnt == 1 {
                    self.of = (((s >> 15) ^ ((s >> 14) & 1)) & 1) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=cnt as u32 {
                    self.cf = ((s & 0x8000) != 0) as u8;
                    s = (s << 1) & 0xFFFF;
                }
                self.of = if cnt == 1 && self.cf as u32 == (s >> 15) {
                    0
                } else {
                    1
                };
                self.flag_szp16(s as u16);
            }
            5 => {
                /* SHR r/m8 */
                self.of = if cnt == 1 && (s & 0x8000) != 0 { 1 } else { 0 };
                for _ in 1..=cnt as u32 {
                    self.cf = (s & 1) as u8;
                    s = s >> 1;
                }
                self.flag_szp16(s as u16);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=cnt as u32 {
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

    pub fn op_grp2_8(&mut self, cnt: u8) -> u8 {
        let mut s: u16;
        let mut oldcf: u16;
        let mut msb: u16;

        s = self.oper1b as u16;
        let cnt = cnt & 0x1F;

        match self.reg {
            0 => {
                /* ROL r/m8 */
                for _ in 1..=cnt as u16 {
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = s << 1;
                    s = s | (self.cf as u16);
                }
                self.of = if cnt == 1 {
                    if ((s & 0x80) != 0) && (self.cf != 0) {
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
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | ((self.cf as u16) << 7);
                }
                if cnt == 1 {
                    self.of = ((s >> 7) ^ ((s >> 6) & 1)) as u8;
                }
            }
            2 => {
                /* RCL r/m8 */
                for _ in 1..=cnt as u16 {
                    oldcf = self.cf as u16;
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = s << 1;
                    s = s | oldcf;
                }
                if cnt == 1 {
                    self.of = (self.cf as u16 ^ ((s >> 7) & 1)) as u8;
                }
            }
            3 => {
                /* RCR r/m8 */
                for _ in 1..=cnt as u16 {
                    oldcf = self.cf as u16;
                    self.cf = (s & 1) as u8;
                    s = (s >> 1) | (oldcf << 7);
                }
                if cnt == 1 {
                    self.of = (((s >> 7) ^ ((s >> 6) & 1)) & 0xFF) as u8;
                }
            }
            4 | 6 => {
                /* SHL r/m8 */
                for _ in 1..=cnt as u16 {
                    self.cf = if (s & 0x80) != 0 { 1 } else { 0 };
                    s = (s << 1) & 0xFF;
                }
                self.of = if (cnt == 1) && ((self.cf as u16) == (s >> 7)) {
                    0
                } else {
                    1
                };
                self.flag_szp8(s as u8);
            }
            5 => {
                /* SHR r/m8 */
                self.of = if (cnt == 1) && ((s & 0x80) != 0) {
                    1
                } else {
                    0
                };
                for _ in 1..=cnt as u16 {
                    self.cf = (s & 1) as u8;
                    s = s >> 1;
                }
                self.flag_szp8(s as u8);
            }
            7 => {
                /* SAR r/m8 */
                for _ in 1..=cnt as u16 {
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

    pub(super) fn op_grp3_8(&mut self, databus: &mut DataBus) {
        unsafe {
            self.oper1 = Self::signext(self.oper1b) as u16;
            self.oper2 = Self::signext(self.oper2b) as u16;

            match self.reg {
                0 | 1 => {
                    /* TEST */
                    self.flag_log8(self.oper1b & databus.read_seg8(self.segregs[regcs], self.ip));
                    self.ip = self.ip.wrapping_add(1);
                }
                2 => {
                    /* NOT */
                    self.res8 = !self.oper1b;
                }
                3 => {
                    /* NEG */
                    self.res8 = (!self.oper1b).wrapping_add(1);
                    self.flag_sub8(0, self.oper1b);
                    self.cf = if self.res8 == 0 { 0 } else { 1 };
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
                    self.temp3 = ((self.temp1 as i32 * self.temp2 as i32) as u32) & 0xFFFF;
                    self.regs.wordregs[regax] = (self.temp3 & 0xFFFF) as u16;
                    if self.regs.byteregs[regah] != 0 {
                        self.cf = 1;
                        self.of = 1;
                    } else {
                        self.cf = 0;
                        self.of = 0;
                    }
                }
                6 => {
                    /* DIV */
                    self.op_div8(databus, self.regs.wordregs[regax], self.oper1b);
                }
                7 => {
                    /* IDIV */
                    self.op_idiv8(databus, self.regs.wordregs[regax], self.oper1b);
                }
                _ => {}
            }
        }
    }

    pub(super) fn op_idiv8(&mut self, databus: &mut DataBus, valdiv: u16, divisor: u8) {
        unsafe {
            let s1: u16;
            let s2: u16;
            let d1: u16;
            let d2: u16;
            let sign: bool;

            if divisor == 0 {
                self.intcall(databus, 0);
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
                self.intcall(databus, 0);
                return;
            }

            let d1 = if sign { (!d1 + 1) & 0xff } else { d1 };
            let d2 = if sign { (!d2 + 1) & 0xff } else { d2 };

            self.regs.byteregs[regah] = d2 as u8;
            self.regs.byteregs[regal] = d1 as u8;
        }
    }

    pub(super) fn op_div8(&mut self, databus: &mut DataBus, valdiv: u16, divisor: u8) {
        unsafe {
            if divisor == 0 {
                self.intcall(databus, 0);
                return;
            }

            if (valdiv / divisor as u16) > 0xFF {
                self.intcall(databus, 0);
                return;
            }

            self.regs.byteregs[regah] = (valdiv % divisor as u16) as u8;
            self.regs.byteregs[regal] = (valdiv / divisor as u16) as u8;
        }
    }

    pub(super) fn op_grp3_16(&mut self, databus: &mut DataBus) {
        unsafe {
            match self.reg {
                0 | 1 => {
                    /* test */
                    self.flag_log16(self.oper1 & databus.read_seg16(self.segregs[regcs], self.ip));
                    self.ip = self.ip.wrapping_add(2);
                }
                2 => {
                    /* not */
                    self.res16 = !self.oper1;
                }
                3 => {
                    /* neg */
                    self.res16 = (!self.oper1).wrapping_add(1);
                    self.flag_sub16(0, self.oper1);
                    self.cf = if self.res16 != 0 { 1 } else { 0 };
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
                    if self.regs.wordregs[regdx] != 0 {
                        self.cf = 1;
                        self.of = 1;
                    } else {
                        self.cf = 0;
                        self.of = 0;
                    }
                }
                6 => {
                    /* div */
                    self.op_div16(
                        databus,
                        (self.regs.wordregs[regdx] as u32) << 16 | self.regs.wordregs[regax] as u32,
                        self.oper1,
                    );
                }
                7 => {
                    /* idiv */
                    self.op_idiv16(
                        databus,
                        (self.regs.wordregs[regdx] as u32) << 16 | self.regs.wordregs[regax] as u32,
                        self.oper1,
                    );
                }
                _ => {}
            }
        }
    }

    pub(super) fn op_idiv16(&mut self, databus: &mut DataBus, valdiv: u32, divisor: u16) {
        unsafe {
            let mut d1: u32;
            let mut d2: u32;
            let mut s1: u32;
            let mut s2: u32;
            let sign: bool;

            if divisor == 0 {
                self.intcall(databus, 0);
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
                self.intcall(databus, 0);
                return;
            }

            if sign {
                d1 = (!d1.wrapping_add(1)) & 0xffff;
                d2 = (!d2.wrapping_add(1)) & 0xffff;
            }
            self.regs.wordregs[regax] = d1 as u16;
            self.regs.wordregs[regdx] = d2 as u16;
        }
    }

    pub(super) fn op_div16(&mut self, databus: &mut DataBus, valdiv: u32, divisor: u16) {
        unsafe {
            if divisor == 0 {
                self.intcall(databus, 0);
                return;
            }

            if (valdiv / divisor as u32) > 0xFFFF {
                self.intcall(databus, 0);
                return;
            }

            self.regs.wordregs[regdx] = (valdiv % divisor as u32) as u16;
            self.regs.wordregs[regax] = (valdiv / divisor as u32) as u16;
        }
    }

    pub(super) fn op_grp5(&mut self, databus: &mut DataBus) {
        match self.reg {
            0 => {
                /* inc ev */
                self.oper2 = 1;
                self.tempcf = self.cf;
                self.op_add16();
                self.cf = self.tempcf;
                self.writerm16(databus, self.rm, self.res16);
            }
            1 => {
                /* dec ev */
                self.oper2 = 1;
                self.tempcf = self.cf;
                self.op_sub16();
                self.cf = self.tempcf;
                self.writerm16(databus, self.rm, self.res16);
            }
            2 => {
                /* call ev */
                self.push(databus, self.ip);
                self.ip = self.oper1;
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
            }
            4 => {
                /* jmp ev */
                self.ip = self.oper1;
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
            }
            6 => {
                /* push ev */
                self.push(databus, self.oper1);
            }
            _ => {}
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

    pub(super) fn perse_flags_word(&mut self, y: u16) {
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
    pub(super) fn segreg(&self, regid: u8) -> u16 {
        self.segregs[regid as usize]
    }

    #[inline]
    pub(super) fn set_segreg(&mut self, regid: u8, writeval: u16) {
        self.segregs[regid as usize] = writeval
    }

    #[inline]
    pub(super) fn signext32(value: i16) -> i32 {
        value as i32
    }
}

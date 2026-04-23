#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::{i8237, i8259};
use crate::ports::ports_cbRegister;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::types::{
    CPU_t, FILE, ReadB, SEEK_END, SEEK_SET, WriteB, fclose, fopen, fread, fseek, ftell, memset,
};

use core::cmp::min;
use core::ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_ushort, c_void};
use core::mem::size_of;
use core::ptr::null_mut;

pub const FDC_ST0_NR: c_uchar = 8;
pub const FDC_ST0_UC: c_uchar = 16;
pub const FDC_ST0_INT_NORMAL: c_uchar = 0;
pub const FDC_ST0_SE: c_uchar = 32;
pub const FDC_ST0_INT_ABNORMAL: c_uchar = 64;
pub const FDC_ST0_INT_INVALID: c_uchar = 128;
pub const FDC_FIFO_LEN: c_uint = 1024;
pub const FDC_CMD_SEEK: c_uchar = 15;
pub const FDC_CMD_RECALIBRATE: c_uchar = 7;
pub const FDC_CMD_READ_DATA: c_uchar = 6;
pub const FDC_CMD_READ_TRACK: c_uchar = 2;
pub const FDC_CMD_SPECIFY: c_uchar = 3;
pub const FDC_CMD_SENSE_DRIVE_STATUS: c_uchar = 4;
pub const FDC_CMD_WRITE_DATA: c_uchar = 5;
pub const FDC_CMD_SENSE_INTERRUPT: c_uchar = 8;
pub const FDC_CMD_WRITE_DELETED_DATA: c_uchar = 9;
pub const FDC_CMD_READ_ID: c_uchar = 10;
pub const FDC_CMD_READ_DELETED_DATA: c_uchar = 12;
pub const FDC_CMD_FORMAT_TRACK: c_uchar = 13;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct FDCPOS_t {
    pub track: c_uint,
    pub head: c_uint,
    pub sect: c_uint,
    pub wanttrack: c_uint,
    pub seeking: c_uchar,
    pub reading: c_uchar,
    pub transferring: c_uchar,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct FDCDISK_t {
    pub inserted: c_uchar,
    pub dfile: *mut FILE,
    pub size: c_uint,
    pub sectors: c_uint,
    pub tracks: c_uint,
    pub sides: c_uint,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct FDC_t {
    pub cpu: *mut CPU_t,
    pub i8259: *mut i8259::I8259_t,
    pub i8237: *mut i8237::I8237_t,
    pub irq: c_uchar,
    pub dma: c_uchar,
    pub reg: [c_uchar; 8usize],
    pub cmd: [c_uchar; 9usize],
    pub cmd_pos: c_uchar,
    pub last_cmd: c_uchar,
    pub drivenum: c_uchar,
    pub motoron: [c_uchar; 4usize],
    pub datatosend: c_uchar,
    pub fifo: [c_uchar; 1024usize],
    pub fifopos: c_ushort,
    pub fifolen: c_ushort,
    pub st: [c_uchar; 4usize],
    pub usedma: c_uchar,
    pub busy: c_uchar,
    pub timerseek: c_uint,
    pub timerread: c_uint,
    pub position: [FDCPOS_t; 4usize],
    pub disk: [FDCDISK_t; 4usize],
    pub sectbuf: [c_uchar; 512usize],
    pub sectpos: c_ushort,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fdc_cmd(fdc: *mut FDC_t, value: c_uchar) {
    let fdc_cmd_len: [c_uchar; 16] = [0, 0, 9, 3, 2, 9, 9, 2, 1, 9, 2, 0, 9, 6, 0, 3];
    unsafe {
        if (*fdc).busy != 0 {
            return;
        }

        if (*fdc).cmd_pos < 9 {
            (*fdc).cmd[(*fdc).cmd_pos as usize] = value;
            (*fdc).cmd_pos += 1;
        }
        let idx = ((*fdc).cmd[0] & 0x0F) as usize;
        if (*fdc).cmd_pos < fdc_cmd_len[idx] {
            return;
        }

        fdc_fifoclear(fdc);
        (*fdc).busy = 0;
        (*fdc).last_cmd = value & 0x0F;
        let idx = min((*fdc).drivenum as usize, (*fdc).disk.len() - 1);
        let v = if (*fdc).disk[idx].inserted != 0 {
            0x00
        } else {
            0x08
        };
        (*fdc).st[0] = FDC_ST0_INT_NORMAL
            | v
            | (((*fdc).position[idx].head << 2) as c_uchar)
            | (*fdc).drivenum;

        match (*fdc).cmd[0] & 0x0F {
            FDC_CMD_READ_TRACK => {}
            FDC_CMD_SPECIFY => {
                (*fdc).usedma = (*fdc).cmd[2] & 1;
            }
            FDC_CMD_SENSE_DRIVE_STATUS => {}
            FDC_CMD_WRITE_DATA => {}
            FDC_CMD_READ_DATA => {
                let drv = ((*fdc).cmd[1] & 3) as usize;
                (*fdc).position[drv].wanttrack = (*fdc).cmd[2] as c_uint;
                (*fdc).position[drv].head = (*fdc).cmd[3] as c_uint;
                (*fdc).position[drv].sect = (*fdc).cmd[4] as c_uint;
                (*fdc).position[drv].seeking = 1;
                (*fdc).position[drv].reading = 0; //read flag gets set after we seek to correct track (see fdc_move function)
                (*fdc).position[drv].transferring = 0;
                (*fdc).busy = 1;
            }
            FDC_CMD_RECALIBRATE => {
                let drv = ((*fdc).cmd[1] & 3) as usize;
                (*fdc).position[drv].wanttrack = 0;
                (*fdc).position[drv].seeking = 1;
                (*fdc).busy = 1;
            }
            FDC_CMD_SENSE_INTERRUPT => {
                fdc_fifoadd(fdc, (*fdc).st[0]);
                fdc_fifoadd(fdc, (*fdc).position[idx].track as c_uchar);
            }
            FDC_CMD_WRITE_DELETED_DATA => {}
            FDC_CMD_READ_ID => {}
            FDC_CMD_READ_DELETED_DATA => {}
            FDC_CMD_FORMAT_TRACK => {}
            FDC_CMD_SEEK => {
                let drv = ((*fdc).cmd[1] & 3) as usize;
                (*fdc).position[drv].head = (((*fdc).cmd[1] >> 2) & 1) as c_uint;
                (*fdc).position[drv].wanttrack = (*fdc).cmd[2] as c_uint;
                (*fdc).position[drv].seeking = 1;
                (*fdc).busy = 1;
            }
            _ => {
                //invalid command
                (*fdc).st[0] = FDC_ST0_INT_INVALID;
                fdc_fifoadd(fdc, (*fdc).st[0]);
            }
        }

        (*fdc).cmd_pos = 0;
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fdc_move(fdc: *mut FDC_t) {
    unsafe {
        for drv in 0usize..4 {
            if (*fdc).position[drv].seeking != 0 {
                if (*fdc).position[drv].track < (*fdc).position[drv].wanttrack {
                    (*fdc).position[drv].track += 1;
                } else if (*fdc).position[drv].track > (*fdc).position[drv].wanttrack {
                    (*fdc).position[drv].track -= 1;
                } else {
                    //got to requested track
                    (*fdc).position[drv].seeking = 0;
                    match (*fdc).cmd[0] & 0x0F {
                        FDC_CMD_READ_DATA => {
                            (*fdc).position[drv].seeking = 0;
                            (*fdc).position[drv].reading = 1;
                            (*fdc).position[drv].transferring = 0;
                        }
                        FDC_CMD_RECALIBRATE | FDC_CMD_SEEK => {
                            (*fdc).busy = 0;
                            (*fdc).st[0] = FDC_ST0_INT_NORMAL
                                | FDC_ST0_SE
                                | ((*fdc).position[drv].head << 2) as c_uchar
                                | drv as c_uchar;
                            i8259::i8259_doirq((*fdc).i8259, (*fdc).irq);
                        }
                        _ => {}
                    }
                    break; //Don't allow more than one IRQ to be triggered by seeks at a time
                }

                if ((*fdc).position[drv].track >= (*fdc).disk[drv].tracks)
                    || ((*fdc).disk[drv].inserted == 0)
                {
                    (*fdc).position[drv].seeking = 0;
                    (*fdc).busy = 0;
                    (*fdc).st[0] = FDC_ST0_INT_ABNORMAL
                        | FDC_ST0_UC
                        | ((*fdc).position[drv].head << 2) as c_uchar
                        | drv as c_uchar;
                    i8259::i8259_doirq((*fdc).i8259, (*fdc).irq);
                    break; //Don't allow more than one IRQ to be triggered by seeks at a time
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fdc_transfersector(fdc: *mut FDC_t) {
    unsafe {
        for drv in 0usize..4 {
            let tracksize = (*fdc).disk[drv].sectors * 512;
            if (*fdc).position[drv].transferring != 0 {
                if (*fdc).sectpos < 512 {
                    if (*fdc).usedma != 0 {
                        i8237::i8237_write(
                            (*fdc).i8237,
                            (*fdc).dma,
                            (*fdc).sectbuf[(*fdc).sectpos as usize],
                        );
                        (*fdc).sectpos += 1;
                    } else {
                        if (*fdc).fifopos == (*fdc).fifolen {
                            fdc_fifoclear(fdc);
                            fdc_fifoadd(fdc, (*fdc).sectbuf[(*fdc).sectpos as usize]);
                            (*fdc).sectpos += 1;
                            i8259::i8259_doirq((*fdc).i8259, (*fdc).irq);
                        }
                    }
                } else if (*fdc).sectpos == 512 {
                    let _ = ftell((*fdc).disk[drv].dfile);

                    (*fdc).position[drv].transferring = 0;
                    (*fdc).position[drv].reading = 0;
                    (*fdc).busy = 0;
                    (*fdc).st[0] = FDC_ST0_INT_NORMAL
                        | FDC_ST0_SE
                        | (((*fdc).position[drv].head << 2) as c_uchar)
                        | drv as c_uchar;
                    (*fdc).st[1] = 0;
                    (*fdc).st[2] = 0;
                    fdc_fifoclear(fdc);
                    fdc_fifoadd(fdc, (*fdc).st[0]);
                    fdc_fifoadd(fdc, (*fdc).st[1]);
                    fdc_fifoadd(fdc, (*fdc).st[2]);
                    fdc_fifoadd(fdc, (*fdc).position[drv].track as c_uchar);
                    fdc_fifoadd(fdc, (*fdc).position[drv].head as c_uchar);
                    fdc_fifoadd(fdc, (*fdc).position[drv].sect as c_uchar);
                    fdc_fifoadd(fdc, 2);
                    i8259::i8259_doirq((*fdc).i8259, (*fdc).irq);
                    break;
                }
            } else if (*fdc).position[drv].reading != 0 {
                let lba = ((*fdc).position[drv].track * tracksize * 2)
                    + ((*fdc).position[drv].head * tracksize)
                    + (((*fdc).position[drv].sect - 1) * 512);
                fseek((*fdc).disk[drv].dfile, lba as c_long, SEEK_SET);
                let ptr = (*fdc).sectbuf.as_mut_ptr() as *mut c_void;
                fread(ptr, 1, 512, (*fdc).disk[drv].dfile);
                (*fdc).position[drv].transferring = 1;
                (*fdc).sectpos = 0;
                fdc_fifoclear(fdc);
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fdc_read(fdc: *mut FDC_t, addr: c_uint) -> c_uchar {
    unsafe {
        match addr & 7 {
            4 => {
                //main status register
                let mut ret = if (*fdc).busy != 0 {
                    0x10
                } else if ((*fdc).fifolen - (*fdc).fifopos) > 1 {
                    0xD0
                } else {
                    0x80
                };
                ret |= if (*fdc).usedma != 0 { 0x00 } else { 0x20 };
                for drv in 0usize..4 {
                    if (*fdc).position[drv].seeking != 0 {
                        ret |= 1 << drv;
                    }
                }
                ret
            }
            5 => fdc_fiforead(fdc), //data register
            _ => 0xFF,
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn fdc_write(fdc: *mut FDC_t, addr: c_uint, value: c_uchar) {
    unsafe {
        let addr = addr as usize & 7;

        match addr {
            2 => {
                //Digital output register
                (*fdc).drivenum = value & 0x03;
                (*fdc).st[0] = ((*fdc).st[0] & 0xFC) | (*fdc).drivenum;
                (*fdc).st[3] = ((*fdc).st[0] & 0xFC) | (*fdc).drivenum;
                (*fdc).usedma = (value & 0x08) >> 3;
                (*fdc).motoron[0] = (value & 0x10) >> 4;
                (*fdc).motoron[1] = (value & 0x20) >> 5;
                (*fdc).motoron[2] = (value & 0x40) >> 6;
                (*fdc).motoron[3] = (value & 0x80) >> 7;

                if ((*fdc).reg[2] & 0x04) == 0 && (value & 0x04) != 0 {
                    fdc_reset(fdc);
                }
            }
            5 => fdc_cmd(fdc, value), //data register
            _ => {}
        }
        (*fdc).reg[addr] = value;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_fiforead(fdc: *mut FDC_t) -> c_uchar {
    unsafe {
        if (*fdc).fifopos >= (*fdc).fifolen {
            fdc_fifoclear(fdc);
            return 0x00;
        }
        let idx = min((*fdc).fifopos as usize, (*fdc).fifo.len() - 1);
        let v = (*fdc).fifo[idx];
        (*fdc).fifopos += 1;
        return v;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_fifoadd(fdc: *mut FDC_t, value: c_uchar) {
    unsafe {
        if (*fdc).fifolen >= FDC_FIFO_LEN as c_ushort {
            return;
        }

        (*fdc).fifo[(*fdc).fifolen as usize] = value;
        (*fdc).fifolen += 1;
        (*fdc).datatosend = 1;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_fifoclear(fdc: *mut FDC_t) {
    unsafe {
        (*fdc).fifolen = 0;
        (*fdc).fifopos = 0;
        (*fdc).datatosend = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_reset(fdc: *mut FDC_t) {
    unsafe {
        i8259::i8259_doirq((*fdc).i8259, (*fdc).irq);

        fdc_fifoclear(fdc);
        (*fdc).cmd_pos = 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_insert(fdc: *mut FDC_t, num: c_uchar, dfile: *mut c_char) -> c_int {
    unsafe {
        if num > 1 {
            return -1;
        }

        (*fdc).disk[num as usize].inserted = 0;

        if !(*fdc).disk[num as usize].dfile.is_null() {
            fclose((*fdc).disk[num as usize].dfile);
        }

        (*fdc).disk[num as usize].dfile = fopen(dfile, b"rb\0".as_ptr() as *const c_char);
        if (*fdc).disk[num as usize].dfile.is_null() {
            return -1;
        }

        fseek((*fdc).disk[num as usize].dfile, 0, SEEK_END);
        (*fdc).disk[num as usize].size = ftell((*fdc).disk[num as usize].dfile) as c_uint;
        fseek((*fdc).disk[num as usize].dfile, 0, SEEK_SET);

        (*fdc).disk[num as usize].tracks = 80;
        (*fdc).disk[num as usize].sectors = 18;
        (*fdc).disk[num as usize].sides = 2;
        if (*fdc).disk[num as usize].size <= 1228800 {
            (*fdc).disk[num as usize].sectors = 15;
        }
        if (*fdc).disk[num as usize].size <= 737280 {
            (*fdc).disk[num as usize].sectors = 9;
        }
        if (*fdc).disk[num as usize].size <= 368640 {
            (*fdc).disk[num as usize].tracks = 40;
            (*fdc).disk[num as usize].sectors = 9;
        }
        if (*fdc).disk[num as usize].size <= 184320 {
            (*fdc).disk[num as usize].tracks = 40;
            (*fdc).disk[num as usize].sectors = 9;
            (*fdc).disk[num as usize].sides = 1;
        }
        if (*fdc).disk[num as usize].size <= 163840 {
            (*fdc).disk[num as usize].tracks = 40;
            (*fdc).disk[num as usize].sectors = 8;
            (*fdc).disk[num as usize].sides = 1;
        }

        (*fdc).disk[num as usize].inserted = 1;

        return 0;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fdc_init(
    fdc: *mut FDC_t,
    cpu: *mut CPU_t,
    i8259: *mut i8259::I8259_t,
    i8237: *mut i8237::I8237_t,
) -> c_int {
    unsafe {
        memset(fdc as *mut c_void, 0, size_of::<FDC_t>());

        (*fdc).st[0] = FDC_ST0_NR;

        (*fdc).cpu = cpu;
        (*fdc).i8259 = i8259;
        (*fdc).i8237 = i8237;
        (*fdc).irq = 6;
        (*fdc).dma = 2;

        (*fdc).timerseek = timing_addTimer(
            fdc_move as *mut c_void,
            fdc as *mut c_void,
            50.0,
            TIMING_ENABLED,
        );
        (*fdc).timerread = timing_addTimer(
            fdc_transfersector as *mut c_void,
            fdc as *mut c_void,
            500000.0 / 8.0,
            TIMING_ENABLED,
        );
        ports_cbRegister(
            0x3F0,
            8,
            fdc_read as *mut ReadB,
            null_mut(),
            fdc_write as *mut WriteB,
            null_mut(),
            fdc as *mut c_void,
        );

        return 0;
    }
}

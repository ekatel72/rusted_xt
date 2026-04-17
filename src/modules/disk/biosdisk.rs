#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(rust_2024_compatibility)]

use crate::types::{
    CPU_t, CpuRegIntCb, FILE, SEEK_END, SEEK_SET, cpu_read, cpu_registerIntCallback, cpu_write,
    fclose, fopen, fread, fseek, ftell, fwrite, regah, regal, regbl, regbx, regch, regcl, regcs,
    regdh, regdl, reges,
};
use core::cmp::min;
use core::ffi::{c_char, c_long, c_uchar, c_uint, c_ushort, c_void};
use core::ptr::null_mut;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct DISK_t {
    pub diskfile: *mut FILE,
    pub filesize: u32,
    pub cyls: u16,
    pub sects: u16,
    pub heads: u16,
    pub inserted: u8,
    pub filename: *mut c_char,
}

#[unsafe(no_mangle)]
pub static mut bootdrive: c_uchar = 0xFF;

#[unsafe(no_mangle)]
pub static mut biosdisk: [DISK_t; 4usize] = [DISK_t {
    diskfile: null_mut(),
    filesize: 0,
    cyls: 0,
    sects: 0,
    heads: 0,
    inserted: 0,
    filename: null_mut(),
}; 4];

#[unsafe(no_mangle)]
pub static mut biosdisk_sectbuf: [c_uchar; 512] = [0; 512];

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_insert(
    cpu: *mut CPU_t,
    drivenum: c_uchar,
    filename: *mut c_char,
) -> c_uchar {
    unsafe {
        let drivenum = min(drivenum as usize, biosdisk.len() - 1);
        if biosdisk[drivenum].inserted != 0 {
            fclose(biosdisk[drivenum].diskfile);
        }
        biosdisk[drivenum].inserted = 1;
        biosdisk[drivenum].diskfile = fopen(filename, "r+b\0".as_ptr());
        if biosdisk[drivenum].diskfile == null_mut() {
            biosdisk[drivenum].inserted = 0;
            return 1;
        }
        fseek(biosdisk[drivenum].diskfile, 0, SEEK_END);
        biosdisk[drivenum].filesize = ftell(biosdisk[drivenum].diskfile) as c_uint;
        fseek(biosdisk[drivenum].diskfile, 0, SEEK_SET);
        if drivenum >= 2 {
            //it's a hard disk image
            biosdisk[drivenum].sects = 63;
            biosdisk[drivenum].heads = 16;
            biosdisk[drivenum].cyls = biosdisk[drivenum].filesize as c_ushort
                / (biosdisk[drivenum].sects * biosdisk[drivenum].heads * 512);
            cpu_write(cpu, 0x475, biosdisk_gethdcount());
        } else {
            //it's a floppy image
            biosdisk[drivenum].cyls = 80;
            biosdisk[drivenum].sects = 18;
            biosdisk[drivenum].heads = 2;
            if biosdisk[drivenum].filesize <= 1228800 {
                biosdisk[drivenum].sects = 15
            };
            if biosdisk[drivenum].filesize <= 737280 {
                biosdisk[drivenum].sects = 9
            };
            if biosdisk[drivenum].filesize <= 368640 {
                biosdisk[drivenum].cyls = 40;
                biosdisk[drivenum].sects = 9;
            }
            if biosdisk[drivenum].filesize <= 163840 {
                biosdisk[drivenum].cyls = 40;
                biosdisk[drivenum].sects = 8;
                biosdisk[drivenum].heads = 1;
            }
        }
        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_eject(cpu: *mut CPU_t, drivenum: c_uchar) {
    unsafe {
        let drivenum = min(drivenum as usize, biosdisk.len() - 1);
        biosdisk[drivenum].inserted = 0;
        if drivenum >= 2 {
            cpu_write(cpu, 0x475, biosdisk_gethdcount());
        }
        if biosdisk[drivenum].diskfile != null_mut() {
            fclose(biosdisk[drivenum].diskfile);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_read(
    cpu: *mut CPU_t,
    drivenum: c_uchar,
    dstseg: c_ushort,
    dstoff: c_ushort,
    cyl: c_ushort,
    sect: c_ushort,
    head: c_ushort,
    sectcount: c_ushort,
) {
    unsafe {
        let drivenum = min(drivenum as usize, biosdisk.len() - 1);
        let mut memdest: c_uint;
        let lba: c_uint;
        let fileoffset: c_uint;
        let mut cursect: c_uint;
        let mut sectoffset: c_uint;

        if sect == 0 || biosdisk[drivenum].inserted == 0 {
            return;
        }

        lba = ((cyl as c_uint) * (biosdisk[drivenum].heads as c_uint) + (head as c_uint))
            * (biosdisk[drivenum].sects as c_uint)
            + (sect as c_uint)
            - 1;
        fileoffset = lba * 512;

        if fileoffset > biosdisk[drivenum].filesize {
            return;
        }

        fseek(biosdisk[drivenum].diskfile, fileoffset as c_long, SEEK_SET);

        memdest = ((dstseg as c_uint) << 4) + (dstoff as c_uint);

        cursect = 0;
        let ptr = biosdisk_sectbuf.as_mut_ptr();
        while cursect < sectcount as c_uint {
            if fread(ptr as *mut c_void, 1, 512, biosdisk[drivenum].diskfile) < 512 {
                break;
            }

            sectoffset = 0;
            while sectoffset < 512 {
                cpu_write(cpu, memdest, biosdisk_sectbuf[sectoffset as usize]);
                memdest += 1;
                sectoffset += 1;
            }

            cursect += 1;
        }

        (*cpu).regs.byteregs[1] = cursect as c_uchar; // regal = 1
        (*cpu).cf = 0;
        (*cpu).regs.byteregs[0] = 0; // regah = 0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_write(
    cpu: *mut CPU_t,
    drivenum: c_uchar,
    dstseg: c_ushort,
    dstoff: c_ushort,
    cyl: c_ushort,
    sect: c_ushort,
    head: c_ushort,
    sectcount: c_ushort,
) {
    unsafe {
        let drivenum = min(drivenum as usize, biosdisk.len() - 1);
        let mut memdest: c_uint;
        let lba: c_uint;
        let fileoffset: c_uint;
        let mut cursect: c_uint;
        let mut sectoffset: c_uint;

        if sect == 0 || biosdisk[drivenum].inserted == 0 {
            return;
        }

        lba = ((cyl as c_uint) * (biosdisk[drivenum].heads as c_uint) + (head as c_uint))
            * (biosdisk[drivenum].sects as c_uint)
            + (sect as c_uint)
            - 1;
        fileoffset = lba * 512;

        if fileoffset > biosdisk[drivenum].filesize {
            return;
        }

        fseek(biosdisk[drivenum].diskfile, fileoffset as c_long, SEEK_SET);

        memdest = ((dstseg as c_uint) << 4) + (dstoff as c_uint);

        cursect = 0;
        while cursect < sectcount as c_uint {
            sectoffset = 0;
            while sectoffset < 512 {
                biosdisk_sectbuf[sectoffset as usize] = cpu_read(cpu, memdest);
                memdest += 1;
                sectoffset += 1;
            }

            fwrite(
                biosdisk_sectbuf.as_ptr() as *const c_void,
                1,
                512,
                biosdisk[drivenum].diskfile,
            );
            cursect += 1;
        }

        (*cpu).regs.byteregs[1] = sectcount as c_uchar; // regal = 1
        (*cpu).cf = 0;
        (*cpu).regs.byteregs[0] = 0; // regah = 0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_int13h(cpu: *mut CPU_t, intnum: c_uchar) {
    unsafe {
        static mut lastah: c_uchar = 0;
        static mut lastcf: c_uchar = 0;
        let mut curdisk: c_uchar;

        if intnum != 0x13 {
            return;
        }

        curdisk = (*cpu).regs.byteregs[regdl];
        if (curdisk & 0x80) != 0 {
            curdisk = curdisk - 126;
        }
        if curdisk > 3 {
            (*cpu).cf = 1;
            (*cpu).regs.byteregs[regah] = 1;
            return;
        }

        match (*cpu).regs.byteregs[regah] {
            0 => {
                //reset disk system
                (*cpu).regs.byteregs[regah] = 0;
                (*cpu).cf = 0; //useless function in an emulator. say success and return.
            }
            1 => {
                //return last status
                (*cpu).regs.byteregs[regah] = lastah;
                (*cpu).cf = lastcf;
                return;
            }
            2 => {
                //read sector(s) into memory
                if biosdisk[curdisk as usize].inserted != 0 {
                    let cyl = ((*cpu).regs.byteregs[regch] as c_ushort)
                        + (((*cpu).regs.byteregs[regcl] as c_ushort) / 64) * 256;

                    let sect = ((*cpu).regs.byteregs[regcl] as c_ushort) & 63;

                    let head = (*cpu).regs.byteregs[regdh] as c_ushort;

                    let sectcount = (*cpu).regs.byteregs[regal] as c_ushort;

                    biosdisk_read(
                        cpu,
                        curdisk,
                        (*cpu).segregs[reges],
                        (*cpu).regs.wordregs[regbx],
                        cyl,
                        sect,
                        head,
                        sectcount,
                    );
                    (*cpu).cf = 0;
                    (*cpu).regs.byteregs[regah] = 0;
                } else {
                    (*cpu).cf = 1;
                    (*cpu).regs.byteregs[regah] = 1;
                }
            }
            3 => {
                //write sector(s) from memory
                if biosdisk[curdisk as usize].inserted != 0 {
                    let cyl = ((*cpu).regs.byteregs[regch] as c_ushort)
                        + (((*cpu).regs.byteregs[regcl] as c_ushort) / 64) * 256;

                    let sect = ((*cpu).regs.byteregs[regcl] as c_ushort) & 63;

                    let head = (*cpu).regs.byteregs[regdh] as c_ushort;

                    let sectcount = (*cpu).regs.byteregs[regal] as c_ushort;

                    biosdisk_write(
                        cpu,
                        curdisk,
                        (*cpu).segregs[reges],
                        (*cpu).regs.wordregs[regbx],
                        cyl,
                        sect,
                        head,
                        sectcount,
                    );
                    (*cpu).cf = 0;
                    (*cpu).regs.byteregs[regah] = 0;
                } else {
                    (*cpu).cf = 1;
                    (*cpu).regs.byteregs[regah] = 1;
                }
            }
            4 | 5 => {
                //format track
                (*cpu).cf = 0;
                (*cpu).regs.byteregs[regah] = 0;
            }
            8 => {
                //get drive parameters
                if biosdisk[curdisk as usize].inserted != 0 {
                    (*cpu).cf = 0;
                    (*cpu).regs.byteregs[regah] = 0;
                    (*cpu).regs.byteregs[regch] = (biosdisk[curdisk as usize].cyls - 1) as c_uchar;
                    (*cpu).regs.byteregs[regcl] =
                        (biosdisk[curdisk as usize].sects & 63) as c_uchar;
                    (*cpu).regs.byteregs[regcl] = (*cpu).regs.byteregs[2] as c_uchar
                        + ((biosdisk[curdisk as usize].cyls / 256) * 64) as c_uchar;
                    (*cpu).regs.byteregs[regdh] = (biosdisk[curdisk as usize].heads - 1) as c_uchar;
                    if curdisk < 2 {
                        (*cpu).regs.byteregs[regbl] = 4;
                        (*cpu).regs.byteregs[regdl] = 2;
                    } else {
                        (*cpu).regs.byteregs[regdl] = biosdisk_gethdcount();
                    }
                } else {
                    (*cpu).cf = 1;
                    (*cpu).regs.byteregs[regah] = 0xAA;
                }
            }
            _ => {
                (*cpu).cf = 1;
            }
        }

        lastah = (*cpu).regs.byteregs[regah];
        lastcf = (*cpu).cf;

        if ((*cpu).regs.byteregs[regdl] & 0x80) != 0 {
            cpu_write(cpu, 0x474, (*cpu).regs.byteregs[regah]);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_int19h(cpu: *mut CPU_t, intnum: c_uchar) {
    unsafe {
        if intnum != 0x19 {
            return;
        }

        cpu_write(cpu, 0x475, biosdisk_gethdcount());

        //put "STI" and then "JMP -1" code at bootloader location in case nothing gets read from disk
        cpu_write(cpu, 0x07C00, 0xFB);
        cpu_write(cpu, 0x07C01, 0xEB);
        cpu_write(cpu, 0x07C02, 0xFE);

        (*cpu).regs.byteregs[regdl] = bootdrive;
        let drive_num = if ((*cpu).regs.byteregs[regdl] & 0x80) != 0 {
            (*cpu).regs.byteregs[regdl] - 126
        } else {
            (*cpu).regs.byteregs[regdl]
        };
        biosdisk_read(cpu, drive_num, 0x0000, 0x7C00, 0, 1, 0, 1);
        (*cpu).segregs[regcs] = 0x0000;
        (*cpu).ip = 0x7C00;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_gethdcount() -> c_uchar {
    unsafe {
        let mut ret = 0;
        for i in 2..4 {
            if biosdisk[i].inserted != 0 {
                ret += 1
            }
        }
        return ret;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn biosdisk_init(cpu: *mut CPU_t) {
    unsafe {
        cpu_registerIntCallback(cpu, 0x13, biosdisk_int13h as *mut CpuRegIntCb);
        cpu_registerIntCallback(cpu, 0x19, biosdisk_int19h as *mut CpuRegIntCb);
    }
}

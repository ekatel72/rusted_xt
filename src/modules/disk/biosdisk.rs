use crate::cpu::types::{
    CPU_t, regah, regal, regbl, regbx, regch, regcl, regcs, regdh, regdl, reges,
};
use anyhow::{Result, bail};
use clap::ValueEnum;
use std::fs;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};

pub const NUM_DISKS: usize = 4;
pub const SECTOR_SIZE: u16 = 512;
pub const HDD_SECTORS: u16 = 63;
pub const HDD_HEADS: u16 = 16;

#[repr(u8)]
#[derive(Debug, Clone, Copy, ValueEnum)]
#[clap(rename_all = "lowercase")]
pub enum BootDrive {
    Fd0 = 0x00,
    Fd1 = 0x01,
    Hd0 = 0x80,
    Hd1 = 0x81,
}

#[derive(Debug)]
pub struct DISK_t {
    diskfile: Cursor<Vec<u8>>,
    filesize: usize,
    cyls: u16,
    sects: u16,
    heads: u16,
    inserted: bool,
    is_hdd: bool,
}

pub struct BiosDisk {
    bootdrive: BootDrive,
    disks: Vec<DISK_t>,
    lastah: u8,
    lastcf: u8,
}

impl BiosDisk {
    pub fn new() -> BiosDisk {
        let mut ds: Vec<DISK_t> = Vec::new();
        for _ in 0..NUM_DISKS {
            ds.push(DISK_t {
                diskfile: Cursor::new(Vec::new()),
                filesize: 0,
                cyls: 0,
                sects: 0,
                heads: 0,
                inserted: false,
                is_hdd: false,
            });
        }
        BiosDisk {
            bootdrive: BootDrive::Hd0,
            disks: ds,
            lastah: 0,
            lastcf: 0,
        }
    }

    pub fn insert(&mut self, drivenum: usize, filename: &str) -> Result<Option<(u32, u8)>> {
        let disk = self.disks.get_mut(drivenum).unwrap();
        let mut hd_count_params: Option<(u32, u8)> = None;
        let res = fs::read(filename);
        if res.is_err() {
            disk.inserted = false;
            bail!("fs::read() failed file:{}", filename);
        }
        let bs = res.unwrap();
        disk.inserted = true;
        disk.is_hdd = false;
        disk.filesize = bs.len();
        disk.diskfile = Cursor::new(bs);

        if drivenum >= 2 {
            //it's a hard disk image
            disk.is_hdd = true;
            disk.sects = HDD_SECTORS;
            disk.heads = HDD_HEADS;

            disk.cyls = (disk.filesize as u32
                / (HDD_SECTORS as u32 * HDD_HEADS as u32 * SECTOR_SIZE as u32))
                as u16;
            let cnt = self.gethdcount();
            hd_count_params = Some((0x475, cnt));
        } else {
            //it's a floppy image
            disk.cyls = 80;
            disk.sects = 18;
            disk.heads = 2;
            match disk.filesize {
                ..=163840 => {
                    disk.cyls = 40;
                    disk.sects = 8;
                    disk.heads = 1;
                }
                163841..=368640 => {
                    disk.cyls = 40;
                    disk.sects = 9;
                }
                368641..=737280 => disk.sects = 9,
                737281..=1228800 => disk.sects = 15,
                _ => {}
            }
        }
        Ok(hd_count_params)
    }

    pub fn set_boot(&mut self, drive: BootDrive) {
        self.bootdrive = drive;
    }

    pub fn int13h(&mut self, cpu: *mut CPU_t, intnum: u8) {
        unsafe {
            if intnum != 0x13 {
                return;
            }
            let mut curdisk: u8;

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
                    (*cpu).regs.byteregs[regah] = self.lastah;
                    (*cpu).cf = self.lastcf;
                    return;
                }
                2 => {
                    //read sector(s) into memory
                    let inserted = self.disks[curdisk as usize].inserted;
                    if inserted {
                        let cyl = ((*cpu).regs.byteregs[regch] as u16)
                            + (((*cpu).regs.byteregs[regcl] as u16) / 64) * 256;

                        let sect = ((*cpu).regs.byteregs[regcl] as u16) & 63;
                        let head = (*cpu).regs.byteregs[regdh] as u16;
                        let sectcount = (*cpu).regs.byteregs[regal] as u16;

                        self.read(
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
                    let inserted = self.disks[curdisk as usize].inserted;
                    if inserted {
                        let cyl = ((*cpu).regs.byteregs[regch] as u16)
                            + (((*cpu).regs.byteregs[regcl] as u16) / 64) * 256;

                        let sect = ((*cpu).regs.byteregs[regcl] as u16) & 63;

                        let head = (*cpu).regs.byteregs[regdh] as u16;

                        let sectcount = (*cpu).regs.byteregs[regal] as u16;

                        self.write(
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
                    let disk = self.disks.get(curdisk as usize).unwrap();
                    if disk.inserted {
                        (*cpu).cf = 0;
                        (*cpu).regs.byteregs[regah] = 0;
                        (*cpu).regs.byteregs[regch] = (disk.cyls - 1) as u8;
                        (*cpu).regs.byteregs[regcl] = (disk.sects & 63) as u8;
                        (*cpu).regs.byteregs[regcl] =
                            (*cpu).regs.byteregs[2] as u8 + ((disk.cyls / 256) * 64) as u8;
                        (*cpu).regs.byteregs[regdh] = (disk.heads - 1) as u8;
                        if curdisk < 2 {
                            (*cpu).regs.byteregs[regbl] = 4;
                            (*cpu).regs.byteregs[regdl] = 2;
                        } else {
                            (*cpu).regs.byteregs[regdl] = self.gethdcount();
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

            self.lastah = (*cpu).regs.byteregs[regah];
            self.lastcf = (*cpu).cf;

            if ((*cpu).regs.byteregs[regdl] & 0x80) != 0 {
                (*cpu).memmap.write(0x474, (*cpu).regs.byteregs[regah]);
            }
        }
    }

    pub fn int19h(&mut self, cpu: *mut CPU_t, intnum: u8) {
        unsafe {
            if intnum != 0x19 {
                return;
            }
            let cnt = self.gethdcount();
            (*cpu).memmap.write(0x475, cnt);

            //put "STI" and then "JMP -1" code at bootloader location in case nothing gets read from disk
            (*cpu).memmap.write(0x07C00, 0xFB);
            (*cpu).memmap.write(0x07C01, 0xEB);
            (*cpu).memmap.write(0x07C02, 0xFE);
            (*cpu).regs.byteregs[regdl] = self.bootdrive.clone() as u8;
            let drive_num = if ((*cpu).regs.byteregs[regdl] & 0x80) != 0 {
                (*cpu).regs.byteregs[regdl] - 126
            } else {
                (*cpu).regs.byteregs[regdl]
            };
            self.read(cpu, drive_num, 0x0000, 0x7C00, 0, 1, 0, 1);
            (*cpu).segregs[regcs] = 0x0000;
            (*cpu).ip = 0x7C00;
        }
    }

    fn read(
        &mut self,
        cpu: *mut CPU_t,
        drivenum: u8,
        dstseg: u16,
        dstoff: u16,
        cyl: u16,
        sect: u16,
        head: u16,
        sectcount: u16,
    ) {
        unsafe {
            let disk = self.disks.get_mut(drivenum as usize).unwrap();
            if sect == 0 || !disk.inserted {
                return;
            }
            let lba = ((cyl as u64) * (disk.heads as u64) + (head as u64)) * (disk.sects as u64)
                + (sect as u64)
                - 1;
            let fileoffset = lba * 512;
            if fileoffset > disk.filesize as u64 {
                return;
            }
            if let Err(_) = disk.diskfile.seek(SeekFrom::Start(fileoffset)) {
                panic!("Bad file offset");
            }

            let mut memdest = ((dstseg as u32) << 4) + (dstoff as u32);
            let mut cursect = 0;

            while cursect < sectcount as u32 {
                let mut buf = [0u8; SECTOR_SIZE as usize];
                match disk.diskfile.read(&mut buf) {
                    Ok(bsize) => {
                        if bsize < SECTOR_SIZE as usize {
                            break;
                        }
                    }
                    Err(_) => panic!("Cannot read the diskfile."),
                }
                for i in 0..SECTOR_SIZE as usize {
                    (*cpu).memmap.write(memdest, buf[i]);
                    memdest += 1;
                }
                cursect += 1;
            }
            (*cpu).regs.byteregs[1] = cursect as u8; // regal = 1
            (*cpu).cf = 0;
            (*cpu).regs.byteregs[0] = 0; // regah = 0
        }
    }

    fn write(
        &mut self,
        cpu: *mut CPU_t,
        drivenum: u8,
        dstseg: u16,
        dstoff: u16,
        cyl: u16,
        sect: u16,
        head: u16,
        sectcount: u16,
    ) {
        unsafe {
            let disk = self.disks.get_mut(drivenum as usize).unwrap();
            if sect == 0 || !disk.inserted {
                return;
            }

            let lba = ((cyl as u64) * (disk.heads as u64) + (head as u64)) * (disk.sects as u64)
                + (sect as u64)
                - 1;
            let fileoffset = lba * SECTOR_SIZE as u64;
            if fileoffset > disk.filesize as u64 {
                return;
            }

            if let Err(_) = disk.diskfile.seek(SeekFrom::Start(fileoffset)) {
                panic!("Bad file offset");
            }
            let mut memdest = ((dstseg as u32) << 4) + (dstoff as u32);

            for _ in 0..sectcount {
                let mut buf = [0u8; SECTOR_SIZE as usize];
                for i in 0..SECTOR_SIZE as usize {
                    if let Some(v) = (*cpu).memmap.read(memdest) {
                        buf[i] = v;
                    }
                    memdest += 1;
                }
                if let Err(_) = disk.diskfile.write(&buf) {
                    panic!("Cursor write failed");
                }
            }

            (*cpu).regs.byteregs[1] = sectcount as u8; // regal = 1
            (*cpu).cf = 0;
            (*cpu).regs.byteregs[0] = 0; // regah = 0
        }
    }

    fn gethdcount(&mut self) -> u8 {
        self.disks
            .iter()
            .filter(|&v| v.inserted && v.is_hdd)
            .count() as u8
    }
}

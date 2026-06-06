use crate::machine::{BootDrive, Machine};
use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
pub struct Args {
    #[arg(
        long,
        help = r#"Run the emulated CPU at approximately <mhz> MHz. 
There is currently no clock ticks counted per instruction, so the emulator is just going
to estimate how many instructions would come out to approximately the desired speed.
There will be more accurate speed-throttling at some point in the future."#
    )]
    #[arg(long, help = "Insert <file> disk image as floppy 0.")]
    fd0: Option<PathBuf>,

    #[arg(long, help = "Insert <file> disk image as floppy 1.")]
    fd1: Option<PathBuf>,

    #[arg(long, help = "Insert <file> disk image as hard disk 0.")]
    hd0: Option<PathBuf>,

    #[arg(long, help = "Insert <file> disk image as hard disk 1.")]
    hd1: Option<PathBuf>,

    #[arg(long, help = "Use <disk> (fd0, fd1, hd0 or hd1) as boot disk.")]
    boot: Option<BootDrive>,

    #[arg(
        long,
        help = "Path to the configuration TOML file. (Default: ./config.toml)"
    )]
    config: Option<PathBuf>,
}

pub fn apply_args(args: &Args, machine: &mut Machine) -> Result<()> {
    let mut dsk_inserted = false;
    if let Some(dsk_path) = &args.fd0 {
        let fname = dsk_path.to_str().unwrap();
        machine.insert_disk(0, fname)?;
        dsk_inserted = true;
    }
    if let Some(dsk_path) = &args.fd1 {
        let fname = dsk_path.to_str().unwrap();
        machine.insert_disk(1, fname)?;
        dsk_inserted = true;
    }
    if let Some(dsk_path) = &args.hd0 {
        let fname = dsk_path.to_str().unwrap();
        machine.insert_disk(2, fname)?;
        dsk_inserted = true;
    }
    if let Some(dsk_path) = &args.hd1 {
        let fname = dsk_path.to_str().unwrap();
        machine.insert_disk(3, fname)?;
        dsk_inserted = true;
    }
    if !dsk_inserted {
        panic!("Please insert the bootable disk.");
    }
    let bootdrive = if args.boot.is_none() {
        if !args.hd0.is_none() {
            BootDrive::Hd0
        } else if !args.fd0.is_none() {
            BootDrive::Fd0
        } else {
            panic!("Please select the bootable disk.");
        }
    } else {
        args.boot.clone().unwrap()
    };
    if let Some(config) = &args.config {
        machine.0.lock().unwrap().config_path = config.to_path_buf();
    }

    machine.0.lock().unwrap().set_bootdrive(bootdrive);

    Ok(())
}

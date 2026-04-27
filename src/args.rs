#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::i8259::I8259_t;
use crate::chipset::uart::{UART_t, uart_init};
use crate::machine::machine_list;
use crate::machine_defines::{
    MACHINE_HW_BLASTER, MACHINE_HW_OPL, MACHINE_HW_RTC, MACHINE_HW_SKIP_BLASTER,
    MACHINE_HW_SKIP_OPL, MACHINE_HW_SKIP_RTC, MACHINE_HW_SKIP_UART0, MACHINE_HW_SKIP_UART1,
    MACHINE_t, VIDEO_CARD_CGA, VIDEO_CARD_VGA,
};
use crate::modules::disk::biosdisk::biosdisk_insert;
use crate::modules::input::mouse::{mouse_init, mouse_rxpoll, mouse_togglereset};
use crate::modules::video::vga::vga_lockFPS;
use crate::timing::{TIMING_ENABLED, timing_addTimer};
use crate::{baudrate, bootdrive, ramsize, showMIPS, usemachine, videocard};
use clap::{Parser, ValueEnum};
use core::ffi::{c_double, c_ulong, c_void};
use core::ptr::null_mut;
use std::path::PathBuf;

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum MachineId {
    GenericXt,
    IbmXt,
    AmiXt,
    PhoeniXt,
    Xi8088,
    Zenithss,
    Landmark,
    List,
}

impl std::fmt::Display for MachineId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::GenericXt => "generic_xt",
            Self::IbmXt => "ibm_xt",
            Self::AmiXt => "ami_xt",
            Self::PhoeniXt => "phoeni_xt",
            Self::Xi8088 => "xi8088",
            Self::Zenithss => "zenithss",
            Self::Landmark => "landmark",
            Self::List => "list",
        };
        write!(f, "{}", s)
    }
}

#[repr(u8)]
#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
enum BootDrive {
    Fd0 = 0x00,
    Fd1 = 0x01,
    Hd0 = 0x80,
    Hd1 = 0x81,
}

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
enum VideoType {
    CGA,
    VGA,
}
impl std::fmt::Display for VideoType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::CGA => "cga",
            Self::VGA => "vga",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
enum UartType {
    None,
    Mouse,
}
impl std::fmt::Display for UartType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = match self {
            Self::None => "none",
            Self::Mouse => "mouse",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, ValueEnum)]
#[clap(rename_all = "lowercase")]
enum HardwareOption {
    Opl,
    NoOpl,
    Blaster,
    NoBlaster,
    Rtc,
    NoRtc,
}

#[derive(Debug, Parser)]
pub struct Args {
    #[arg(long, default_value_t = MachineId::GenericXt, help=r#"Emulate machine definition defined by <id>. (Default is generic_xt)
Use -machine list to display <id> options."#)]
    machine: MachineId,

    #[arg(
        long,
        default_value_t = 0.0,
        help = r#"Run the emulated CPU at approximately <mhz> MHz. 
There is currently no clock ticks counted per instruction, so the emulator is just going
to estimate how many instructions would come out to approximately the desired speed.
There will be more accurate speed-throttling at some point in the future."#
    )]
    speed: f64,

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

    #[arg(long, default_value_t = VideoType::VGA, help="Use <type> (CGA or VGA) video card emulation.")]
    video: VideoType,

    #[arg(
        long,
        help = r#"Attempt to lock video refresh to <FPS> frames per second.
(Default is to base FPS on video adapter timings and is dynamic)"#
    )]
    fpslock: Option<f64>,

    #[arg(
        long,
        help = r#"Emulate 8250 UART on 3F8h, IRQ 4 (COM1) and connect it to <type> device.
Specify [port] to listen on if using tcpmodem type."#
    )]
    uart0: Option<UartType>,

    #[arg(
        long,
        help = r#"Emulate 8250 UART on 2F8h, IRQ 3 (COM2) and connect it to <type> device.
Specify [port] to listen on if using tcpmodem type."#
    )]
    uart1: Option<UartType>,

    #[arg(long, default_value_t = 640,
        value_parser = clap::value_parser!(u32).range(128..=736),
        help=r#"Initialize emulator with only <size> KB of base memory.
The maximum size is 736 KB, but this can only work with CGA video and a   
system BIOS that will test beyond 640 KB."#)]
    mem: u32,

    #[arg(long, help = "Display live MIPS being emulated.")]
    mips: bool,

    #[arg(long, default_value_t = 115200,
        value_parser = clap::value_parser!(u32).range(300..=115200),
        help="Baud rate must be between 300 and 115200.")]
    baud: u32,

    #[arg(long, help = "Hardware Options")]
    hw: Option<Vec<HardwareOption>>,
}

#[unsafe(no_mangle)]
pub static mut speedarg: c_double = 0.0;

fn init_uart(uart: *mut UART_t, i8259: *mut I8259_t, base: u16, irq: u8, type_: &UartType) {
    unsafe {
        match type_ {
            UartType::Mouse => {
                uart_init(
                    uart,
                    i8259,
                    base,
                    irq,
                    None,
                    null_mut(),
                    Some(mouse_togglereset),
                    null_mut(),
                );
                mouse_init(uart);
                timing_addTimer(
                    mouse_rxpoll as *mut c_void,
                    null_mut(),
                    baudrate as c_double / 9.0,
                    TIMING_ENABLED,
                );
            }
            UartType::None => {
                uart_init(uart, i8259, base, irq, None, null_mut(), None, null_mut());
            }
        }
    }
}

pub unsafe fn apply_args(args: &Args, machine: *mut MACHINE_t) {
    unsafe {
        match args.machine {
            MachineId::List => machine_list(),
            _ => {
                usemachine = args.machine.clone();
            }
        }
        speedarg = args.speed;
        let mut dsk_inserted = false;
        if let Some(dsk_path) = &args.fd0 {
            let ptr = dsk_path.to_str().unwrap().as_ptr();
            biosdisk_insert(&mut (*machine).CPU, 0, ptr);
            dsk_inserted = true;
        }
        if let Some(dsk_path) = &args.fd1 {
            let ptr = dsk_path.to_str().unwrap().as_ptr();
            biosdisk_insert(&mut (*machine).CPU, 1, ptr);
            dsk_inserted = true;
        }
        if let Some(dsk_path) = &args.hd0 {
            let ptr = dsk_path.to_str().unwrap().as_ptr();
            biosdisk_insert(&mut (*machine).CPU, 2, ptr);
            dsk_inserted = true;
        }
        if let Some(dsk_path) = &args.hd1 {
            let ptr = dsk_path.to_str().unwrap().as_ptr();
            biosdisk_insert(&mut (*machine).CPU, 3, ptr);
            dsk_inserted = true;
        }
        if !dsk_inserted {
            panic!("Please insert the bootable disk.");
        }
        bootdrive = if args.boot.is_none() {
            if !args.hd0.is_none() {
                BootDrive::Hd0 as u8
            } else if !args.fd0.is_none() {
                BootDrive::Fd0 as u8
            } else {
                panic!("Please select the bootable disk.");
            }
        } else {
            args.boot.clone().unwrap() as u8
        };

        videocard = match args.video {
            VideoType::CGA => VIDEO_CARD_CGA,
            VideoType::VGA => VIDEO_CARD_VGA,
        };
        if let Some(v) = args.fpslock {
            if (1.0..=144.0).contains(&v) {
                vga_lockFPS = v;
            }
        }
        ramsize = args.mem;
        showMIPS = args.mips;
        baudrate = args.baud;

        let i8259 = &mut (*machine).i8259;
        if let Some(uart0) = &args.uart0 {
            (*machine).hwflags |= MACHINE_HW_SKIP_UART0;
            let uart = (*machine).UART.get_unchecked_mut(0);
            init_uart(uart, i8259, 0x3f8, 4, uart0);
        }
        if let Some(uart1) = &args.uart1 {
            (*machine).hwflags |= MACHINE_HW_SKIP_UART1;
            let uart = (*machine).UART.get_unchecked_mut(1);
            init_uart(uart, i8259, 0x2F8, 3, uart1);
        }
        if let Some(opts) = &args.hw {
            for opt in opts {
                match opt {
                    HardwareOption::Opl => (*machine).hwflags |= MACHINE_HW_OPL,
                    HardwareOption::NoOpl => (*machine).hwflags |= MACHINE_HW_SKIP_OPL as c_ulong,
                    HardwareOption::Blaster => (*machine).hwflags |= MACHINE_HW_BLASTER,
                    HardwareOption::NoBlaster => (*machine).hwflags |= MACHINE_HW_SKIP_BLASTER,
                    HardwareOption::Rtc => (*machine).hwflags |= MACHINE_HW_RTC,
                    HardwareOption::NoRtc => (*machine).hwflags |= MACHINE_HW_SKIP_RTC,
                }
            }
        }
    }
}

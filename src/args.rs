#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::chipset::uart::uart_init;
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
use crate::types::{
    atof, atol, baudrate, bootdrive, c_print, c_print2, ramsize, showMIPS, to_cstr, usemachine,
    videocard,
};
use core::ffi::{c_char, c_double, c_int, c_uint, c_ulong, c_void};
use core::ptr::null_mut;
use core::slice::from_raw_parts_mut;

#[unsafe(no_mangle)]
pub static mut speedarg: c_double = 0.0;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn args_isMatch(s1: *mut c_char, s2: *mut c_char) -> c_int {
    let diff = b'a' - b'A';
    for i in 0isize..64 {
        let mut c1 = *s1.offset(i);
        if c1 >= b'A' && c1 <= b'Z' {
            c1 += diff;
        }
        let mut c2 = *s2.offset(i);
        if c2 >= b'A' && c2 <= b'Z' {
            c2 += diff;
        }
        if c1 != c2 {
            break;
        }
        if c1 == b'\0' || c2 == b'\0' {
            if c1 == c2 {
                return 1;
            }
            break;
        }
    }
    0
}

fn elem(ptrs: &mut [*mut u8], idx: c_int) -> *mut u8 {
    unsafe { *ptrs.get_unchecked_mut(idx as usize) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn args_parse(
    machine: *mut MACHINE_t,
    argc: c_int,
    argv: *mut *mut c_char,
) -> c_int {
    unsafe {
        let mut i: c_int = 1;
        let ptrs = from_raw_parts_mut(argv, argc as usize);

        while i < argc {
            if args_isMatch(elem(ptrs, i), to_cstr(c"-h")) != 0 {
                args_showHelp();
                return -1;
            }
            if args_isMatch(elem(ptrs, i), to_cstr(c"-machine")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -machine. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                if args_isMatch(elem(ptrs, i), to_cstr(c"list")) != 0 {
                    machine_list();
                    return -1;
                }
                usemachine = elem(ptrs, i);
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-speed")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -speed. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                speedarg = atof(elem(ptrs, i));
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-fd0")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -fd0. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                biosdisk_insert(&mut (*machine).CPU, 0, elem(ptrs, i));
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-fd1")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -fd1. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                biosdisk_insert(&mut (*machine).CPU, 1, elem(ptrs, i));
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-hd0")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -hd0. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                biosdisk_insert(&mut (*machine).CPU, 2, elem(ptrs, i));
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-hd1")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -hd1. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                biosdisk_insert(&mut (*machine).CPU, 3, elem(ptrs, i));
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-boot")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -boot. Use -h for help.\n");
                    return -1;
                }
                bootdrive = if args_isMatch(elem(ptrs, i + 1), to_cstr(c"fd0")) != 0 {
                    0x00
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"fd1")) != 0 {
                    0x01
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"hd0")) != 0 {
                    0x80
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"hd1")) != 0 {
                    0x81
                } else {
                    c_print2(c"%s is an invalid boot option\n", elem(ptrs, i + 1));
                    return -1;
                };
                i += 1;
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-video")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -video. Use -h for help.\n");
                    return -1;
                }
                videocard = if args_isMatch(elem(ptrs, i + 1), to_cstr(c"vga")) != 0 {
                    VIDEO_CARD_VGA
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"cga")) != 0 {
                    VIDEO_CARD_CGA
                } else {
                    c_print2(c"%s is an invalid video card option\n", elem(ptrs, i + 1));
                    return -1;
                };
                i += 1;
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-fpslock")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -fpslock. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                vga_lockFPS = atof(elem(ptrs, i));
                if (vga_lockFPS < 1.0) || (vga_lockFPS > 144.0) {
                    c_print2(
                        c"%f is an invalid FPS option, valid range is 1 to 144\n",
                        &mut (vga_lockFPS as c_char),
                    );
                    return -1;
                }
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-mem")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -mem. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                ramsize = atol(elem(ptrs, i)) as c_uint;
                if ramsize > 736 {
                    c_print(c"The limit for base memory is 736 KB.\n");
                    return -1;
                }
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-debug")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -debug. Use -h for help.\n");
                    return -1;
                }
                i += 1;
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-mips")) != 0 {
                showMIPS = 1;
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-baud")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -baud. Use -h for help.\n");
                    return -1;
                }
                i += 1;
                baudrate = atol(elem(ptrs, i)) as c_uint;
                if (baudrate < 300) | (baudrate > 115200) {
                    c_print(c"Baud rate must be between 300 and 115200.\n");
                    return -1;
                }
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-uart0")) != 0
                || args_isMatch(elem(ptrs, i), to_cstr(c"-uart1")) != 0
            {
                let mut uartnum = *elem(ptrs, i).offset(5) - b'0';
                let (base, irq) = if uartnum == 0 { (0x3F8, 4) } else { (0x2F8, 3) };
                if (i + 1) == argc {
                    c_print2(
                        c"Parameter required for -uart%u. Use -h for help.\n",
                        &mut uartnum,
                    );
                    return -1;
                }
                (*machine).hwflags |= if uartnum != 0 {
                    MACHINE_HW_SKIP_UART1
                } else {
                    MACHINE_HW_SKIP_UART0
                };
                if args_isMatch(elem(ptrs, i + 1), to_cstr(c"mouse")) != 0 {
                    i += 1;
                    let uart = (*machine).UART.get_unchecked_mut(uartnum as usize);
                    uart_init(
                        uart,
                        &mut (*machine).i8259,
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
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"none")) != 0 {
                    i += 1;
                    let uart = (*machine).UART.get_unchecked_mut(uartnum as usize);
                    uart_init(
                        uart,
                        &mut (*machine).i8259,
                        base,
                        irq,
                        None,
                        null_mut(),
                        None,
                        null_mut(),
                    );
                } else {
                    c_print2(
                        c"%s is not a valid parameter for -uart%u. Use -h for help.\n",
                        elem(ptrs, i + 1),
                    );
                    return -1;
                }
            } else if args_isMatch(elem(ptrs, i), to_cstr(c"-hw")) != 0 {
                if (i + 1) == argc {
                    c_print(c"Parameter required for -hw. Use -h for help.\n");
                    return -1;
                }
                if args_isMatch(elem(ptrs, i + 1), to_cstr(c"opl")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_OPL;
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"noopl")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_SKIP_OPL as c_ulong;
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"blaster")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_BLASTER;
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"noblaster")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_SKIP_BLASTER;
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"rtc")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_RTC;
                } else if args_isMatch(elem(ptrs, i + 1), to_cstr(c"nortc")) != 0 {
                    (*machine).hwflags |= MACHINE_HW_SKIP_RTC;
                } else {
                    c_print2(c"%s is an invalid hardware option\n", elem(ptrs, i + 1));
                    return -1;
                }
                i += 1;
            } else {
                c_print2(
                    c"%s is not a valid parameter. Use -h for help.\n",
                    elem(ptrs, i),
                );
                return -1;
            }
            i += 1;
        }

        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn args_showHelp() {
    c_print(c"XTulator command line parameters:\n\n");

    c_print(c"Machine options:\n");
    c_print(c"  -machine <id>          Emulate machine definition defined by <id>. (Default is generic_xt)\n");
    c_print(c"                         Use -machine list to display <id> options.\n");
    c_print(c"  -speed <mhz>           Run the emulated CPU at approximately <mhz> MHz. (Default is as fast as possible)\n");
    c_print(c"                         There is currently no clock ticks counted per instruction, so the emulator is just going\n");
    c_print(c"                         to estimate how many instructions would come out to approximately the desired speed.\n");
    c_print(c"                         There will be more accurate speed-throttling at some point in the future.\n\n");

    c_print(c"Disk options:\n");
    c_print(c"  -fd0 <file>            Insert <file> disk image as floppy 0.\n");
    c_print(c"  -fd1 <file>            Insert <file> disk image as floppy 1.\n");
    c_print(c"  -hd0 <file>            Insert <file> disk image as hard disk 0.\n");
    c_print(c"  -hd1 <file>            Insert <file> disk image as hard disk 1.\n");
    c_print(c"  -boot <disk>           Use <disk> (fd0, fd1, hd0 or hd1) as boot disk.\n\n");

    c_print(c"Video options:\n");
    c_print(c"  -video <type>          Use <type> (CGA or VGA) video card emulation. (Default is machine-dependent)\n");
    c_print(
        c"  -fpslock <FPS>         Attempt to lock video refresh to <FPS> frames per second.\n",
    );
    c_print(c"                         (Default is to base FPS on video adapter timings and is dynamic)\n\n");

    c_print(c"Serial options:\n");
    c_print(c"  -uart0 <type> [port]   Emulate 8250 UART on 3F8h, IRQ 4 (COM1) and connect it to <type> device.\n");
    c_print(c"                         Specify [port] to listen on if using tcpmodem type.\n");
    c_print(c"  -uart1 <type> [port]   Emulate 8250 UART on 2F8h, IRQ 3 (COM2) and connect it to <type> device.\n");
    c_print(c"                         Specify [port] to listen on if using tcpmodem type.\n\n");

    c_print(c"Valid <type> values for -uart0 and -uart1 are currently: none, mouse\n\n");
    c_print(
        c"none provides a visible serial port to the system, but with nothing attached to it.\n\n",
    );

    c_print(c"tcpmodem attaches a somewhat Hayes-compatible modem to the system, and simulates phone line\n");
    c_print(c"connections using TCP sockets instead. For example, you could use these modem commands from a terminal:\n\n");

    c_print(c"ATDTbbs.example.com      - This will \"dial\" bbs.example.com\n");
    c_print(c"ATDTbbs.example.com:45   - This will \"dial\" bbs.example.com on port 45 instead of the default 23.\n\n");

    c_print(c"The tcpmodem devices will also listen for incoming connections, by default on port 23. If there is a\n");
    c_print(c"connection, it will provide a RING notification both as text and through the modem status register bit.\n");
    c_print(c"If you are using two tcpmodem devices, you will need to specify an alternate listen port for one of them.\n\n");
    c_print(c"Miscellaneous options:\n");
    c_print(c"  -mem <size>            Initialize emulator with only <size> KB of base memory. (Default is 640)\n");
    c_print(c"                         The maximum size is 736 KB, but this can only work with CGA video and a\n");
    c_print(c"                         system BIOS that will test beyond 640 KB.\n");
    c_print(
        c"  -debug <level>         <level> can be: NONE, ERROR, INFO, DETAIL. (Default is INFO)\n",
    );
    c_print(c"  -mips                  Display live MIPS being emulated.\n");
    c_print(c"  -h                     Show this help screen.\n");
}

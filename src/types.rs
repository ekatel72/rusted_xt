#![allow(non_snake_case)]

use core::ffi::{c_void, c_uchar, c_ushort, c_uint,  c_ulong,
                c_char, c_int, c_short, c_long, c_double,
                c_schar};
use core::option::Option;
use crate::chipset::{
    i8237,
    i8253,
    i8255,
    i8259,
    uart,
};
use crate::modules::audio::pcspeaker;

pub const PC_SPEAKER_USE_TIMER2: c_uchar = 1;
pub const PC_SPEAKER_USE_DIRECT: c_uchar = 0;
pub const PC_SPEAKER_GATE_DIRECT: c_uchar = 0;
pub const PC_SPEAKER_GATE_TIMER2: c_uchar = 1;
pub const PC_SPEAKER_MOVEMENT: c_short = 800;
pub const VIDEO_CARD_CGA: c_uchar = 1;
pub const VIDEO_CARD_VGA: c_uchar = 3;
pub const TIMING_ENABLED: c_uchar = 1;
pub const UART_IRQ_TX_ENABLE: c_uchar = 2;
pub const UART_PENDING_TX: c_uchar = 2;
pub const UART_IRQ_LSR_ENABLE: c_uchar = 4;
pub const UART_PENDING_LSR: c_uchar = 8;
pub const UART_PENDING_RX: c_uchar = 1;
pub const UART_PENDING_MSR: c_uchar = 4;
pub const UART_IRQ_RX_ENABLE: c_uchar = 1;
pub const SAMPLE_RATE: c_double = 48000.0;
pub const SAMPLE_BUFFER: c_ushort = 4800;
pub const AUDIO_S16: c_ushort = 32784;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t__bindgen_ty_1 {
    pub fnum: c_ushort,
    pub octave: c_uchar,
    pub frequency: c_double,
    pub on: c_uchar,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2CB_t {
    pub chan: c_uchar,
    pub op: c_uchar,
    pub opl2: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t__bindgen_ty_2 {
    pub timer: c_uint,
    pub amplitude: c_double,
    pub envelope: c_double,
    pub sample: c_double,
    pub lastsine: c_double,
    pub volume: c_uchar,
    pub inattack: c_uchar,
    pub attackval: c_uchar,
    pub decayval: c_uchar,
    pub waveform: c_uchar,
    pub sustain: c_uchar,
    pub sustainlevel: c_uchar,
    pub usevibrato: c_uchar,
    pub usetremolo: c_uchar,
    pub tick: c_uint,
    pub opdata: OPL2CB_t,
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct OPL2_t {
    pub addr: c_uchar,
    pub data: [c_uchar; 256usize],
    pub chan: [OPL2_t__bindgen_ty_1; 9usize],
    pub oper: [OPL2_t__bindgen_ty_2; 22usize],
}

pub type Bitu = usize;
pub type Bits = isize;
pub type Bit64u = c_ulong;
pub type Bit64s = c_long;
pub type Bit32u = c_uint;
pub type Bit32s = c_int;
pub type Bit16u = c_ushort;
pub type Bit16s = c_short;
pub type Bit8u = c_uchar;
pub type Bit8s = c_char;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _opl3_slot {
    pub channel: *mut opl3_channel,
    pub chip: *mut opl3_chip,
    pub out: Bit16s,
    pub fbmod: Bit16s,
    pub mod_: *mut Bit16s,
    pub prout: Bit16s,
    pub eg_rout: Bit16s,
    pub eg_out: Bit16s,
    pub eg_inc: Bit8u,
    pub eg_gen: Bit8u,
    pub eg_rate: Bit8u,
    pub eg_ksl: Bit8u,
    pub trem: *mut Bit8u,
    pub reg_vib: Bit8u,
    pub reg_type: Bit8u,
    pub reg_ksr: Bit8u,
    pub reg_mult: Bit8u,
    pub reg_ksl: Bit8u,
    pub reg_tl: Bit8u,
    pub reg_ar: Bit8u,
    pub reg_dr: Bit8u,
    pub reg_sl: Bit8u,
    pub reg_rr: Bit8u,
    pub reg_wf: Bit8u,
    pub key: Bit8u,
    pub pg_reset: Bit32u,
    pub pg_phase: Bit32u,
    pub pg_phase_out: Bit16u,
    pub slot_num: Bit8u,
}
pub type opl3_slot = _opl3_slot;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _opl3_channel {
    pub slots: [*mut opl3_slot; 2usize],
    pub pair: *mut opl3_channel,
    pub chip: *mut opl3_chip,
    pub out: [*mut Bit16s; 4usize],
    pub chtype: Bit8u,
    pub f_num: Bit16u,
    pub block: Bit8u,
    pub fb: Bit8u,
    pub con: Bit8u,
    pub alg: Bit8u,
    pub ksv: Bit8u,
    pub cha: Bit16u,
    pub chb: Bit16u,
    pub ch_num: Bit8u,
}
pub type opl3_channel = _opl3_channel;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _opl3_writebuf {
    pub time: Bit64u,
    pub reg: Bit16u,
    pub data: Bit8u,
}
pub type opl3_writebuf = _opl3_writebuf;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _opl3_chip {
    pub channel: [opl3_channel; 18usize],
    pub slot: [opl3_slot; 36usize],
    pub timer: Bit16u,
    pub eg_timer: Bit64u,
    pub eg_timerrem: Bit8u,
    pub eg_state: Bit8u,
    pub eg_add: Bit8u,
    pub newm: Bit8u,
    pub nts: Bit8u,
    pub rhy: Bit8u,
    pub vibpos: Bit8u,
    pub vibshift: Bit8u,
    pub tremolo: Bit8u,
    pub tremolopos: Bit8u,
    pub tremoloshift: Bit8u,
    pub noise: Bit32u,
    pub zeromod: Bit16s,
    pub mixbuff: [Bit32s; 2usize],
    pub rm_hh_bit2: Bit8u,
    pub rm_hh_bit3: Bit8u,
    pub rm_hh_bit7: Bit8u,
    pub rm_hh_bit8: Bit8u,
    pub rm_tc_bit3: Bit8u,
    pub rm_tc_bit5: Bit8u,
    pub rateratio: Bit32s,
    pub samplecnt: Bit32s,
    pub oldsamples: [Bit16s; 2usize],
    pub samples: [Bit16s; 2usize],
    pub writebuf_samplecnt: Bit64u,
    pub writebuf_cur: Bit32u,
    pub writebuf_last: Bit32u,
    pub writebuf_lasttime: Bit64u,
    pub writebuf: [opl3_writebuf; 1024usize],
    pub data4: Bit8u,
}
pub type opl3_chip = _opl3_chip;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct BLASTER_t {
    pub i8237: *mut i8237::I8237_t,
    pub i8259: *mut i8259::I8259_t,
    pub dspenable: c_uchar,
    pub sample: c_short,
    pub readbuf: [c_uchar; 16usize],
    pub readlen: c_uchar,
    pub readready: c_uchar,
    pub writebuf: c_uchar,
    pub timeconst: c_uchar,
    pub samplerate: c_double,
    pub timer: c_uint,
    pub dmalen: c_uint,
    pub dmachan: c_uchar,
    pub irq: c_uchar,
    pub lastcmd: c_uchar,
    pub writehilo: c_uchar,
    pub dmacount: c_uint,
    pub autoinit: c_uchar,
    pub testreg: c_uchar,
    pub silencedsp: c_uchar,
    pub dorecord: c_uchar,
    pub activedma: c_uchar,
}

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
pub struct _IO_marker {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct __BindgenBitfieldUnit<Storage> {
    storage: Storage,
}

pub type __off_t = c_long;
pub type _IO_lock_t = c_void;
pub type __off64_t = c_long;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_codecvt {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_wide_data {
    _unused: [c_uchar; 0],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct _IO_FILE {
    pub _flags: c_int,
    pub _IO_read_ptr: *mut c_char,
    pub _IO_read_end: *mut c_char,
    pub _IO_read_base: *mut c_char,
    pub _IO_write_base: *mut c_char,
    pub _IO_write_ptr: *mut c_char,
    pub _IO_write_end: *mut c_char,
    pub _IO_buf_base: *mut c_char,
    pub _IO_buf_end: *mut c_char,
    pub _IO_save_base: *mut c_char,
    pub _IO_backup_base: *mut c_char,
    pub _IO_save_end: *mut c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: c_int,
    pub _bitfield_align_1: [c_uint; 0],
    pub _bitfield_1: __BindgenBitfieldUnit<[c_uchar; 3usize]>,
    pub _short_backupbuf: [c_char; 1usize],
    pub _old_offset: __off_t,
    pub _cur_column: c_ushort,
    pub _vtable_offset: c_schar,
    pub _shortbuf: [c_char; 1usize],
    pub _lock: *mut _IO_lock_t,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut c_void,
    pub _prevchain: *mut *mut _IO_FILE,
    pub _mode: c_int,
    pub _unused2: [c_char; 20usize],
}
pub type FILE = _IO_FILE;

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

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MACHINE_t {
    pub CPU: CPU_t,
    pub i8259: i8259::I8259_t,
    pub i8253: i8253::I8253_t,
    pub i8237: i8237::I8237_t,
    pub i8255: i8255::I8255_t,
    pub UART: [uart::UART_t; 2usize],
    pub OPL2: OPL2_t,
    pub OPL3: opl3_chip,
    pub mixOPL: c_uchar,
    pub blaster: BLASTER_t,
    pub mixBlaster: c_uchar,
    pub pcspeaker: pcspeaker::PCSPEAKER_t,
    pub KeyState: KEYSTATE_t,
    pub fdc: FDC_t,
    pub hwflags: c_ulong,
    pub pcap_if: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct KEYSTATE_t {
    pub scancode: c_uchar,
    pub isNew: c_uchar,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union _bytewordregs_ {
    pub wordregs: [c_ushort; 8usize],
    pub byteregs: [c_uchar; 8usize],
}

pub type CbFunc = unsafe extern "C" fn(arg1: *mut c_void, arg2: c_uchar);

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CPU_t {
    pub regs: _bytewordregs_,
    pub opcode: c_uchar,
    pub segoverride: c_uchar,
    pub reptype: c_uchar,
    pub hltstate: c_uchar,
    pub segregs: [c_ushort; 4usize],
    pub savecs: c_ushort,
    pub saveip: c_ushort,
    pub ip: c_ushort,
    pub useseg: c_ushort,
    pub oldsp: c_ushort,
    pub tempcf: c_uchar,
    pub oldcf: c_uchar,
    pub cf: c_uchar,
    pub pf: c_uchar,
    pub af: c_uchar,
    pub zf: c_uchar,
    pub sf: c_uchar,
    pub tf: c_uchar,
    pub ifl: c_uchar,
    pub df: c_uchar,
    pub of: c_uchar,
    pub mode: c_uchar,
    pub reg: c_uchar,
    pub rm: c_uchar,
    pub oper1: c_ushort,
    pub oper2: c_ushort,
    pub res16: c_ushort,
    pub disp16: c_ushort,
    pub temp16: c_ushort,
    pub dummy: c_ushort,
    pub stacksize: c_ushort,
    pub frametemp: c_ushort,
    pub oper1b: c_uchar,
    pub oper2b: c_uchar,
    pub res8: c_uchar,
    pub disp8: c_uchar,
    pub temp8: c_uchar,
    pub nestlev: c_uchar,
    pub addrbyte: c_uchar,
    pub temp1: c_uint,
    pub temp2: c_uint,
    pub temp3: c_uint,
    pub temp4: c_uint,
    pub temp5: c_uint,
    pub temp32: c_uint,
    pub tempaddr32: c_uint,
    pub ea: c_uint,
    pub result: c_int,
    pub trap_toggle: c_ushort,
    pub totalexec: c_ulong,
    pub int_callback: [Option<CbFunc>; 256usize],
}

pub type ReadB  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_uchar;
pub type ReadW  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_ushort;
pub type WriteB = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_uchar);
pub type WriteW = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_ushort);
unsafe extern "C" {
    //global variables
    pub static mut videocard: c_uchar;

    pub fn memset(dest: *mut c_void, c: c_int, n: usize) -> *mut c_void;
    pub fn timing_timerDisable(tnum: c_uint);
    pub fn timing_timerEnable(tnum: c_uint);
    pub fn OPL3_GenerateStream(chip: *mut opl3_chip, sndptr: *mut Bit16s, numsamples: Bit32u);
    pub fn blaster_getSample(blaster: *mut BLASTER_t) -> c_short;
    pub fn timing_updateIntervalFreq(tnum: c_uint, frequency: c_double);

    pub fn ports_cbRegister(
        start: c_uint,
        count: c_uint,
        readb: Option<ReadB>,
        readw: Option<ReadW>,
        writeb: Option<WriteB>,
        writew: Option<WriteW>,
        udata: *mut c_void,
    );
    pub fn timing_addTimer(
        callback: *mut c_void,
        data: *mut c_void,
        frequency: c_double,
        enabled: c_uchar,
    ) -> c_uint;

    pub fn cpu_read(cpu: *mut CPU_t, addr: c_uint) -> c_uchar;
    pub fn cpu_write(cpu: *mut CPU_t, addr32: c_uint, value: c_uchar);
}


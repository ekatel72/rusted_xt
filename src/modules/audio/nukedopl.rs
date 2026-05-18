#![allow(unused)]

use core::cmp::{max, min};
use core::ptr::write_bytes;
use core::slice::from_raw_parts_mut;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::ops::DerefMut;
use std::rc::Rc;

use crate::cpu::types::CPU_t;
use crate::machine::MACHINE_t;
use crate::modules::audio::envelope::Envelope;
use crate::types::{ReadB, SAMPLE_RATE, WriteB};

const NUM_SLOTS: usize = 36;
pub(crate) const NUM_CHANNELS: usize = 18;

#[repr(u8)]
#[derive(Copy, Default, Clone, Debug, PartialEq)]
pub enum EnvelopeGenNum {
    #[default]
    Attack = 0,
    Decay = 1,
    Sustain = 2,
    Release = 3,
}

#[repr(u8)]
#[derive(Default, Copy, Clone, Debug, PartialEq)]
pub enum ChType {
    #[default]
    Op2 = 0,
    Op4 = 1,
    Op4_2 = 2,
    Drum = 3,
}

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq)]
enum Egk {
    Norm = 0x01,
    Drum = 0x02,
}

const OPL_WRITEBUF_SIZE: u32 = 1024;
const OPL_WRITEBUF_DELAY: u64 = 2;
const RSM_FRAC: u32 = 10;
const KSLSHIFT: [u8; 4] = [8, 1, 2, 0];
const NUM_PORTS: usize = 2;
const KSLROM: [u8; 16] = [
    0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64,
];

const EG_INCSTEP: [[u8; 4]; 4] = [[0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 1, 0], [1, 1, 1, 0]];

const MT: [u8; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];

const CH_SLOT: [u8; NUM_CHANNELS] = [
    0, 1, 2, 6, 7, 8, 12, 13, 14, 18, 19, 20, 24, 25, 26, 30, 31, 32,
];

const AD_SLOT: [i8; 0x20] = [
    0, 1, 2, 3, 4, 5, -1, -1, 6, 7, 8, 9, 10, 11, -1, -1, 12, 13, 14, 15, 16, 17, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1,
];

type SinFunc = fn(phase: u16, envelope: u16) -> i16;
const ENVELOPE_SIN: [SinFunc; 8] = [
    Envelope::CalcSin0,
    Envelope::CalcSin1,
    Envelope::CalcSin2,
    Envelope::CalcSin3,
    Envelope::CalcSin4,
    Envelope::CalcSin5,
    Envelope::CalcSin6,
    Envelope::CalcSin7,
];

#[derive(Debug, Default, Copy, Clone)]
struct _Opl3_Writebuf {
    time: u64,
    reg: u16,
    data: u8,
}

#[derive(Debug, Default, Copy, Clone)]
struct _Opl3Slot {
    channel: *mut _Opl3Channel,
    chip: *mut _OPL3,
    out: i16,
    fbmod: i16,
    mod_: *mut i16,
    prout: i16,
    eg_rout: i16,
    eg_out: i16,
    eg_gen: EnvelopeGenNum,
    eg_ksl: u8,
    trem: *mut u8,
    reg_vib: u8,
    reg_type: u8,
    reg_ksr: u8,
    reg_mult: u8,
    reg_ksl: u8,
    reg_tl: u8,
    reg_ar: u8,
    reg_dr: u8,
    reg_sl: u8,
    reg_rr: u8,
    reg_wf: u8,
    key: u8,
    pg_reset: u32,
    pg_phase: u32,
    pg_phase_out: u16,
    slot_num: u8,
}

#[derive(Debug, Default, Copy, Clone)]
struct _Opl3Channel {
    slots: [*mut _Opl3Slot; 2usize],
    pair: *mut _Opl3Channel,
    chip: *mut _OPL3,
    out: [*mut i16; 4usize],
    chtype: ChType,
    f_num: u16,
    block: u8,
    fb: u8,
    con: u8,
    alg: u8,
    ksv: u8,
    cha: u16,
    chb: u16,
    ch_num: u8,
}

pub struct _OPL3 {
    channel: [_Opl3Channel; 18usize],
    slot: [_Opl3Slot; 36usize],
    timer: u16,
    eg_timer: u64,
    eg_timerrem: u8,
    eg_state: u8,
    eg_add: u8,
    newm: u8,
    nts: u8,
    rhy: u8,
    vibpos: u8,
    vibshift: u8,
    tremolo: u8,
    tremolopos: u8,
    tremoloshift: u8,
    noise: u32,
    zeromod: i16,
    mixbuff: [i32; 2usize],
    rm_hh_bit2: u8,
    rm_hh_bit3: u8,
    rm_hh_bit7: u8,
    rm_hh_bit8: u8,
    rm_tc_bit3: u8,
    rm_tc_bit5: u8,
    rateratio: i32,
    samplecnt: i32,
    oldsamples: [i16; 2usize],
    samples: [i16; 2usize],
    writebuf_samplecnt: u64,
    writebuf_cur: u32,
    writebuf_last: u32,
    writebuf_lasttime: u64,
    writebuf: [_Opl3_Writebuf; OPL_WRITEBUF_SIZE as usize],
    data4: u8,
    port: u16,
}

#[derive(Clone)]
pub struct Opl3(Rc<RefCell<_OPL3>>);
impl Opl3 {
    pub fn new() -> Opl3 {
        Opl3(Rc::new(RefCell::new(_OPL3 {
            channel: [_Opl3Channel::default(); 18usize],
            slot: [_Opl3Slot::default(); 36usize],
            timer: 0,
            eg_timer: 0,
            eg_timerrem: 0,
            eg_state: 0,
            eg_add: 0,
            newm: 0,
            nts: 0,
            rhy: 0,
            vibpos: 0,
            vibshift: 0,
            tremolo: 0,
            tremolopos: 0,
            tremoloshift: 0,
            noise: 0,
            zeromod: 0,
            mixbuff: [0; 2usize],
            rm_hh_bit2: 0,
            rm_hh_bit3: 0,
            rm_hh_bit7: 0,
            rm_hh_bit8: 0,
            rm_tc_bit3: 0,
            rm_tc_bit5: 0,
            rateratio: 0,
            samplecnt: 0,
            oldsamples: [0; 2usize],
            samples: [0; 2usize],
            writebuf_samplecnt: 0,
            writebuf_cur: 0,
            writebuf_last: 0,
            writebuf_lasttime: 0,
            writebuf: [_Opl3_Writebuf::default(); OPL_WRITEBUF_SIZE as usize],
            data4: 0,
            port: 0,
        })))
    }

    pub fn init(&mut self, cpu: *mut CPU_t) {
        unsafe {
            self.reset(SAMPLE_RATE as u32);

            let mut read_bs = VecDeque::new();
            let mut read_ws = VecDeque::new();
            let mut write_bs = VecDeque::new();
            let mut write_ws = VecDeque::new();
            for _ in 0..NUM_PORTS {
                read_bs.push_back(Some(self.read()));
                read_ws.push_back(None);
                write_bs.push_back(Some(self.write()));
                write_ws.push_back(None);
            }
            (*cpu).register_ports_cbs(0x388, read_bs, read_ws, write_bs, write_ws);
        }
    }

    fn write_reg(&mut self, reg: u16, v: u8) {
        unsafe {
            let chip = self.chip();
            let high = ((reg >> 8) & 0x01) as u8;
            let regm = (reg & 0xff) as u8;
            let low = regm & 0x0f;
            let lo_masked = regm & 0xf0;
            match lo_masked {
                0x00 => {
                    if high != 0 {
                        match low {
                            0x04 => self.set_channel_4op(v),
                            0x05 => (*chip).newm = v & 0x01,
                            _ => {}
                        }
                    } else if low == 0x08 {
                        (*chip).nts = (v >> 6) & 0x01;
                    }
                }
                0x20 | 0x30 | 0x40 | 0x50 | 0x60 | 0x70 | 0x80 | 0x90 | 0xe0 | 0xf0 => {
                    if let Some(a) = AD_SLOT.get((regm & 0x1f) as usize) {
                        if *a >= 0 {
                            let idx = (18 * high + (*a as u8)) as usize;
                            match lo_masked {
                                0x20 | 0x30 => self.write_slot20(idx, v),
                                0x40 | 0x50 => self.write_slot40(idx, v),
                                0x60 | 0x70 => self.write_slot60(idx, v),
                                0x80 | 0x90 => self.write_slot80(idx, v),
                                0xe0 | 0xf0 => self.write_slotE0(idx, v),
                                _ => {}
                            }
                        }
                    }
                }
                0xa0 => {
                    if low < 9 {
                        self.write_channelA0((9 * high + low) as usize, v);
                    }
                }
                0xb0 => {
                    if regm == 0xbd && high == 0 {
                        (*chip).tremoloshift = (((v >> 7) ^ 1) << 1) + 2;
                        (*chip).vibshift = ((v >> 6) & 0x01) ^ 1;
                        self.update_channel_rhythm(v);
                    } else if low < 9 {
                        let idx = (9 * high + low) as usize;
                        if idx >= (*chip).channel.len() {
                            return;
                        }
                        self.write_channelB0(idx, v);
                        if (v & 0x20) != 0 {
                            self.keyon_channel(idx);
                        } else {
                            self.keyoff_channel(idx);
                        }
                    }
                }
                0xc0 => {
                    if low < 9 {
                        self.write_channelC0((9 * high + low) as usize, v);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn generate_stream(&mut self, sndptr: *mut i16, len: u32, numsamples: u32) {
        unsafe {
            for _ in 0..numsamples {
                self.generate_resampled(sndptr, len);
                let _ = sndptr.add(2);
            }
        }
    }

    fn update_envelopeKSL(&mut self, slot_idx: usize) {
        unsafe {
            let slot = &mut self.0.borrow_mut().slot[slot_idx];
            let idx = ((*slot.channel).f_num >> 6) as usize;
            if let Some(rom) = KSLROM.get(idx) {
                let mut ksl: i16 =
                    ((*rom as i16) << 2) - (((0x08 - (*slot.channel).block) as i16) << 5);
                ksl = max(0, ksl);
                slot.eg_ksl = ksl as u8;
            }
        }
    }

    fn set_channel_alg(&mut self, ch_idx: usize, is_pair: bool) {
        unsafe {
            let chip = self.chip();
            let channel = if is_pair {
                self.0.borrow_mut().channel[ch_idx].pair
            } else {
                &mut self.0.borrow_mut().channel[ch_idx] as *mut _Opl3Channel
            };
            if (*channel).chtype == ChType::Drum {
                let ch_num = (*channel).ch_num;
                if ch_num == 7 || ch_num == 8 {
                    (*(*channel).slots[0]).mod_ = &mut (*chip).zeromod;
                    (*(*channel).slots[1]).mod_ = &mut (*chip).zeromod;
                    return;
                }
                match (*channel).alg & 0x01 {
                    0x00 => {
                        (*(*channel).slots[0]).mod_ = &mut (*(*channel).slots[0]).fbmod;
                        (*(*channel).slots[1]).mod_ = &mut (*(*channel).slots[0]).out;
                    }
                    0x01 => {
                        (*(*channel).slots[0]).mod_ = &mut (*(*channel).slots[0]).fbmod;
                        (*(*channel).slots[1]).mod_ = &mut (*chip).zeromod;
                    }
                    _ => {}
                }
                return;
            }
            if ((*channel).alg & 0x08) != 0 {
                return;
            }
            if ((*channel).alg & 0x04) != 0 {
                (*(*channel).pair).out[0] = &mut (*chip).zeromod;
                (*(*channel).pair).out[1] = &mut (*chip).zeromod;
                (*(*channel).pair).out[2] = &mut (*chip).zeromod;
                (*(*channel).pair).out[3] = &mut (*chip).zeromod;
                match (*channel).alg & 0x03 {
                    0x00 => {
                        (*(*(*channel).pair).slots[0]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).fbmod;
                        (*(*(*channel).pair).slots[1]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).out;
                        (*(*channel).slots[0]).mod_ = &mut (*(*(*channel).pair).slots[1]).out;
                        (*(*channel).slots[1]).mod_ = &mut (*(*channel).slots[0]).out;
                        (*channel).out[0] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[1] = &mut (*chip).zeromod;
                        (*channel).out[2] = &mut (*chip).zeromod;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    0x01 => {
                        (*(*(*channel).pair).slots[0]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).fbmod;
                        (*(*(*channel).pair).slots[1]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).out;
                        (*(*channel).slots[0]).mod_ = &mut (*chip).zeromod;
                        (*(*channel).slots[1]).mod_ = &mut (*(*channel).slots[0]).out;
                        (*channel).out[0] = &mut (*(*(*channel).pair).slots[1]).out;
                        (*channel).out[1] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[2] = &mut (*chip).zeromod;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    0x02 => {
                        (*(*(*channel).pair).slots[0]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).fbmod;
                        (*(*(*channel).pair).slots[1]).mod_ = &mut (*chip).zeromod;
                        (*(*channel).slots[0]).mod_ = &mut (*(*(*channel).pair).slots[1]).out;
                        (*(*channel).slots[1]).mod_ = &mut (*(*channel).slots[0]).out;
                        (*channel).out[0] = &mut (*(*(*channel).pair).slots[0]).out;
                        (*channel).out[1] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[2] = &mut (*chip).zeromod;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    0x03 => {
                        (*(*(*channel).pair).slots[0]).mod_ =
                            &mut (*(*(*channel).pair).slots[0]).fbmod;
                        (*(*(*channel).pair).slots[1]).mod_ = &mut (*chip).zeromod;
                        (*(*channel).slots[0]).mod_ = &mut (*(*(*channel).pair).slots[1]).out;
                        (*(*channel).slots[1]).mod_ = &mut (*chip).zeromod;
                        (*channel).out[0] = &mut (*(*(*channel).pair).slots[0]).out;
                        (*channel).out[1] = &mut (*(*channel).slots[0]).out;
                        (*channel).out[2] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    _ => {}
                }
            } else {
                match (*channel).alg & 0x01 {
                    0x00 => {
                        (*(*channel).slots[0]).mod_ = &mut (*(*channel).slots[0]).fbmod;
                        (*(*channel).slots[1]).mod_ = &mut (*(*channel).slots[0]).out;
                        (*channel).out[0] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[1] = &mut (*chip).zeromod;
                        (*channel).out[2] = &mut (*chip).zeromod;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    0x01 => {
                        (*(*channel).slots[0]).mod_ = &mut (*(*channel).slots[0]).fbmod;
                        (*(*channel).slots[1]).mod_ = &mut (*chip).zeromod;
                        (*channel).out[0] = &mut (*(*channel).slots[0]).out;
                        (*channel).out[1] = &mut (*(*channel).slots[1]).out;
                        (*channel).out[2] = &mut (*chip).zeromod;
                        (*channel).out[3] = &mut (*chip).zeromod;
                    }
                    _ => {}
                }
            }
        }
    }

    fn set_channel_4op(&mut self, data: u8) {
        unsafe {
            let chip = self.chip();
            for bit in 0u8..6 {
                let mut chnum = bit;
                if bit >= 3 {
                    chnum += 9 - 3;
                }

                let idx = chnum as usize;
                if ((data >> bit) & 0x01) != 0 {
                    (*chip).channel[idx].chtype = ChType::Op4;
                    (*chip).channel[idx + 3].chtype = ChType::Op4_2;
                } else {
                    (*chip).channel[idx].chtype = ChType::Op2;
                    (*chip).channel[idx + 3].chtype = ChType::Op2;
                }
            }
        }
    }

    fn write_slot20(&mut self, slot_idx: usize, data: u8) {
        unsafe {
            let chip = self.chip();
            let slot = &mut self.0.borrow_mut().slot[slot_idx];
            if ((data >> 7) & 0x01) != 0 {
                slot.trem = &mut (*chip).tremolo;
            } else {
                slot.trem = &mut ((*chip).zeromod as u8);
            }
            slot.reg_vib = (data >> 6) & 0x01;
            slot.reg_type = (data >> 5) & 0x01;
            slot.reg_ksr = (data >> 4) & 0x01;
            slot.reg_mult = data & 0x0f;
        }
    }

    fn write_slot40(&mut self, slot_idx: usize, data: u8) {
        {
            let slot = &mut self.0.borrow_mut().slot[slot_idx];
            slot.reg_ksl = (data >> 6) & 0x03;
            slot.reg_tl = data & 0x3f;
        }
        self.update_envelopeKSL(slot_idx);
    }

    fn write_slot60(&mut self, slot_idx: usize, data: u8) {
        let slot = &mut self.0.borrow_mut().slot[slot_idx];
        slot.reg_ar = (data >> 4) & 0x0f;
        slot.reg_dr = data & 0x0f;
    }

    fn write_slot80(&mut self, slot_idx: usize, data: u8) {
        let slot = &mut self.0.borrow_mut().slot[slot_idx];
        slot.reg_sl = (data >> 4) & 0x0f;
        if slot.reg_sl == 0x0f {
            slot.reg_sl = 0x1f;
        }
        slot.reg_rr = data & 0x0f;
    }

    fn write_slotE0(&mut self, slot_idx: usize, data: u8) {
        let newm = self.0.borrow_mut().newm;
        let slot = &mut self.0.borrow_mut().slot[slot_idx];
        slot.reg_wf = data & 0x07;
        if newm == 0x00 {
            slot.reg_wf &= 0x03;
        }
    }

    fn write_channelA0(&mut self, ch_idx: usize, data: u8) {
        unsafe {
            let newm = self.0.borrow_mut().newm;
            let nts = self.0.borrow_mut().nts;
            let chtype = {
                let channel = &mut self.0.borrow_mut().channel[ch_idx];
                let chtype = channel.chtype;
                if newm != 0 && chtype == ChType::Op4_2 {
                    return;
                }
                channel.f_num = (channel.f_num & 0x300) | data as u16;
                channel.ksv = (channel.block << 1) | ((channel.f_num >> (0x09 - nts)) & 0x01) as u8;
                chtype
            };
            self.update_envelopeKSL(0);
            self.update_envelopeKSL(1);
            if newm != 0 && chtype == ChType::Op4 {
                {
                    let channel = &mut self.0.borrow_mut().channel[ch_idx];
                    let pair = channel.pair;
                    (*pair).f_num = channel.f_num;
                    (*pair).ksv = channel.ksv;
                }
                self.update_envelopeKSL(0);
                self.update_envelopeKSL(1);
            }
        }
    }

    fn keyon_envelope(&mut self, ch_idx: usize, slot_idx: usize, is_pair: bool, type_: Egk) {
        unsafe {
            let channel = if is_pair {
                &mut self.0.borrow_mut().channel[ch_idx] as *mut _Opl3Channel
            } else {
                self.0.borrow_mut().channel[ch_idx].pair
            };
            let slot = (*channel).slots[slot_idx];
            (*slot).key |= type_ as u8;
        }
    }

    fn keyoff_envelope(&mut self, ch_idx: usize, slot_idx: usize, is_pair: bool, type_: Egk) {
        unsafe {
            let channel = if is_pair {
                self.0.borrow_mut().channel[ch_idx].pair
            } else {
                &mut self.0.borrow_mut().channel[ch_idx]
            };
            let slot = (*channel).slots[slot_idx];
            (*slot).key &= !(type_ as u8);
        }
    }
    fn update_channel_rhythm(&mut self, data: u8) {
        unsafe {
            let chip = self.chip();
            let channel6: *mut _Opl3Channel;
            let channel7: *mut _Opl3Channel;
            let channel8: *mut _Opl3Channel;
            // u8 chnum;

            (*chip).rhy = data & 0x3f;
            if (*chip).rhy & 0x20 != 0 {
                channel6 = &mut (*chip).channel[6];
                channel7 = &mut (*chip).channel[7];
                channel8 = &mut (*chip).channel[8];
                (*channel6).out[0] = &mut (*(*channel6).slots[1]).out;
                (*channel6).out[1] = &mut (*(*channel6).slots[1]).out;
                (*channel6).out[2] = &mut (*chip).zeromod;
                (*channel6).out[3] = &mut (*chip).zeromod;
                (*channel7).out[0] = &mut (*(*channel7).slots[0]).out;
                (*channel7).out[1] = &mut (*(*channel7).slots[0]).out;
                (*channel7).out[2] = &mut (*(*channel7).slots[1]).out;
                (*channel7).out[3] = &mut (*(*channel7).slots[1]).out;
                (*channel8).out[0] = &mut (*(*channel8).slots[0]).out;
                (*channel8).out[1] = &mut (*(*channel8).slots[0]).out;
                (*channel8).out[2] = &mut (*(*channel8).slots[1]).out;
                (*channel8).out[3] = &mut (*(*channel8).slots[1]).out;
                for chnum in 6..9 {
                    (*chip).channel[chnum].chtype = ChType::Drum;
                }
                self.set_channel_alg(6, false);
                self.set_channel_alg(7, false);
                self.set_channel_alg(8, false);
                //hh
                if ((*chip).rhy & 0x01) != 0 {
                    self.keyon_envelope(7, 0, false, Egk::Drum);
                } else {
                    self.keyoff_envelope(7, 0, false, Egk::Drum);
                }
                //tc
                if ((*chip).rhy & 0x02) != 0 {
                    self.keyon_envelope(8, 1, false, Egk::Drum);
                } else {
                    self.keyoff_envelope(8, 1, false, Egk::Drum);
                }
                //tom
                if ((*chip).rhy & 0x04) != 0 {
                    self.keyon_envelope(8, 0, false, Egk::Drum);
                } else {
                    self.keyoff_envelope(8, 0, false, Egk::Drum);
                }
                //sd
                if ((*chip).rhy & 0x08) != 0 {
                    self.keyon_envelope(7, 1, false, Egk::Drum);
                } else {
                    self.keyoff_envelope(7, 1, false, Egk::Drum);
                }
                //bd
                if ((*chip).rhy & 0x10) != 0 {
                    self.keyon_envelope(6, 0, false, Egk::Drum);
                    self.keyon_envelope(6, 1, false, Egk::Drum);
                } else {
                    self.keyoff_envelope(6, 0, false, Egk::Drum);
                    self.keyoff_envelope(6, 1, false, Egk::Drum);
                }
            } else {
                for chnum in 6..9 {
                    (*chip).channel[chnum].chtype = ChType::Op2;
                    self.set_channel_alg(chnum, false);
                    self.keyoff_envelope(chnum, 0, true, Egk::Drum);
                    self.keyoff_envelope(chnum, 1, true, Egk::Drum);
                }
            }
        }
    }

    fn write_channelB0(&mut self, ch_idx: usize, data: u8) {
        unsafe {
            let newm = self.0.borrow_mut().newm;
            let nts = self.0.borrow_mut().nts;
            let chtype = {
                let channel = &mut self.0.borrow_mut().channel[ch_idx];
                let chtype = channel.chtype;
                if newm != 0 && chtype == ChType::Op4_2 {
                    return;
                }
                channel.f_num = (channel.f_num & 0xff) | (((data & 0x03) as u16) << 8);
                channel.block = (data >> 2) & 0x07;
                channel.ksv = (channel.block << 1) | ((channel.f_num >> (0x09 - nts)) & 0x01) as u8;
                chtype
            };
            self.update_envelopeKSL(0);
            self.update_envelopeKSL(1);
            if newm != 0 && chtype == ChType::Op4 {
                {
                    let channel = &mut self.0.borrow_mut().channel[ch_idx];
                    let pair = channel.pair;
                    (*pair).f_num = channel.f_num;
                    (*pair).block = channel.block;
                    (*pair).ksv = channel.ksv;
                }
                self.update_envelopeKSL(0);
                self.update_envelopeKSL(1);
            }
        }
    }

    fn keyon_channel(&mut self, ch_idx: usize) {
        unsafe {
            let channel = {
                let x: *mut _Opl3Channel = &mut self.0.borrow_mut().channel[ch_idx];
                x
            };
            if (*(*channel).chip).newm != 0 {
                if (*channel).chtype == ChType::Op4 {
                    self.keyon_envelope(ch_idx, 0, false, Egk::Norm);
                    self.keyon_envelope(ch_idx, 1, false, Egk::Norm);
                    self.keyon_envelope(ch_idx, 0, true, Egk::Norm);
                    self.keyon_envelope(ch_idx, 1, true, Egk::Norm);
                } else if (*channel).chtype == ChType::Op2 || (*channel).chtype == ChType::Drum {
                    self.keyon_envelope(ch_idx, 0, false, Egk::Norm);
                    self.keyon_envelope(ch_idx, 1, false, Egk::Norm);
                }
            } else {
                self.keyon_envelope(ch_idx, 0, false, Egk::Norm);
                self.keyon_envelope(ch_idx, 1, false, Egk::Norm);
            }
        }
    }

    fn keyoff_channel(&mut self, ch_idx: usize) {
        unsafe {
            let channel = {
                let x: *mut _Opl3Channel = &mut self.0.borrow_mut().channel[ch_idx];
                x
            };
            if (*(*channel).chip).newm != 0 {
                if (*channel).chtype == ChType::Op4 {
                    self.keyoff_envelope(ch_idx, 0, false, Egk::Norm);
                    self.keyoff_envelope(ch_idx, 1, false, Egk::Norm);
                    self.keyoff_envelope(ch_idx, 0, true, Egk::Norm);
                    self.keyoff_envelope(ch_idx, 1, true, Egk::Norm);
                } else if (*channel).chtype == ChType::Op2 || (*channel).chtype == ChType::Drum {
                    self.keyoff_envelope(ch_idx, 0, false, Egk::Norm);
                    self.keyoff_envelope(ch_idx, 1, false, Egk::Norm);
                }
            } else {
                self.keyoff_envelope(ch_idx, 0, false, Egk::Norm);
                self.keyoff_envelope(ch_idx, 1, false, Egk::Norm);
            }
        }
    }

    fn write_channelC0(&mut self, ch_idx: usize, data: u8) {
        unsafe {
            let channel = {
                let x = &mut self.0.borrow_mut().channel[ch_idx] as *mut _Opl3Channel;
                x
            };
            (*channel).fb = (data & 0x0e) >> 1;
            (*channel).con = data & 0x01;
            (*channel).alg = (*channel).con;
            if (*(*channel).chip).newm != 0 {
                if (*channel).chtype == ChType::Op4 {
                    (*(*channel).pair).alg = 0x04 | ((*channel).con << 1) | (*(*channel).pair).con;
                    (*channel).alg = 0x08;
                    self.set_channel_alg(ch_idx, true);
                } else if (*channel).chtype == ChType::Op4_2 {
                    (*channel).alg = 0x04 | ((*(*channel).pair).con << 1) | ((*channel).con);
                    (*(*channel).pair).alg = 0x08;
                    self.set_channel_alg(ch_idx, false);
                } else {
                    self.set_channel_alg(ch_idx, false);
                }
            } else {
                self.set_channel_alg(ch_idx, false);
            }
            if (*(*channel).chip).newm != 0 {
                (*channel).cha = if (data >> 4) & 0x01 != 0 { !0 } else { 0 };
                (*channel).chb = if (data >> 5) & 0x01 != 0 { !0 } else { 0 };
            } else {
                let v = !0 as u16;
                (*channel).cha = v;
                (*channel).chb = v;
            }
        }
    }

    fn clip_sample(&mut self, idx: usize) -> i16 {
        let sample = self.0.borrow_mut().mixbuff[idx];
        max(-32768, min(sample as i16, 32767))
    }

    fn calc_slotFB(&mut self, slot_idx: usize) {
        unsafe {
            let slot = &mut self.0.borrow_mut().slot[slot_idx];
            if (*slot.channel).fb != 0x00 {
                slot.fbmod = (slot.prout + slot.out) >> (0x09 - (*slot.channel).fb);
            } else {
                slot.fbmod = 0;
            }
            slot.prout = slot.out;
        }
    }

    fn calc_envelope(&mut self, slot_idx: usize) {
        unsafe {
            let slot = &mut self.0.borrow_mut().slot[slot_idx];
            let mut reset: u8 = 0;
            let sft = KSLSHIFT.get(slot.reg_ksl as usize).unwrap_or(&0);
            slot.eg_out = slot.eg_rout
                + ((slot.reg_tl as i16) << 2)
                + ((slot.eg_ksl as i16) >> *sft)
                + (*slot.trem) as i16;

            let reg_rate: u8 = if slot.key != 0 && slot.eg_gen == EnvelopeGenNum::Release {
                reset = 1;
                slot.reg_ar
            } else {
                match slot.eg_gen {
                    EnvelopeGenNum::Attack => slot.reg_ar,
                    EnvelopeGenNum::Decay => slot.reg_dr,
                    EnvelopeGenNum::Sustain => {
                        if slot.reg_type == 0 {
                            slot.reg_rr
                        } else {
                            0
                        }
                    }
                    EnvelopeGenNum::Release => slot.reg_rr,
                }
            };
            slot.pg_reset = reset as u32;
            let ks = (*slot.channel).ksv >> ((slot.reg_ksr ^ 1) << 1);
            let nonzero = reg_rate != 0;
            let rate = ks + (reg_rate << 2);
            let rate_lo = rate & 0x03;
            let mut rate_hi = rate >> 2;
            if rate_hi & 0x10 != 0 {
                rate_hi = 0x0f;
            }
            let eg_shift = rate_hi + (*slot.chip).eg_add;
            let mut shift = 0;
            if nonzero {
                if rate_hi < 12 {
                    if (*slot.chip).eg_state != 0 {
                        match eg_shift {
                            12 => shift = 1,
                            13 => shift = (rate_lo >> 1) & 0x01,
                            14 => shift = rate_lo & 0x01,
                            _ => {}
                        }
                    } else {
                        shift = (rate_hi & 0x03)
                            + EG_INCSTEP[rate_lo as usize][((*slot.chip).timer & 0x03) as usize];
                        if shift & 0x04 != 0 {
                            shift = 0x03;
                        }
                        if shift == 0 {
                            shift = (*slot.chip).eg_state;
                        }
                    }
                }
                let mut eg_rout = slot.eg_rout;
                let mut eg_inc = 0;
                let mut eg_off = 0;
                // Instant attack
                if reset != 0 && rate_hi == 0x0f {
                    eg_rout = 0x00;
                }
                // Envelope off
                if (slot.eg_rout & 0x1f8) == 0x1f8 {
                    eg_off = 1;
                }
                if slot.eg_gen != EnvelopeGenNum::Attack && reset == 0 && eg_off != 0 {
                    eg_rout = 0x1ff;
                }
                match slot.eg_gen {
                    EnvelopeGenNum::Attack => {
                        if slot.eg_rout == 0 {
                            slot.eg_gen = EnvelopeGenNum::Decay;
                        } else if slot.key != 0 && shift > 0 && rate_hi != 0x0f {
                            eg_inc = ((!slot.eg_rout) << shift) >> 4;
                        }
                    }
                    EnvelopeGenNum::Decay => {
                        if (slot.eg_rout >> 4) == slot.reg_sl as i16 {
                            slot.eg_gen = EnvelopeGenNum::Sustain;
                        } else if eg_off == 0 && reset == 0 && shift > 0 {
                            eg_inc = 1 << (shift - 1);
                        }
                    }
                    EnvelopeGenNum::Sustain | EnvelopeGenNum::Release => {
                        if eg_off == 0 && reset == 0 && shift > 0 {
                            eg_inc = 1 << (shift - 1);
                        }
                    }
                }
                slot.eg_rout = (eg_rout + eg_inc) & 0x1ff;
                // Key off
                if reset != 0 {
                    slot.eg_gen = EnvelopeGenNum::Attack;
                }
                if slot.key == 0 {
                    slot.eg_gen = EnvelopeGenNum::Release;
                }
            }
        }
    }

    fn read(&mut self) -> ReadB {
        let chip = self.chip();
        Rc::new(RefCell::new(move |_: &mut MACHINE_t, portnum| unsafe {
            if (portnum & 1) != 0 {
                return 0xFF;
            }
            //status port
            let mut ret;
            ret = if ((*chip).data4 & 0x01) != 0 {
                0x40
            } else {
                0x00
            };
            ret |= if ((*chip).data4 & 0x02) != 0 {
                0x20
            } else {
                0x00
            };
            ret | if ret != 0 { 0x80 } else { 0x00 }
        }))
    }

    fn generate_phase(&mut self, slot_idx: usize) {
        unsafe {
            let chip = self.chip();
            let slot = &mut (*chip).slot[slot_idx] as *mut _Opl3Slot;
            let mut f_num = (*(*slot).channel).f_num;

            if (*slot).reg_vib != 0 {
                let mut range = (f_num >> 7) as i16 & 7;
                let vibpos = (*(*slot).chip).vibpos;

                if (vibpos & 3) == 0 {
                    range = 0;
                } else if (vibpos & 1) != 0 {
                    range >>= 1;
                }
                range >>= (*(*slot).chip).vibshift;

                if (vibpos & 4) != 0 {
                    range = -range;
                }
                if range < 0 {
                    f_num -= range as u16
                } else {
                    f_num += range as u16
                }
            }
            let basefreq = (f_num << (*(*slot).channel).block) >> 1;
            let phase = ((*slot).pg_phase >> 9) as u16;
            if (*slot).pg_reset != 0 {
                (*slot).pg_phase = 0;
            }
            let idx = (*slot).reg_mult as usize;
            if idx >= MT.len() {
                return;
            }
            (*slot).pg_phase += ((basefreq * MT[idx] as u16) >> 1) as u32;
            // Rhythm mode
            let noise = (*chip).noise;
            (*slot).pg_phase_out = phase;

            if (*slot).slot_num == 13 {
                // hh
                (*chip).rm_hh_bit2 = ((phase >> 2) & 1) as u8;
                (*chip).rm_hh_bit3 = ((phase >> 3) & 1) as u8;
                (*chip).rm_hh_bit7 = ((phase >> 7) & 1) as u8;
                (*chip).rm_hh_bit8 = ((phase >> 8) & 1) as u8;
            }
            if (*slot).slot_num == 17 && ((*chip).rhy & 0x20) != 0 {
                // tc
                (*chip).rm_tc_bit3 = ((phase >> 3) & 1) as u8;
                (*chip).rm_tc_bit5 = ((phase >> 5) & 1) as u8;
            }
            if (*chip).rhy & 0x20 != 0 {
                let rm_xor = ((*chip).rm_hh_bit2 ^ (*chip).rm_hh_bit7)
                    | ((*chip).rm_hh_bit3 ^ (*chip).rm_tc_bit5)
                    | ((*chip).rm_tc_bit3 ^ (*chip).rm_tc_bit5);

                match (*slot).slot_num {
                    13 => {
                        // hh
                        (*slot).pg_phase_out = (rm_xor as u16) << 9;
                        if rm_xor ^ (noise & 1) as u8 != 0 {
                            (*slot).pg_phase_out |= 0xd0;
                        } else {
                            (*slot).pg_phase_out |= 0x34;
                        }
                    }
                    16 => {
                        // sd
                        (*slot).pg_phase_out = ((*chip).rm_hh_bit8 as u16) << 9
                            | (((*chip).rm_hh_bit8 as u16 ^ (noise & 1) as u16) << 8);
                    }
                    17 => {
                        // tc
                        (*slot).pg_phase_out = (rm_xor as u16) << 9 | 0x80;
                    }
                    _ => {}
                }
            }
            let n_bit = ((noise >> 14) ^ noise) & 0x01;
            (*chip).noise = (noise >> 1) | (n_bit << 22);
        }
    }

    fn generate_slot(&mut self, slot_idx: usize) {
        let slot = &mut self.0.borrow_mut().slot[slot_idx];
        if let Some(func) = ENVELOPE_SIN.get(slot.reg_wf as usize) {
            slot.out = func(slot.pg_phase_out + slot.mod_ as u16, slot.eg_out as u16);
        }
    }

    fn chip(&mut self) -> *mut _OPL3 {
        let mut ref_mut = self.0.borrow_mut();
        ref_mut.deref_mut() as *mut _OPL3
    }

    fn generate(&mut self) {
        unsafe {
            let chip = self.chip();
            let buf = &mut (*chip).samples as *mut i16;
            let buf_slice = from_raw_parts_mut(buf, 2);
            let buf: &mut [i16; 2] = buf_slice.try_into().unwrap();
            buf[1] = self.clip_sample(1);

            for i in 0usize..15 {
                self.calc_slotFB(i);
                self.calc_envelope(i);
                self.generate_phase(i);
                self.generate_slot(i);
            }

            (*chip).mixbuff[0] = 0;
            for i in 0..NUM_CHANNELS {
                let mut accm: i16 = 0;
                for k in 0..4 {
                    accm += *(*chip).channel[i].out[k];
                }
                (*chip).mixbuff[0] += (accm & (*chip).channel[i].cha as i16) as i32;
            }

            for i in 15..18 {
                self.calc_slotFB(i);
                self.calc_envelope(i);
                self.generate_phase(i);
                self.generate_slot(i);
            }

            buf[0] = self.clip_sample(0);

            for i in 18..33 {
                self.calc_slotFB(i);
                self.calc_envelope(i);
                self.generate_phase(i);
                self.generate_slot(i);
            }

            (*chip).mixbuff[1] = 0;
            for i in 0..NUM_CHANNELS {
                let mut accm: i16 = 0;
                for k in 0..4 {
                    accm += *(*chip).channel[i].out[k];
                }
                (*chip).mixbuff[1] += (accm & (*chip).channel[i].chb as i16) as i32;
            }

            for i in 33..NUM_SLOTS {
                self.calc_slotFB(i);
                self.calc_envelope(i);
                self.generate_phase(i);
                self.generate_slot(i);
            }

            if ((*chip).timer & 0x3f) == 0x3f {
                (*chip).tremolopos = ((*chip).tremolopos + 1) % 210;
            }
            if (*chip).tremolopos < 105 {
                (*chip).tremolo = (*chip).tremolopos >> (*chip).tremoloshift;
            } else {
                (*chip).tremolo = (210 - (*chip).tremolopos) >> (*chip).tremoloshift;
            }

            if ((*chip).timer & 0x3ff) == 0x3ff {
                (*chip).vibpos = ((*chip).vibpos + 1) & 7;
            }

            (*chip).timer = (*chip).timer.wrapping_add(1);

            (*chip).eg_add = 0;
            if (*chip).eg_timer != 0 {
                let mut shift: u8 = 0;
                while shift < NUM_SLOTS as u8 && (((*chip).eg_timer >> shift) & 1) == 0 {
                    shift += 1;
                }
                if shift > 12 {
                    (*chip).eg_add = 0;
                } else {
                    (*chip).eg_add = shift + 1;
                }
            }

            if (*chip).eg_timerrem != 0 || (*chip).eg_state != 0 {
                if (*chip).eg_timer == 0xfffffffff {
                    (*chip).eg_timer = 0;
                    (*chip).eg_timerrem = 1;
                } else {
                    (*chip).eg_timer = (*chip).eg_timer.wrapping_add(1);
                    (*chip).eg_timerrem = 0;
                }
            }

            (*chip).eg_state ^= 1;

            let idx = min(
                (*chip).writebuf_cur as usize,
                OPL_WRITEBUF_SIZE as usize - 1,
            );
            while (*chip).writebuf[idx].time <= (*chip).writebuf_samplecnt {
                if ((*chip).writebuf[idx].reg & 0x200) == 0 {
                    break;
                }
                (*chip).writebuf[idx].reg &= 0x1ff;
                self.write_reg((*chip).writebuf[idx].reg, (*chip).writebuf[idx].data);
                let idx = min(idx as u32 + 1, OPL_WRITEBUF_SIZE - 1);
                (*chip).writebuf_cur = idx % OPL_WRITEBUF_SIZE;
            }
            (*chip).writebuf_samplecnt += 1;
        }
    }

    fn generate_resampled(&mut self, buf: *mut i16, len: u32) {
        unsafe {
            if len != 2 {
                return;
            }
            let mut samplecnt = self.0.borrow_mut().samplecnt;
            let rateratio = self.0.borrow_mut().rateratio;
            while samplecnt >= rateratio {
                {
                    let mut ref_mut = self.0.borrow_mut();
                    ref_mut.oldsamples[0] = ref_mut.samples[0];
                    ref_mut.oldsamples[1] = ref_mut.samples[1];
                }
                self.generate();
                samplecnt -= rateratio;
            }
            let buf_slice = from_raw_parts_mut(buf, 2);
            let buf: &mut [i16; 2] = buf_slice.try_into().unwrap();
            let mut ref_mut = self.0.borrow_mut();
            if rateratio > 0 {
                buf[0] = ((ref_mut.oldsamples[0] as i32 * (rateratio - samplecnt)
                    + ref_mut.samples[0] as i32 * samplecnt)
                    / rateratio) as i16;
                buf[1] = ((ref_mut.oldsamples[1] as i32 * (rateratio - samplecnt)
                    + ref_mut.samples[1] as i32 * samplecnt)
                    / rateratio) as i16;
            }
            samplecnt += 1 << RSM_FRAC;
            ref_mut.samplecnt = samplecnt;
        }
    }

    fn reset(&mut self, samplerate: u32) {
        unsafe {
            let chip = self.chip();
            write_bytes(chip, 0, 1);
            for slotnum in 0..NUM_SLOTS {
                (*chip).slot[slotnum].chip = chip;
                (*chip).slot[slotnum].mod_ = &mut (*chip).zeromod;
                (*chip).slot[slotnum].eg_rout = 0x1ff;
                (*chip).slot[slotnum].eg_out = 0x1ff;
                (*chip).slot[slotnum].eg_gen = EnvelopeGenNum::Release;
                (*chip).slot[slotnum].trem = &mut ((*chip).zeromod as u8);
                (*chip).slot[slotnum].slot_num = slotnum as u8;
            }
            for channum in 0..NUM_CHANNELS {
                let idx = CH_SLOT[channum] as usize;
                (*chip).channel[channum].slots[0] = &mut (*chip).slot[idx];
                (*chip).channel[channum].slots[1] = &mut (*chip).slot[idx + 3];
                (*chip).slot[idx].channel = &mut (*chip).channel[channum];

                let ii = min(idx + 3, (*chip).slot.len() - 1); // I think it's necessary
                (*chip).slot[ii].channel = &mut (*chip).channel[channum];
                if (channum % 9) < 3 {
                    let kk = min(channum + 3, (*chip).channel.len() - 1); // I think it's necessary
                    (*chip).channel[channum].pair = &mut (*chip).channel[kk];
                } else if (channum % 9) < 6 {
                    (*chip).channel[channum].pair = &mut (*chip).channel[channum - 3];
                }
                (*chip).channel[channum].chip = chip;
                (*chip).channel[channum].out[0] = &mut (*chip).zeromod;
                (*chip).channel[channum].out[1] = &mut (*chip).zeromod;
                (*chip).channel[channum].out[2] = &mut (*chip).zeromod;
                (*chip).channel[channum].out[3] = &mut (*chip).zeromod;
                (*chip).channel[channum].chtype = ChType::Op2;
                (*chip).channel[channum].cha = 0xffff;
                (*chip).channel[channum].chb = 0xffff;
                (*chip).channel[channum].ch_num = channum as u8;
                self.set_channel_alg(channum, false);
            }
            (*chip).noise = 1;
            (*chip).rateratio = ((samplerate << RSM_FRAC) / 49716) as i32;
            (*chip).tremoloshift = 4;
            (*chip).vibshift = 1;
            (*chip).port = 0;
        }
    }

    fn write_reg_buffered(&mut self, v: u8) {
        unsafe {
            let chip = self.chip();
            let reg = (*chip).port;
            let buf_last = (*chip).writebuf_last as usize;
            if buf_last >= (*chip).writebuf.len() {
                return;
            }

            if ((*chip).writebuf[buf_last].reg & 0x200) != 0 {
                self.write_reg(
                    (*chip).writebuf[buf_last].reg & 0x1ff,
                    (*chip).writebuf[buf_last].data,
                );

                (*chip).writebuf_cur = (buf_last as u32 + 1) % OPL_WRITEBUF_SIZE;
                (*chip).writebuf_samplecnt = (*chip).writebuf[buf_last].time;
            }

            (*chip).writebuf[buf_last].reg = reg | 0x200;
            (*chip).writebuf[buf_last].data = v;

            let time2 = (*chip).writebuf_samplecnt;
            let time1 = (*chip).writebuf_lasttime + OPL_WRITEBUF_DELAY;
            let time1 = if time1 < time2 { time2 } else { time1 };

            (*chip).writebuf[buf_last].time = time1;
            (*chip).writebuf_lasttime = time1;
            (*chip).writebuf_last = ((*chip).writebuf_last + 1) % OPL_WRITEBUF_SIZE;
        }
    }

    fn write(&mut self) -> WriteB {
        let mut cloned = self.clone();
        Rc::new(RefCell::new(
            move |_: &mut MACHINE_t, portnum, value| match portnum {
                0x388 => cloned.0.borrow_mut().port = value as u16,
                0x389 => {
                    if cloned.0.borrow().port == 0x04 {
                        cloned.0.borrow_mut().data4 = value;
                    }
                    cloned.write_reg_buffered(value);
                }
                _ => {}
            },
        ))
    }
}

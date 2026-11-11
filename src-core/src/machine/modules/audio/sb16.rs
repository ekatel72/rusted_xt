use crate::{
    machine::{
        chipset::i8237::DmaEvent,
        modules::audio::{
            nukedopl::{Opl3, OPL2_NUM_PORTS, OPL3_NUM_PORTS, SB_OPL2_BASE_OFFSET},
            processor::{AudioProcessor, FilterMode},
        },
        PortsCalleeId, PortsPair, Timing,
    },
    types::{
        Timer, TimerCalleeId, TimerRequest, AUDIO_FRAMES_PER_VIDEO_FRAME,
        AUDIO_SAMPLES_PER_VIDEO_FRAME, DEFAULT_CPU_FREQUENCY_HZ, SAMPLE_RATE,
    },
};
use std::collections::VecDeque;

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

pub const BLASTER_INTERVAL: u64 = 22050;
pub const DEFAULT_SAMPLE_RATE: f64 = BLASTER_INTERVAL as f64 / 2.0;
const DSP_NUM_PORTS_LOW: u16 = 4;
const DSP_NUM_PORTS_HIGH: u16 = 6;
const MPU_NUM_PORTS: usize = 2;
const MIDI_RING_SIZE: usize = 2048;
const FIFO_SIZE: usize = 16;
const FIFO_R_SIZE: usize = 52;
const SIXTEENBIT: u8 = 0x01;
const STEREO: u8 = 0x02;
const SIGNED: u8 = 0x04;
const SIXTEENBIT_SIGNED: u8 = SIXTEENBIT | SIGNED;
const SIGNED_STEREO: u8 = SIGNED | STEREO;
const SIXTEENBIT_STEREO: u8 = SIXTEENBIT | STEREO;
const SIXTEENBIT_SIGNED_STEREO: u8 = SIXTEENBIT | SIGNED | STEREO;
const ADPCM2: u8 = 0x08;
const ADPCM3: u8 = 0x10;
const ADPCM4: u8 = 0x20;
const SILENCE: u8 = 0xff;

const IRQ_DMA8: u8 = 0x01;
const IRQ_DMA16: u8 = 0x02;
const IRQ_MPU: u8 = 0x04;
const IRQ_ALL: u8 = 0xff;

const CMD_FIFO_LENGTH: [i8; 256] = [
    -1, -1, -1, -1, 1, 3, -1, -1, -1, -1, -1, -1, -1, -1, 2, 1, 2, -1, -1, -1, 3, -1, 3, 3, -1, -1,
    -1, -1, 1, -1, -1, 1, -1, -1, -1, -1, 3, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 1, 1, -1,
    -1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1, 2, 3, 3, -1, -1, -1, -1, -1, 3, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 3, 3, 3, 3, -1, -1, -1, -1, -1, 1,
    -1, 1, 3, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 1, 1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, 4, -1, 4, -1, 4, -1, 4, -1, 4, -1, -1, -1, -1, -1, 4, -1, 4, -1, 4, -1, 4, -1, 4, -1, 4,
    -1, -1, -1, -1, -1, 4, -1, 1, 1, -1, 1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, -1, 2, 1, 2, 1,
    2, -1, -1, -1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 1, -1, -1, -1, -1, -1, 1, -1, -1, -1, 1,
    -1, -1, -1,
];

const PROTECTION_MAGIC: [u8; 4] = [0x96, 0xa5, 0x69, 0x5a];

// DSP write-buffer busy times, based on real hardware/emulator observations.
const WRITE_BUSY_US_D1_D3: u64 = 50; // speaker on/off
const WRITE_BUSY_US_E2: u64 = 20; // DMA identification
const WRITE_BUSY_US_OTHER: u64 = 2; // everything else

const ADPCM_2_TABLE: [u8; 12] = [0, 1, 1, 3, 2, 6, 4, 12, 8, 24, 16, 48];
const STEP_2_TABLE: [u8; 12] = [0, 2, 0, 4, 2, 6, 4, 8, 6, 10, 8, 10];
const ADPCM_3_TABLE: [u8; 20] = [
    0, 1, 2, 3, 1, 3, 5, 7, 2, 6, 10, 14, 4, 12, 20, 28, 8, 24, 40, 56,
];
const STEP_3_TABLE: [u8; 20] = [
    0, 0, 0, 4, 0, 4, 4, 8, 4, 8, 8, 12, 8, 12, 12, 16, 12, 16, 16, 16,
];
const ADPCM_4_TABLE: [u8; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 1, 3, 5, 7, 9, 11, 13, 15, 2, 6, 10, 14, 18, 22, 26, 30, 4, 12, 20, 28,
    36, 44, 52, 60,
];
const STEP_4_TABLE: [u8; 32] = [
    0, 0, 0, 0, 0, 8, 8, 8, 0, 8, 8, 8, 8, 16, 16, 16, 8, 16, 16, 16, 16, 24, 24, 24, 16, 24, 24,
    24, 24, 24, 24, 24,
];

const COPYRIGHT: &[u8] = b"COPYRIGHT (C) CREATIVE TECHNOLOGY LTD, 1992.";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DspMode {
    Idle,
    DmaActive,
    DmaDraining,
    DirectDac,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DmaDirection {
    MemoryToSb,
    SbToMemory,
}

#[derive(Default)]
pub struct BlasterReadResponse {
    pub value: u8,
    pub do_irq: bool,
    pub clear_irq: bool,
    pub irq: u8,
}

#[derive(Default)]
pub struct BlasterResponse {
    pub timer_request: Option<TimerRequest>,
    pub write_value: u8,
    pub irq: u8,
    pub do_irq: bool,
    pub needs_interval_update: bool,
    pub interval_timer_id: u32,
    pub dma_dreq_active: bool,
    pub clear_irq: bool,
    pub dma_write_value: Option<u16>,
    pub active_dmachan: Option<u8>,
}

struct Sb8DspState {
    reset_state: u8, // 0=NORMAL, 1=RESET, 2=RESET_WAIT
    rbuf_status: u8,
    wbuf_status: u8,
    fifo: [u8; FIFO_SIZE],
    fifo_r: [u8; FIFO_R_SIZE],
    fifo_ptr: u8,
    fifo_r_ptr: u8,
    version: u16,
    test_reg: u8,
    speaker_on: u8,
    dma_no_irq: bool,
    prot_count: u32,
    prot_value: i32,
    frequency: u32,
    adc_freq: u32,
    dma_length: u32,
    dma_block_size: u32,
    dma_transferred: u32,
    dma_length_raw_semantics: bool,
    adc_length: u32,
    adc_transferred: u32,
    play_length: u32,
    dma_autoinit: u8,
    data: [u8; 128],
    d_wptr: u8,
    d_rptr: u8,
    dma_timer_started: bool,
    dma_throttled: bool,
    flags: u8,
    irq_active: u8,
    adpcm_new_ref: bool,
    adpcm_ref: u8,
    adpcm_step: u8,
    adpcm_count: u8,
    write_status_busy: bool,
    last_read_byte: u8,
    write_status_busy_counter: u8,
    write_status_busy_ready_cycle: u64,
    last_write_cmd: u8,
}

impl Sb8DspState {
    fn new() -> Sb8DspState {
        Sb8DspState {
            reset_state: 0,
            rbuf_status: 0x7F,
            wbuf_status: 0x7F,
            fifo: [0; FIFO_SIZE],
            fifo_r: [0; FIFO_R_SIZE],
            fifo_ptr: 0,
            fifo_r_ptr: 0,
            version: 0,
            test_reg: 0,
            speaker_on: 0,
            dma_no_irq: false,
            prot_count: 0,
            prot_value: 0xAA,
            frequency: DEFAULT_SAMPLE_RATE as u32,
            adc_freq: 0,
            dma_length: 0,
            dma_block_size: 0,
            dma_transferred: 0,
            dma_length_raw_semantics: false,
            adc_length: 0,
            adc_transferred: 0,
            play_length: 0,
            dma_autoinit: 0,
            data: [0x80; 128],
            d_wptr: 0,
            d_rptr: 0,
            dma_timer_started: false,
            dma_throttled: false,
            flags: 0,
            irq_active: 0,
            adpcm_new_ref: false,
            adpcm_ref: 0,
            adpcm_step: 0,
            adpcm_count: 0,
            write_status_busy: false,
            last_read_byte: 0xFF,
            write_status_busy_counter: 0,
            write_status_busy_ready_cycle: 0,
            last_write_cmd: 0,
        }
    }

    pub fn set_frequency(&mut self, value: u32) {
        self.frequency = value;
    }
}

#[derive(Default)]
struct DacDevice {
    cur_val_l: f32,
    cur_val_r: f32,
    sample_buffer_l: VecDeque<f32>,
    sample_buffer_r: VecDeque<f32>,
    last_ddac_cycle: u64,
    last_ddac_val_l: f32,
    last_ddac_val_r: f32,
    cycles_per_sample: f64,
    ddac_frac: f64,
    ddac_timeout_cycle: u64,
}

impl DacDevice {
    pub fn new() -> DacDevice {
        DacDevice {
            cur_val_l: 0.0,
            cur_val_r: 0.0,
            sample_buffer_l: VecDeque::new(),
            sample_buffer_r: VecDeque::new(),
            last_ddac_cycle: 0,
            last_ddac_val_l: 0.0,
            last_ddac_val_r: 0.0,
            cycles_per_sample: DEFAULT_CPU_FREQUENCY_HZ / SAMPLE_RATE,
            ddac_frac: 0.0,
            ddac_timeout_cycle: 0,
        }
    }

    pub fn set_cpu_freq_hz(&mut self, cpu_freq_hz: u64) {
        self.cycles_per_sample = cpu_freq_hz as f64 / SAMPLE_RATE;
        self.ddac_timeout_cycle = cpu_freq_hz / 2;
    }

    pub fn write(&mut self, value_l: u32, value_r: u32) {
        let l = (value_l as i32 - 0x8000) as f32 / 32768.0;
        let r = (value_r as i32 - 0x8000) as f32 / 32768.0;
        self.cur_val_l = l;
        self.cur_val_r = r;
    }

    pub fn push_value(&mut self, value_l: u32, value_r: u32) {
        self.write(value_l, value_r);
        self.sample_buffer_l.push_back(self.cur_val_l);
        self.sample_buffer_r.push_back(self.cur_val_r);
    }

    pub fn push_dac_value(&mut self, cycle: u64, sample_l: u32, sample_r: u32) {
        self.write(sample_l, sample_r);
        let (new_l, new_r) = self.cur_val();

        if self.last_ddac_cycle != 0 && self.cycles_per_sample > 0.0 {
            let elapsed_cycles = cycle.saturating_sub(self.last_ddac_cycle);
            let exact = elapsed_cycles as f64 / self.cycles_per_sample;
            self.ddac_frac += exact;
            let num_samples = self.ddac_frac as usize;
            self.ddac_frac -= num_samples as f64;

            if num_samples > 0 {
                let step_l = (new_l - self.last_ddac_val_l) / num_samples as f32;
                let step_r = (new_r - self.last_ddac_val_r) / num_samples as f32;
                for i in 0..num_samples {
                    self.sample_buffer_l
                        .push_back(self.last_ddac_val_l + step_l * i as f32);
                    self.sample_buffer_r
                        .push_back(self.last_ddac_val_r + step_r * i as f32);
                }
            } else {
                self.sample_buffer_l.push_back(new_l);
                self.sample_buffer_r.push_back(new_r);
                self.ddac_frac -= 1.0;
            }
        }

        self.last_ddac_cycle = cycle;
        self.last_ddac_val_l = new_l;
        self.last_ddac_val_r = new_r;
    }

    pub fn drain_samples(&mut self) -> (Vec<f32>, Vec<f32>) {
        if self.sample_buffer_l.is_empty() {
            return (
                vec![0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME],
                vec![0.0f32; AUDIO_FRAMES_PER_VIDEO_FRAME],
            );
        }
        (
            std::mem::take(&mut self.sample_buffer_l)
                .into_iter()
                .collect(),
            std::mem::take(&mut self.sample_buffer_r)
                .into_iter()
                .collect(),
        )
    }

    pub fn reset_ddac_state(&mut self, curr_cycles: u64) {
        self.last_ddac_cycle = curr_cycles;
        self.last_ddac_val_l = 0.0;
        self.last_ddac_val_r = 0.0;
    }

    pub fn flush_ddac(&mut self, current_cycle: u64) {
        if self.last_ddac_cycle == 0 || self.cycles_per_sample == 0.0 {
            return;
        }
        let elapsed_cycles = current_cycle.saturating_sub(self.last_ddac_cycle);
        let exact = elapsed_cycles as f64 / self.cycles_per_sample;
        self.ddac_frac += exact;
        let num_samples = self.ddac_frac as usize;
        self.ddac_frac -= num_samples as f64;

        if self.sample_buffer_l.len() < AUDIO_FRAMES_PER_VIDEO_FRAME {
            for _ in 0..num_samples {
                self.sample_buffer_l.push_back(self.last_ddac_val_l);
                self.sample_buffer_r.push_back(self.last_ddac_val_r);
            }
        }
    }

    pub fn clear_buffers(&mut self) {
        self.sample_buffer_l.clear();
        self.sample_buffer_r.clear();
        self.ddac_frac = 0.0;
    }

    pub fn cur_val(&self) -> (f32, f32) {
        (self.cur_val_l, self.cur_val_r)
    }

    pub fn ddac_timeout(&self, curr_cycles: u64) -> bool {
        curr_cycles.saturating_sub(self.last_ddac_cycle) > self.ddac_timeout_cycle
    }

    pub fn reset_cur_val(&mut self) {
        self.cur_val_l = 0.0;
        self.cur_val_r = 0.0;
    }
}

pub struct SbDevice {
    dsp: Sb8DspState,
    dsp_mode: DspMode,
    dma_direction: DmaDirection,
    dack_out: u8,
    is_onebyte_midi: bool,
    is_uart_midi: bool,
    is_uart_irq: bool,
    is_mpu_midi: bool,
    rx_waiting: i32,
    tx_waiting: i32,
    recvring: [u8; MIDI_RING_SIZE],
    xmitring: [u8; MIDI_RING_SIZE],
    xmit_read: usize,
    xmit_write: usize,
    recv_read: usize,
    recv_write: usize,
    tx_busy: bool,
    dac: DacDevice,
    irq: u8,
    dmachan: u8,
    dma16chan: u8,
    dma16bit: bool,
    dma_masked: [bool; 8],
    timer_id: u32,
    dreq_8bit: bool,
    dreq_16bit: bool,
    sb_base: u16,
    mpu_base: u16,
    direct_dac_last_update_cycle: u64,
    processor: AudioProcessor,
    opl3: Opl3,
}

impl SbDevice {
    pub fn new() -> SbDevice {
        SbDevice {
            dsp: Sb8DspState::new(),
            dsp_mode: DspMode::Idle,
            dma_direction: DmaDirection::MemoryToSb,
            dack_out: 0,
            is_onebyte_midi: false,
            is_uart_midi: false,
            is_uart_irq: false,
            is_mpu_midi: false,
            rx_waiting: 0,
            tx_waiting: 0,
            recvring: [0; MIDI_RING_SIZE],
            xmitring: [0; MIDI_RING_SIZE],
            xmit_read: 0,
            xmit_write: 0,
            recv_read: 0,
            recv_write: 0,
            tx_busy: false,
            dac: DacDevice::new(),
            irq: 5,
            dmachan: 0,
            dma16chan: 0,
            dma16bit: false,
            dma_masked: [false; 8],
            timer_id: 0,
            dreq_8bit: false,
            dreq_16bit: false,
            sb_base: 0x220,
            mpu_base: 0x330,
            direct_dac_last_update_cycle: 0,
            processor: AudioProcessor::new(),
            opl3: Opl3::new(),
        }
    }

    pub fn init(
        &mut self,
        timing: &mut Timing,
        dma: u8,
        dma16: u8,
        irq: u8,
        sb_base_port: Option<u16>,
        mpu_base_port: Option<u16>,
        has_opl: bool,
        has_dsp: bool,
    ) {
        if let Some(base) = sb_base_port {
            self.sb_base = base;
        }
        if let Some(base) = mpu_base_port {
            self.mpu_base = base;
        }
        self.processor.init(true, has_opl, has_dsp);
        if has_opl {
            self.opl3.init(sb_base_port);
        }

        if has_dsp {
            self.dmachan = dma;
            self.dma16chan = dma16;
            self.irq = irq;
            self.dma16bit = dma16 >= 5 && dma16 <= 7;
            self.dsp.version = 0x0405; // SB16 DSP version
            self.processor.set_irq_setup(SbDevice::irq_to_magic(irq));
            let mut dma81 = 0u8;
            if dma < 4 {
                dma81 |= 1 << dma;
            }
            if dma16 >= 5 && dma16 <= 7 {
                dma81 |= 1 << dma16;
            }
            self.processor.set_dma_setup(dma81);
            let timer = Timer {
                interval: BLASTER_INTERVAL,
                previous: 0,
                callee_id: TimerCalleeId::Blaster,
                enabled: false,
                hz: 0,
            };
            let timer_id = timing.add_timer(timer);
            self.timer_id = timer_id;
            self.dsp_mode = DspMode::Idle;
            self.dac.set_cpu_freq_hz(timing.freq());
            self.direct_dac_last_update_cycle = 0;
        }
    }

    pub fn dsp_port_ranges(base: u16) -> ((PortsPair, PortsPair), (PortsPair, PortsPair)) {
        let start: u16 = base + OPL3_NUM_PORTS as u16;
        let range = start..(start + DSP_NUM_PORTS_LOW);
        let read8_pair1: PortsPair = (range.clone(), PortsCalleeId::BlasterRead1);
        let write8_pair1: PortsPair = (range, PortsCalleeId::BlasterWrite1);
        let start: u16 = base + (SB_OPL2_BASE_OFFSET + OPL2_NUM_PORTS as u16);
        let range = start..(start + DSP_NUM_PORTS_HIGH);
        let read8_pair2: PortsPair = (range.clone(), PortsCalleeId::BlasterRead2);
        let write8_pair2: PortsPair = (range, PortsCalleeId::BlasterWrite2);
        ((read8_pair1, write8_pair1), (read8_pair2, write8_pair2))
    }

    pub fn mpu_port_ranges(base: u16) -> (PortsPair, PortsPair) {
        let start: u16 = base as u16;
        let range = start..(start + MPU_NUM_PORTS as u16);
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::Mpu401Read);
        let write8_pair: PortsPair = (range, PortsCalleeId::Mpu401Write);
        (read8_pair, write8_pair)
    }

    pub fn opl3_read(&mut self, portnum: u16) -> u8 {
        self.opl3.read(portnum)
    }

    pub fn opl3_write(&mut self, portnum: u16, value: u8) {
        self.opl3.write(portnum, value);
    }

    pub fn update_opl3_timer(&mut self, cpu_cycles: u64, cpu_freq_hz: u64) {
        self.opl3.update_timer(cpu_cycles, cpu_freq_hz);
    }

    pub fn read(&mut self, portnum: u16, cycles: u64) -> BlasterReadResponse {
        let base = self.sb_base;
        match portnum {
            p if p == base + 0x04 || p == base + 0x05 => {
                let offset = portnum - (base + 0x04);
                self.read_mixer(offset)
            }
            p if p == base + 0x06 || p == base + 0x07 => {
                let offset = portnum - (base + 0x06);
                self.read_dsp_reset(offset)
            }
            p if p == base + 0x0A || p == base + 0x0B => {
                let offset = portnum - (base + 0x0A);
                self.read_dsp_data(offset)
            }
            p if p == base + 0x0C || p == base + 0x0D => {
                let offset = portnum - (base + 0x0C);
                self.read_dsp_wbuf_status(offset, cycles)
            }
            p if p == base + 0x0E || p == base + 0x0F => {
                let offset = portnum - (base + 0x0E);
                self.read_dsp_rbuf_status(offset)
            }
            _ => {
                log::info!("Soundblaster read from unmapped port {:04X}", portnum);
                BlasterReadResponse {
                    value: 0xFF,
                    ..Default::default()
                }
            }
        }
    }

    pub fn write(&mut self, portnum: u16, value: u8, cycles: u64) -> Option<BlasterResponse> {
        let base = self.sb_base;
        match portnum {
            p if p == base + 0x04 || p == base + 0x05 => {
                let offset = portnum - (base + 0x04);
                self.write_mixer(offset, value)
            }
            p if p == base + 0x06 || p == base + 0x07 => {
                let offset = portnum - (base + 0x06);
                self.write_dsp_reset(offset, value)
            }
            p if p == base + 0x0A || p == base + 0x0B => {
                let offset = portnum - (base + 0x0A);
                self.write_dsp_data(offset, value)
            }
            p if p == base + 0x0C || p == base + 0x0D => {
                let offset = portnum - (base + 0x0C);
                self.write_dsp_cmd(offset, value, cycles)
            }
            p if p == base + 0x0E || p == base + 0x0F => {
                let offset = portnum - (base + 0x0E);
                self.write_dsp_rbuf_status(offset, value)
            }
            _ => {
                log::info!("Soundblaster write to unmapped port {:04X}", portnum);
                None
            }
        }
    }

    pub fn read_mpu401(&mut self, portnum: u16) -> BlasterReadResponse {
        let mut res = self.irq_w(0, IRQ_MPU as i32);
        let offset = portnum - self.mpu_base;
        if offset == 0 {
            res.value = self.recvring[self.recv_read];
            self.recv_read += 1;
            if self.recv_read >= MIDI_RING_SIZE {
                self.recv_read = 0;
            }
            if self.rx_waiting != 0 {
                self.rx_waiting -= 1;
            }
        } else {
            res.value = 0;
            if self.tx_waiting >= MIDI_RING_SIZE as i32 {
                res.value |= 0x40;
            }
            if self.rx_waiting == 0 {
                res.value |= 0x80;
            }
        }
        res
    }

    pub fn write_mpu401(&mut self, portnum: u16, value: u8) {
        let offset = portnum - self.mpu_base;
        if offset == 1 {
            match value {
                0xFF => {
                    self.push_mpu401_response(0xFE);
                }
                0x3F => {
                    self.push_mpu401_response(0xFE);
                }
                _ => {}
            }
        }
    }

    pub fn tick(&mut self) -> BlasterResponse {
        let mut response = BlasterResponse::default();
        match self.dsp.flags {
            0 => {
                let rptr = self.dsp.d_rptr as usize;
                let sample = (self.dsp.data[rptr] as u32) << 8;
                self.dac.push_value(sample, sample);
                self.dsp.data[rptr] = 0x80;
                self.dsp.d_rptr += 1;
            }
            SIGNED => {
                let rptr = self.dsp.d_rptr as usize;
                let sample = (self.dsp.data[rptr] as u32 ^ 0x80) << 8;
                self.dac.push_value(sample, sample);
                self.dsp.data[rptr] = 0x00;
                self.dsp.d_rptr += 1;
            }
            STEREO => {
                let rptr = self.dsp.d_rptr as usize;
                let lsample = (self.dsp.data[rptr] as u32) << 8;
                self.dsp.data[rptr] = 0x80;
                let next_idx = (rptr + 1) & 0x7F;
                let rsample = (self.dsp.data[next_idx] as u32) << 8;
                self.dac.push_value(lsample, rsample);
                self.dsp.data[next_idx] = 0x80;
                self.dsp.d_rptr += 2;
            }
            SIGNED_STEREO => {
                let rptr = self.dsp.d_rptr as usize;
                let lsample = (self.dsp.data[rptr] as u32 ^ 0x80) << 8;
                self.dsp.data[rptr] = 0x00;
                let next_idx = (rptr + 1) & 0x7F;
                let rsample = (self.dsp.data[next_idx] as u32 ^ 0x80) << 8;
                self.dac.push_value(lsample, rsample);
                self.dsp.data[next_idx] = 0x00;
                self.dsp.d_rptr += 2;
            }
            SIXTEENBIT => {
                let rptr = self.dsp.d_rptr as usize;
                let next_idx = (rptr + 1) & 0x7F;
                let sample = self.dsp.data[rptr] as u32 | ((self.dsp.data[next_idx] as u32) << 8);
                self.dac.push_value(sample, sample);
                self.dsp.data[rptr] = 0x80;
                self.dsp.data[next_idx] = 0x80;
                self.dsp.d_rptr += 2;
            }
            SIXTEENBIT_SIGNED => {
                let rptr = self.dsp.d_rptr as usize;
                let next_idx = (rptr + 1) & 0x7F;
                let sample_i16 =
                    (self.dsp.data[rptr] as i16) | ((self.dsp.data[next_idx] as i16) << 8);
                let sample = (sample_i16 as i32 + 32768) as u32;
                self.dac.push_value(sample, sample);
                self.dsp.data[rptr] = 0x00;
                self.dsp.data[next_idx] = 0x00;
                self.dsp.d_rptr += 2;
            }
            SIXTEENBIT_STEREO => {
                let rptr = self.dsp.d_rptr as usize;
                let next_idx = (rptr + 1) & 0x7F;
                let lsample = self.dsp.data[rptr] as u32 | ((self.dsp.data[next_idx] as u32) << 8);
                let next2_idx = (rptr + 2) & 0x7F;
                let next3_idx = (rptr + 3) & 0x7F;
                let rsample =
                    self.dsp.data[next2_idx] as u32 | ((self.dsp.data[next3_idx] as u32) << 8);
                self.dac.push_value(lsample, rsample);
                self.dsp.data[rptr] = 0x80;
                self.dsp.data[next_idx] = 0x80;
                self.dsp.data[next2_idx] = 0x80;
                self.dsp.data[next3_idx] = 0x80;
                self.dsp.d_rptr += 4;
            }
            SIXTEENBIT_SIGNED_STEREO => {
                let rptr = self.dsp.d_rptr as usize;
                let next_idx = (rptr + 1) & 0x7F;
                let lsample_i16 =
                    (self.dsp.data[rptr] as i16) | ((self.dsp.data[next_idx] as i16) << 8);
                let lsample = (lsample_i16 as i32 + 32768) as u32;
                let next2_idx = (rptr + 2) & 0x7F;
                let next3_idx = (rptr + 3) & 0x7F;
                let rsample_i16 =
                    (self.dsp.data[next2_idx] as i16) | ((self.dsp.data[next3_idx] as i16) << 8);
                let rsample = (rsample_i16 as i32 + 32768) as u32;
                self.dac.push_value(lsample, rsample);
                self.dsp.data[rptr] = 0x00;
                self.dsp.data[next_idx] = 0x00;
                self.dsp.data[next2_idx] = 0x00;
                self.dsp.data[next3_idx] = 0x00;
                self.dsp.d_rptr += 4;
            }
            ADPCM2 => {
                if self.dsp.adpcm_new_ref {
                    let rptr = self.dsp.d_rptr as usize;
                    self.dsp.adpcm_ref = self.dsp.data[rptr];
                    self.dsp.d_rptr += 1;
                    self.dsp.adpcm_new_ref = false;
                    let v = (self.dsp.adpcm_ref as u32) << 8;
                    self.dac.write(v, v);
                }
                let lsample = self.dsp.data[self.dsp.d_rptr as usize];
                let cnt = self.dsp.adpcm_count;
                self.dsp.adpcm_count += 1;
                match cnt {
                    0 => {
                        self.decode_adpcm(lsample >> 6, 2);
                    }
                    1 => {
                        self.decode_adpcm((lsample >> 4) & 3, 2);
                    }
                    2 => {
                        self.decode_adpcm((lsample >> 2) & 3, 2);
                    }
                    3 => {
                        self.decode_adpcm(lsample & 3, 2);
                        let rptr = self.dsp.d_rptr as usize;
                        self.dsp.data[rptr] = 0x80;
                        self.dsp.d_rptr += 1;
                        self.dsp.adpcm_count = 0;
                    }
                    _ => {}
                }
            }
            ADPCM3 => {
                if self.dsp.adpcm_new_ref {
                    let rptr = self.dsp.d_rptr as usize;
                    self.dsp.adpcm_ref = self.dsp.data[rptr];
                    self.dsp.d_rptr += 1;
                    self.dsp.adpcm_new_ref = false;
                    let v = (self.dsp.adpcm_ref as u32) << 8;
                    self.dac.write(v, v);
                }
                let lsample = self.dsp.data[self.dsp.d_rptr as usize];
                let cnt = self.dsp.adpcm_count;
                self.dsp.adpcm_count += 1;
                match cnt {
                    0 => {
                        self.decode_adpcm(lsample >> 5, 3);
                    }
                    1 => {
                        self.decode_adpcm((lsample >> 2) & 7, 3);
                    }
                    2 => {
                        self.decode_adpcm(((lsample & 2) << 1) | (lsample & 1), 3);
                        let rptr = self.dsp.d_rptr as usize;
                        self.dsp.data[rptr] = 0x80;
                        self.dsp.d_rptr += 1;
                        self.dsp.adpcm_count = 0;
                    }
                    _ => {}
                }
            }
            ADPCM4 => {
                if self.dsp.adpcm_new_ref {
                    let rptr = self.dsp.d_rptr as usize;
                    self.dsp.adpcm_ref = self.dsp.data[rptr];
                    self.dsp.d_rptr += 1;
                    self.dsp.adpcm_new_ref = false;
                    let v = (self.dsp.adpcm_ref as u32) << 8;
                    self.dac.write(v, v);
                }
                let lsample = self.dsp.data[self.dsp.d_rptr as usize];
                let cnt = self.dsp.adpcm_count;
                self.dsp.adpcm_count += 1;
                match cnt {
                    0 => {
                        self.decode_adpcm(lsample >> 4, 4);
                    }
                    1 => {
                        self.decode_adpcm(lsample & 15, 4);
                        let rptr = self.dsp.d_rptr as usize;
                        self.dsp.data[rptr] = 0x80;
                        self.dsp.d_rptr += 1;
                        self.dsp.adpcm_count = 0;
                    }
                    _ => {}
                }
            }
            SILENCE => {
                self.dsp.play_length -= 1;
                let len = self.dsp.play_length;
                if len == 0 {
                    self.irq_w(1, IRQ_DMA8 as i32);
                }
            }
            _ => {
                log::info!("SB: unimplemented sample type {:02X}", self.dsp.flags);
            }
        }
        self.dsp.d_rptr %= 128;

        if self.dsp.dma_throttled && self.dsp.d_rptr == self.dsp.d_wptr {
            if (self.dsp.flags & SIXTEENBIT) != 0 {
                self.dreq_16bit = true;
            } else {
                self.dreq_8bit = true;
            }
            self.dsp.dma_throttled = false;
        }

        let is_16bit = (self.dsp.flags & SIXTEENBIT) != 0;
        let active_dmachan = if is_16bit {
            self.dma16chan
        } else {
            self.dmachan
        };
        let chan = active_dmachan as usize;
        let masked = if chan < self.dma_masked.len() {
            self.dma_masked[chan]
        } else {
            true
        };
        response.dma_dreq_active = if is_16bit {
            self.dreq_16bit && !masked
        } else {
            self.dreq_8bit && !masked
        };
        response
    }

    pub fn drain_mixed_samples(&mut self, cpu_cycles: u64, speaker_samples: Vec<f32>) -> Vec<f32> {
        let dsp = self.drain_dsp_output(cpu_cycles);
        let mut fm = vec![0.0f32; AUDIO_SAMPLES_PER_VIDEO_FRAME];
        if self.processor.has_opl() {
            self.opl3.generate_stream(&mut fm);
        }
        let mode = match self.dsp_mode {
            DspMode::Idle => FilterMode::None,
            DspMode::DirectDac => FilterMode::DirectDac,
            _ => FilterMode::Dma,
        };
        self.processor
            .process_final_output(dsp, fm, speaker_samples, mode)
    }

    pub fn dack_w(&mut self, data: u8, is_last_transfer: bool) -> BlasterResponse {
        let mut res = BlasterResponse::default();

        let write_value = if self.dma_direction == DmaDirection::SbToMemory {
            self.dsp.dma_transferred += 1;
            Some(self.dack_out as u16)
        } else {
            self.dsp.data[self.dsp.d_wptr as usize] = data;
            self.dsp.d_wptr = (self.dsp.d_wptr + 1) % 128;

            if self.dsp.d_wptr == self.dsp.d_rptr {
                self.dreq_8bit = false;
                self.dsp.dma_throttled = true;
            }
            self.dsp.dma_transferred += 1;
            None
        };
        res.dma_write_value = write_value;

        let is_last = is_last_transfer
            || if self.dsp.dma_length_raw_semantics {
                self.dsp.dma_transferred > self.dsp.dma_length
            } else {
                self.dsp.dma_transferred >= self.dsp.dma_length
            };
        if is_last {
            self.dreq_8bit = false;
            if self.dsp.dma_autoinit != 0 {
                self.dsp.dma_transferred = 0;
                if !self.dsp.dma_throttled {
                    self.dreq_8bit = true;
                }
            } else {
                let mode = if self.dsp.dma_length == 0 {
                    DspMode::Idle
                } else {
                    DspMode::DmaDraining
                };
                self.set_dsp_mode(mode, 0);
                res.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: self.timer_id,
                });
            }
            if !self.dsp.dma_no_irq {
                self.irq_w(1, IRQ_DMA8 as i32);
                res.irq = self.irq;
                res.do_irq = true;
            }
        }
        res.dma_dreq_active = self.dreq_8bit;
        res
    }

    pub fn dack16_w(&mut self, data: u16, is_last_transfer: bool) -> BlasterResponse {
        let mut response = BlasterResponse::default();

        let write_value = if self.dma_direction == DmaDirection::SbToMemory {
            self.dsp.dma_transferred += 2;
            Some(self.dack_out as u16)
        } else {
            let wptr = self.dsp.d_wptr as usize;
            self.dsp.data[wptr] = (data & 0xff) as u8;
            self.dsp.data[(wptr + 1) & 0x7F] = ((data >> 8) & 0xff) as u8;
            self.dsp.d_wptr = (self.dsp.d_wptr + 2) & 0x7F;
            if self.dsp.d_wptr == self.dsp.d_rptr {
                self.dreq_16bit = false;
                self.dsp.dma_throttled = true;
            }
            self.dsp.dma_transferred += 2;
            None
        };
        response.dma_write_value = write_value;

        let is_last = is_last_transfer
            || if self.dsp.dma_length_raw_semantics {
                self.dsp.dma_transferred > self.dsp.dma_length
            } else {
                self.dsp.dma_transferred >= self.dsp.dma_length
            };
        if is_last {
            self.dreq_16bit = false;
            if self.dsp.dma_autoinit != 0 {
                self.dsp.dma_transferred = 0;
                if !self.dsp.dma_throttled {
                    self.dreq_16bit = true;
                }
            } else {
                let mode = if self.dsp.dma_length == 0 {
                    DspMode::Idle
                } else {
                    DspMode::DmaDraining
                };
                self.set_dsp_mode(mode, 0);
                response.timer_request = Some(TimerRequest {
                    enabled: false,
                    id: self.timer_id,
                });
            }
            if !self.dsp.dma_no_irq {
                self.irq_w(1, IRQ_DMA16 as i32);
                response.irq = self.irq;
                response.do_irq = true;
            }
        }
        response.dma_dreq_active = self.dreq_16bit;
        response
    }

    pub fn handle_dma_event(&mut self, event: DmaEvent, cycles: u64) {
        let _ = cycles;
        match event {
            DmaEvent::ReachedTc(ch) => {
                let active_ch = if self.dma16bit {
                    self.dma16chan
                } else {
                    self.dmachan
                };
                if ch != active_ch {
                    return;
                }
                if self.dsp.dma_autoinit != 0 {
                    self.dsp.dma_transferred = 0;
                    if !self.dsp.dma_throttled {
                        self.dreq_8bit = true;
                    }
                } else {
                    self.dreq_8bit = false;
                    if !self.dsp.dma_no_irq {
                        self.irq_w(1, IRQ_DMA8 as i32);
                    }
                }
            }
            DmaEvent::Masked(ch) => {
                let active_ch = if self.dma16bit {
                    self.dma16chan
                } else {
                    self.dmachan
                };
                if ch != active_ch {
                    return;
                }
                self.dreq_8bit = false;
                self.dreq_16bit = false;
                if self.dsp_mode == DspMode::DmaActive {
                    self.set_dsp_mode(DspMode::DmaDraining, 0);
                }
            }
            DmaEvent::Unmasked(ch) => {
                let active_ch = if self.dma16bit {
                    self.dma16chan
                } else {
                    self.dmachan
                };
                if ch != active_ch {
                    return;
                }
                if self.dsp_mode == DspMode::DmaDraining || self.dsp_mode == DspMode::DmaActive {
                    if !self.dsp.dma_throttled {
                        if self.dma16bit {
                            self.dreq_16bit = true;
                        } else {
                            self.dreq_8bit = true;
                        }
                    }
                }
            }
        }
    }

    pub fn samplerate(&self) -> f64 {
        self.dsp.frequency as f64
    }

    pub fn dmachan(&self) -> u8 {
        self.dmachan
    }

    pub fn dma16chan(&self) -> u8 {
        self.dma16chan
    }

    pub fn dma16bit(&self) -> bool {
        self.dma16bit
    }

    pub fn dma_direction(&self) -> DmaDirection {
        self.dma_direction
    }

    pub fn stereo(&self) -> bool {
        (self.dsp.flags & STEREO) != 0
    }

    pub fn set_dma_masked(&mut self, ch: u8, masked: bool) {
        self.dma_masked[ch as usize] = masked;
    }

    pub fn dreq_8bit(&self) -> bool {
        self.dreq_8bit
    }

    pub fn dreq_16bit(&self) -> bool {
        self.dreq_16bit
    }

    /// Returns the DMA channel that currently has an active DREQ.
    /// 16-bit channels are preferred only when a 16-bit DREQ is actually
    pub fn active_dmachan(&self) -> u8 {
        if self.dreq_16bit && self.dma16bit && self.dma16chan >= 5 && self.dma16chan <= 7 {
            self.dma16chan
        } else if self.dreq_8bit {
            self.dmachan
        } else if self.dma16bit && self.dma16chan >= 5 && self.dma16chan <= 7 {
            self.dma16chan
        } else {
            self.dmachan
        }
    }

    fn drain_dsp_output(&mut self, cpu_cycles: u64) -> Vec<f32> {
        if !self.processor.has_dsp() {
            return vec![0.0f32; AUDIO_SAMPLES_PER_VIDEO_FRAME];
        }
        if self.dsp_mode == DspMode::DirectDac {
            if self.dac.ddac_timeout(cpu_cycles) {
                self.set_dsp_mode(DspMode::Idle, cpu_cycles);
                return vec![0.0f32; AUDIO_SAMPLES_PER_VIDEO_FRAME];
            }
            self.dac.flush_ddac(cpu_cycles);
        }
        let (lbuf, rbuf) = self.dac.drain_samples();

        if self.dsp_mode == DspMode::DmaDraining && self.dac.sample_buffer_l.is_empty() {
            self.set_dsp_mode(DspMode::Idle, 0);
        }

        let count = lbuf.len();
        let mut out = Vec::with_capacity(count * 2);
        for i in 0..count {
            let (cur_l, cur_r) = self.dac.cur_val();
            let l = lbuf.get(i).copied().unwrap_or(cur_l);
            let r = rbuf.get(i).copied().unwrap_or(cur_r);
            out.push(l);
            out.push(r);
        }
        self.direct_dac_last_update_cycle = cpu_cycles;
        out
    }

    fn read_mixer(&mut self, offset: u16) -> BlasterReadResponse {
        let mut res = BlasterReadResponse::default();
        res.value = if offset == 0 {
            self.processor.mixer_status()
        } else {
            match self.processor.mixer_status() {
                0x82 => self.dsp.irq_active | 0x20,
                _ => self.processor.mixer_data(),
            }
        };
        res
    }

    fn write_mixer(&mut self, offset: u16, data: u8) -> Option<BlasterResponse> {
        if offset == 0 {
            self.processor.write_mixer_data(data, self.dsp.irq_active);
            return None;
        }
        match self.processor.update_mixer_status(data) {
            Some(0x80) => {
                if (data & 0x01) != 0 {
                    self.irq = 2;
                }
                if (data & 0x02) != 0 {
                    self.irq = 5;
                }
                if (data & 0x04) != 0 {
                    self.irq = 7;
                }
                if (data & 0x08) != 0 {
                    self.irq = 10;
                }
                let m = Self::irq_to_magic(self.irq);
                self.processor.set_irq_setup(m);
                self.processor.set_mixer_data(m);
            }
            Some(0x81) => {
                if (data & 0x01) != 0 {
                    self.dmachan = 0;
                } else if (data & 0x02) != 0 {
                    self.dmachan = 1;
                } else if (data & 0x08) != 0 {
                    self.dmachan = 3;
                }

                self.dma16chan = 4;
                if (data & 0x20) != 0 {
                    self.dma16chan = 5;
                } else if (data & 0x40) != 0 {
                    self.dma16chan = 6;
                } else if (data & 0x80) != 0 {
                    self.dma16chan = 7;
                }

                self.dma16bit = self.dma16chan >= 5 && self.dma16chan <= 7;

                let mut dma81 = 0u8;
                if self.dmachan < 4 {
                    dma81 |= 1 << self.dmachan;
                }
                if self.dma16chan >= 5 && self.dma16chan <= 7 {
                    dma81 |= 1 << self.dma16chan;
                }
                self.processor.set_dma_setup(dma81);
                self.processor.set_mixer_data(dma81);
            }
            _ => {}
        }
        None
    }

    fn read_dsp_reset(&mut self, offset: u16) -> BlasterReadResponse {
        let mut res = BlasterReadResponse::default();
        res.value = if offset != 0 {
            0xff
        } else {
            log::info!("Soundblaster DSP Reset port undocumented read");
            0xff
        };
        res
    }

    fn write_dsp_reset(&mut self, offset: u16, data: u8) -> Option<BlasterResponse> {
        if offset != 0 {
            return None;
        }
        let mut irq_res = BlasterReadResponse::default();
        if !self.is_uart_midi {
            if (data & 1) != 0 && self.dsp.reset_state != 1 {
                // Enter RESET state (equivalent to 86Box sb_dsp_reset + state=RESET)
                self.dsp.fifo_ptr = 0;
                self.dsp.fifo_r_ptr = 0;
                for i in 0..15 {
                    self.dsp.fifo[i] = 0;
                    self.dsp.fifo_r[i] = 0;
                }
                self.dsp.reset_state = 1;
                self.drq_w(0);
                self.dsp.dma_autoinit = 0;
                irq_res = self.irq_w(0, IRQ_ALL as i32);
                self.dsp.d_rptr = 0;
                self.dsp.d_wptr = 0;
                self.dsp.dma_throttled = false;
                self.dsp.dma_timer_started = false;
                self.dsp.write_status_busy_counter = 0;
                self.dsp.write_status_busy_ready_cycle = 0;
                self.direct_dac_last_update_cycle = 0;
                self.dsp.dma_length = 0;
                self.dsp.dma_block_size = 0;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 0;
                self.dsp.prot_count = 0;
                self.dsp.prot_value = 0xAA;
                self.dsp.speaker_on = 0;
                self.dsp.flags = 0;
                self.dsp.irq_active = 0;
                self.dsp.adpcm_count = 0;
                self.dsp.adpcm_new_ref = false;
                self.set_dsp_mode(DspMode::Idle, 0);
                self.dac.reset_ddac_state(0);
            } else if (data & 1) == 0 && self.dsp.reset_state == 1 {
                // Transition to RESET_WAIT and push 0xAA
                self.dsp.reset_state = 2;
                self.dsp.fifo_r_ptr = 0;
                for i in 0..15 {
                    self.dsp.fifo_r[i] = 0;
                }
                self.push_fifo_r(0xaa);
            }
        }

        self.is_onebyte_midi = false;
        self.is_uart_midi = false;
        self.is_uart_irq = false;
        self.is_mpu_midi = false;
        self.tx_busy = false;
        self.xmit_read = 0;
        self.xmit_write = 0;
        self.recv_read = 0;
        self.recv_write = 0;
        self.rx_waiting = 0;
        self.tx_waiting = 0;
        Some(BlasterResponse {
            timer_request: Some(TimerRequest {
                enabled: false,
                id: self.timer_id,
            }),
            irq: irq_res.irq,
            clear_irq: irq_res.clear_irq,
            ..Default::default()
        })
    }

    fn read_dsp_data(&mut self, offset: u16) -> BlasterReadResponse {
        let mut res = BlasterReadResponse::default();
        if offset != 0 {
            res.value = 0xff;
            return res;
        }
        res.value = if self.is_uart_midi {
            let rv: u8 = self.recvring[self.recv_read];
            self.recv_read += 1;
            if self.recv_read >= MIDI_RING_SIZE {
                self.recv_read = 0;
            }
            if self.rx_waiting != 0 {
                self.rx_waiting -= 1;
            }
            rv
        } else {
            self.pop_fifo_r()
        };
        if self.dsp.reset_state == 2 {
            self.dsp.reset_state = 0;
        }
        res
    }

    fn write_dsp_data(&mut self, offset: u16, _: u8) -> Option<BlasterResponse> {
        if offset != 0 {
            return None;
        }
        log::info!("Soundblaster DSP data port undocumented write: write_dsp_data()");
        None
    }

    fn read_dsp_wbuf_status(&mut self, offset: u16, cycles: u64) -> BlasterReadResponse {
        let mut res = BlasterReadResponse::default();
        if offset != 0 {
            res.value = 0xff;
            return res;
        }
        res.value = if self.is_uart_midi || self.is_onebyte_midi {
            if self.tx_waiting >= MIDI_RING_SIZE as i32 {
                0x80
            } else {
                0x00
            }
        } else {
            let val = if cycles < self.dsp.write_status_busy_ready_cycle {
                0xFF
            } else {
                0x7F
            };
            val
        };
        res
    }

    fn read_dsp_rbuf_status(&mut self, offset: u16) -> BlasterReadResponse {
        if offset != 0 {
            let mut res = if self.dsp.version > 0x0400 {
                self.irq_w(0, IRQ_DMA16 as i32)
            } else {
                BlasterReadResponse::default()
            };
            res.value = 0xff;
            return res;
        }

        let mut res = self.irq_w(0, IRQ_DMA8 as i32);
        let value = if self.is_uart_midi || self.is_onebyte_midi {
            if self.rx_waiting != 0 {
                0x80
            } else {
                0x00
            }
        } else {
            self.dsp.rbuf_status
        };
        res.value = value;
        res
    }

    fn write_dsp_cmd(&mut self, offset: u16, data: u8, cycles: u64) -> Option<BlasterResponse> {
        if offset != 0 {
            return None;
        }
        if self.is_uart_midi || self.is_onebyte_midi {
            self.xmit_char(data);
            self.is_onebyte_midi = false;
            return None;
        }
        self.dsp.write_status_busy = true;
        self.push_fifo(data);
        let first = self.dsp.fifo[0];
        // Set an initial busy window immediately so that status reads stay
        // busy while waiting for command parameters. process_fifo() will
        // refine the exact duration once the full command is available.
        let busy_us = match first {
            0xd1 | 0xd3 => WRITE_BUSY_US_D1_D3,
            0xe2 => WRITE_BUSY_US_E2,
            _ => WRITE_BUSY_US_OTHER,
        };
        self.dsp.write_status_busy_ready_cycle =
            cycles.saturating_add(Self::write_busy_cycles(busy_us));
        self.process_fifo(first, cycles)
    }

    fn write_dsp_rbuf_status(&mut self, offset: u16, _: u8) -> Option<BlasterResponse> {
        if offset != 0 {
            return None;
        }
        log::info!(
            "Soundblaster DSP Read Buffer status undocumented write: write_dsp_rbuf_status()"
        );
        None
    }

    fn pop_fifo_r(&mut self) -> u8 {
        let data: u8 = if self.dsp.fifo_r_ptr > 0 {
            self.dsp.fifo_r[0]
        } else {
            self.dsp.last_read_byte
        };

        if self.dsp.fifo_r_ptr > 0 {
            for i in 0..(FIFO_R_SIZE - 1) {
                self.dsp.fifo_r[i] = self.dsp.fifo_r[i + 1];
            }
            self.dsp.fifo_r[FIFO_R_SIZE - 1] = 0;

            self.dsp.fifo_r_ptr -= 1;
        }

        if self.dsp.fifo_r_ptr == 0 {
            self.dsp.rbuf_status = 0x7F;
        }
        self.dsp.last_read_byte = data;
        data
    }

    fn push_fifo_r(&mut self, data: u8) {
        self.dsp.rbuf_status |= 0xFF;

        let ptr_r = self.dsp.fifo_r_ptr as usize;
        if ptr_r < FIFO_R_SIZE {
            self.dsp.fifo_r[ptr_r] = data;
            self.dsp.fifo_r_ptr += 1;
        }
    }

    fn push_fifo(&mut self, data: u8) {
        if self.dsp.fifo_ptr < (FIFO_SIZE - 1) as u8 {
            let ptr = self.dsp.fifo_ptr as usize;
            self.dsp.fifo[ptr] = data;
            self.dsp.fifo_ptr += 1;
        }
    }

    fn irq_w(&mut self, state: i32, source: i32) -> BlasterReadResponse {
        let had_active = self.dsp.irq_active != 0;
        if state != 0 {
            self.dsp.irq_active |= source as u8;
        } else {
            self.dsp.irq_active &= !(source as u8);
        }
        let still_active = self.dsp.irq_active != 0;
        BlasterReadResponse {
            value: 0,
            irq: self.irq,
            do_irq: false,
            clear_irq: had_active && !still_active,
        }
    }

    fn drq_w(&mut self, state: u8) {
        self.dreq_8bit = state != 0;
    }

    fn drq16_w(&mut self, state: u8) {
        self.dreq_16bit = state != 0;
    }

    fn set_dsp_mode(&mut self, mode: DspMode, cycles: u64) {
        if self.dsp_mode == mode {
            return;
        }
        match mode {
            DspMode::Idle => {
                self.dac.clear_buffers();
                self.direct_dac_last_update_cycle = 0;
            }
            DspMode::DirectDac => {
                self.dac.clear_buffers();
                self.dac.reset_cur_val();
                self.dac.reset_ddac_state(cycles);
                self.direct_dac_last_update_cycle = cycles;
            }
            DspMode::DmaActive => {
                self.dac.clear_buffers();
                self.dac.reset_cur_val();
                self.dac.reset_ddac_state(cycles);
                self.direct_dac_last_update_cycle = 0;
            }
            DspMode::DmaDraining => {
                self.direct_dac_last_update_cycle = 0;
            }
        }
        self.dsp_mode = mode;
    }

    fn xmit_char(&mut self, data: u8) {
        if !self.tx_busy {
            self.tx_busy = true;
            // transmit_register_setup(data);
        } else {
            let idx = self.xmit_write;
            self.xmitring[idx] = data;
            self.xmit_write += 1;
            if self.xmit_write >= MIDI_RING_SIZE {
                self.xmit_write = 0;
            }
            self.tx_waiting += 1;
        }
    }

    fn process_fifo(&mut self, cmd: u8, cycles: u64) -> Option<BlasterResponse> {
        let fifo_len = CMD_FIFO_LENGTH[cmd as usize];
        if fifo_len == -1 {
            log::info!("SB: unemulated or undefined fifo command {:02X}", cmd);
            self.dsp.fifo_ptr = 0;
            return None;
        } else if self.dsp.fifo_ptr != fifo_len as u8 {
            return None;
        }
        self.dsp.last_write_cmd = cmd;
        let busy_us = match cmd {
            0xd1 | 0xd3 => WRITE_BUSY_US_D1_D3,
            0xe2 => WRITE_BUSY_US_E2,
            _ => WRITE_BUSY_US_OTHER,
        };
        self.dsp.write_status_busy_ready_cycle =
            cycles.saturating_add(Self::write_busy_cycles(busy_us));
        let mut response: Option<BlasterResponse> = None;
        match cmd {
            0x10 => {
                self.set_dsp_mode(DspMode::DirectDac, cycles);
                let sample = (self.dsp.fifo[1] as u32) << 8;
                self.dac.push_dac_value(cycles, sample, sample);
            }
            0x14 => {
                let raw_len = self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8);
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.dma_length = raw_len;
                self.dsp.dma_length_raw_semantics = true;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = 0;
                self.dma16bit = false;
                self.clear_dma_data_buffer();
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x91 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.dsp.dma_length_raw_semantics = false;
                self.drq_w(1);
                self.dsp.flags = 0;
                self.dma16bit = false;
                self.clear_dma_data_buffer();
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x16 | 0x17 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.adpcm_count = 0;
                self.dsp.dma_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = ADPCM2;
                self.clear_dma_data_buffer();
                if cmd == 0x17 {
                    self.dsp.adpcm_new_ref = true;
                    self.dsp.adpcm_step = 0;
                }
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x1c | 0x90 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.dma_length = self.dsp.dma_block_size;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_autoinit = 1;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = 0;
                self.dma16bit = false;
                self.clear_dma_data_buffer();
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x24 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dsp.adc_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.adc_transferred = 0;
                self.dsp.dma_autoinit = 0;
                self.drq_w(1);
                log::info!("SB: ADC capture unimplemented");
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x34 => {
                self.is_uart_midi = true;
                self.is_uart_irq = false;
            }
            0x35 => {
                self.is_uart_midi = true;
                self.is_uart_irq = true;
            }
            0x36 | 0x37 => {
                log::info!("timestamp MIDI mode not supported");
            }
            0x38 => {
                self.is_onebyte_midi = true;
            }
            0x40 => {
                let freq = 1000000 / (256 - self.dsp.fifo[1] as u32);
                self.dsp.set_frequency(freq);
                self.processor.set_dma_sample_rate(freq as f32);
                response = Some(BlasterResponse {
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    ..Default::default()
                });
            }
            0x48 => {
                let new_len = self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.dma_length = new_len;
                self.dsp.dma_block_size = new_len;
                self.dsp.dma_length_raw_semantics = false;
            }
            0x74 | 0x75 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.adpcm_count = 0;
                self.dsp.dma_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = ADPCM4;
                self.clear_dma_data_buffer();
                if cmd == 0x75 {
                    self.dsp.adpcm_new_ref = true;
                    self.dsp.adpcm_step = 0;
                }
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x76 | 0x77 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.adpcm_count = 0;
                self.dsp.dma_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = ADPCM3;
                self.clear_dma_data_buffer();
                if cmd == 0x77 {
                    self.dsp.adpcm_new_ref = true;
                    self.dsp.adpcm_step = 0;
                }
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0x80 => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dma_direction = DmaDirection::MemoryToSb;
                self.dsp.dma_no_irq = false;
                self.dsp.flags = SILENCE;
                self.clear_dma_data_buffer();
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.play_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    ..Default::default()
                });
            }
            0xd0 => {
                self.drq_w(0);
                self.dsp.dma_throttled = false;
                self.dsp.dma_timer_started = false;
                self.set_dsp_mode(DspMode::DmaDraining, cycles);
                response = Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: false,
                        id: self.timer_id,
                    }),
                    ..Default::default()
                });
            }
            0xd1 => {
                self.dsp.speaker_on = 1;
            }
            0xd3 => {
                self.dsp.speaker_on = 0;
            }
            0xd8 => {
                let data = if self.dsp.speaker_on != 0 { 0xff } else { 0x00 };
                self.push_fifo_r(data);
            }
            0xe0 => {
                self.clear_fifo_r();
                self.push_fifo_r(self.dsp.fifo[1] ^ 0xff);
            }
            0xe1 => {
                self.clear_fifo_r();
                self.push_fifo_r((self.dsp.version >> 8) as u8);
                self.push_fifo_r((self.dsp.version & 0xff) as u8);
            }
            0xe2 => {
                self.dsp.prot_value +=
                    (PROTECTION_MAGIC[self.dsp.prot_count as usize] ^ self.dsp.fifo[1]) as i32;
                self.dsp.prot_count += 1;
                self.dsp.prot_count &= 3;
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length = 1;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 0;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.dsp.adc_transferred = 0;
                self.dsp.adc_length = 1;
                self.dsp.wbuf_status = 0xFF;
                self.dsp.dma_no_irq = true;
                self.dack_out = (self.dsp.prot_value & 0xff) as u8;
                self.dma_direction = DmaDirection::SbToMemory;
                self.drq_w(1);
                response = Some(BlasterResponse {
                    dma_write_value: Some(self.dack_out as u16),
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                });
            }
            0xe4 => {
                self.dsp.test_reg = self.dsp.fifo[1];
            }
            0xe8 => {
                self.clear_fifo_r();
                self.push_fifo_r(self.dsp.test_reg);
            }
            0xf2 => {
                self.push_fifo_r(0xAA);
                self.irq_w(1, IRQ_DMA8 as i32);
                response = Some(BlasterResponse {
                    do_irq: true,
                    irq: self.irq,
                    ..Default::default()
                });
            }
            0xf3 => {
                self.push_fifo_r(0xAA);
                self.irq_w(1, IRQ_DMA16 as i32);
                response = Some(BlasterResponse {
                    do_irq: true,
                    irq: self.irq,
                    ..Default::default()
                });
            }
            0xf8 => {
                log::info!("SB: Unknown command write 0xf8");
                self.push_fifo_r(0);
            }
            _ => {
                response = self.process_sb2(cmd);
                if response.is_none() {
                    response = self.process_sb_pro2(cmd);
                }
                if response.is_none() {
                    response = self.process_sb16(cmd, cycles);
                }
            }
        }
        self.dsp.fifo_ptr = 0;
        response
    }

    #[inline]
    fn process_sb2(&mut self, cmd: u8) -> Option<BlasterResponse> {
        match cmd {
            0x1f | 0x7d | 0x7f => {
                self.dsp.adpcm_new_ref = true;
                self.dsp.adpcm_step = 0;
                self.dsp.adpcm_count = 0;
                self.dsp.dma_length =
                    self.dsp.fifo[1] as u32 + ((self.dsp.fifo[2] as u32) << 8) + 1;
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_autoinit = 1;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                self.drq_w(1);
                self.dsp.flags = match cmd {
                    0x1f => ADPCM2,
                    0x7d => ADPCM4,
                    0x7f => ADPCM3,
                    _ => 0,
                };
                self.clear_dma_data_buffer();
                Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                })
            }
            0xda => {
                self.dsp.dma_autoinit = 0;
                Some(BlasterResponse {
                    ..Default::default()
                })
            }
            _ => None,
        }
    }

    #[inline]
    fn process_sb_pro2(&mut self, cmd: u8) -> Option<BlasterResponse> {
        if cmd == 0xe3 {
            self.clear_fifo_r();
            for ch in COPYRIGHT {
                self.push_fifo_r(*ch);
            }
            self.push_fifo_r(0x00);
        }
        None
    }

    #[inline]
    fn process_sb16(&mut self, cmd: u8, cycles: u64) -> Option<BlasterResponse> {
        match cmd {
            0x02 | 0x04 | 0x05 | 0x0e | 0x0f => {
                if cmd == 0x0f {
                    self.push_fifo_r(0);
                }
                log::info!("SB16: unimplemented ASP command");
                None
            }
            0x41 => {
                let freq = self.dsp.fifo[2] as u32 + ((self.dsp.fifo[1] as u32) << 8);
                self.dsp.set_frequency(freq);
                self.processor.set_dma_sample_rate(freq as f32);
                Some(BlasterResponse {
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    ..Default::default()
                })
            }
            0x42 => {
                self.dsp.adc_freq = self.dsp.fifo[2] as u32 + ((self.dsp.fifo[1] as u32) << 8);
                Some(BlasterResponse {
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    ..Default::default()
                })
            }
            0xd4 => {
                self.drq_w(1);
                Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    active_dmachan: Some(self.dmachan),
                    ..Default::default()
                })
            }
            0xd5 => {
                self.drq16_w(0);
                self.dsp.dma_throttled = false;
                self.dsp.dma_timer_started = false;
                self.set_dsp_mode(DspMode::DmaDraining, cycles);
                Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: false,
                        id: self.timer_id,
                    }),
                    ..Default::default()
                })
            }
            0xd6 => {
                log::info!("SB: 16-bit dma resume");
                None
            }
            0xd9 => {
                self.dsp.dma_autoinit = 0;
                None
            }
            0xb0 | 0xb2 | 0xb4 | 0xb6 | 0xc0 | 0xc2 | 0xc4 | 0xc6 | 0xb8 | 0xbe | 0xc8 | 0xce => {
                self.set_dsp_mode(DspMode::DmaActive, cycles);
                self.dsp.dma_no_irq = false;
                let mode = self.dsp.fifo[1];
                self.dma_direction = if (mode & 0x01) != 0 {
                    DmaDirection::SbToMemory
                } else {
                    DmaDirection::MemoryToSb
                };
                self.dsp.flags = 0;
                self.dsp.dma_length =
                    self.dsp.fifo[2] as u32 + ((self.dsp.fifo[3] as u32) << 8) + 1;
                if (cmd & 0x04) != 0 {
                    self.dsp.dma_autoinit = 1;
                }
                if (mode & 0x10) != 0 {
                    self.dsp.flags |= SIGNED;
                }
                if (mode & 0x20) != 0 {
                    self.dsp.flags |= STEREO;
                }
                if (cmd & 0xf0) == 0xb0 {
                    self.dsp.flags |= SIXTEENBIT;
                    self.dsp.dma_length <<= 1;
                    self.dma16bit = true;
                    self.drq16_w(1);
                } else {
                    self.dma16bit = false;
                    self.drq_w(1);
                }
                self.clear_dma_data_buffer();
                self.dsp.dma_transferred = 0;
                self.dsp.dma_length_raw_semantics = false;
                self.dsp.dma_timer_started = false;
                self.dsp.dma_throttled = false;
                let is_16bit_cmd = (cmd & 0xf0) == 0xb0;
                let dreq_active = if is_16bit_cmd {
                    self.dreq_16bit
                } else {
                    self.dreq_8bit
                };
                let active_dmachan = if is_16bit_cmd {
                    self.dma16chan
                } else {
                    self.dmachan
                };
                Some(BlasterResponse {
                    timer_request: Some(TimerRequest {
                        enabled: true,
                        id: self.timer_id,
                    }),
                    needs_interval_update: true,
                    interval_timer_id: self.timer_id,
                    dma_dreq_active: dreq_active,
                    active_dmachan: Some(active_dmachan),
                    ..Default::default()
                })
            }
            _ => None,
        }
    }

    fn decode_adpcm(&mut self, sample: u8, size: i32) {
        let mut dec_sample = self.dsp.adpcm_ref as i16;
        match size {
            2 => {
                let index = ((sample & 1) | self.dsp.adpcm_step) as usize;
                let sign: i16 = if (sample & 2) != 0 { -1 } else { 1 };
                dec_sample += sign * ADPCM_2_TABLE[index] as i16;
                self.dsp.adpcm_step = STEP_2_TABLE[index];
            }
            3 => {
                let index = ((sample & 3) | self.dsp.adpcm_step) as usize;
                let sign: i16 = if (sample & 4) != 0 { -1 } else { 1 };
                dec_sample += sign * ADPCM_3_TABLE[index] as i16;
                self.dsp.adpcm_step = STEP_3_TABLE[index];
            }
            4 => {
                let index = ((sample & 7) | self.dsp.adpcm_step) as usize;
                let sign: i16 = if (sample & 8) != 0 { -1 } else { 1 };
                dec_sample += sign * ADPCM_4_TABLE[index] as i16;
                self.dsp.adpcm_step = STEP_4_TABLE[index];
            }
            _ => {}
        }

        dec_sample = dec_sample.clamp(0, 255);
        self.dsp.adpcm_ref = dec_sample as u8;
        let v = (self.dsp.adpcm_ref as u32) << 8;
        self.dac.push_value(v, v);
    }

    fn clear_fifo_r(&mut self) {
        self.dsp.fifo_r = [0; FIFO_R_SIZE];
        self.dsp.fifo_r_ptr = 0;
        self.dsp.rbuf_status = 0x7F;
    }

    fn push_mpu401_response(&mut self, data: u8) {
        let idx = self.recv_write;
        self.recvring[idx] = data;
        self.recv_write += 1;
        if self.recv_write >= MIDI_RING_SIZE {
            self.recv_write = 0;
        }
        self.rx_waiting += 1;
    }

    fn silence_byte(&self) -> u8 {
        if (self.dsp.flags & SIGNED) != 0 {
            0x00
        } else {
            0x80
        }
    }

    fn clear_dma_data_buffer(&mut self) {
        let silence = self.silence_byte();
        self.dsp.data.fill(silence);
    }

    fn irq_to_magic(irq: u8) -> u8 {
        match irq {
            2 | 9 => 1,
            5 => 2,
            7 => 4,
            10 => 8,
            _ => 2,
        }
    }

    #[inline]
    fn write_busy_cycles(microseconds: u64) -> u64 {
        (microseconds as f64 * DEFAULT_CPU_FREQUENCY_HZ / 1_000_000.0) as u64
    }
}

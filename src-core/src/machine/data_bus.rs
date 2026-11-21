use crate::{
    machine::{
        chipset::{i8237::DmaEvent, i8255::I8255Response, pit8253::Pit8253Response},
        machine_definition::{MachineAttribute, MachineConfig, MemoryType},
        modules::{
            audio::{
                pcspeaker::PC_SPEAKER_GATE_TIMER2,
                sb16::{BlasterResponse, DmaDirection},
            },
            input::mouse::MouseResponse,
        },
        rtc_init, PortsPair,
    },
    sync_state::EmuInputEvent,
    types::{Timer, TimerCalleeId, TimerRequest, MOUSE_BAUDRATE, POST_PORT, SAMPLE_RATE},
};
use anyhow::Result;
use std::path::PathBuf;

#[cfg(debug_assertions)]
#[allow(unused)]
use crate::types::LOGGING_ENABLED;
#[cfg(debug_assertions)]
#[allow(unused)]
use std::sync::atomic::Ordering;

use super::{
    chipset::{i8237::I8237A, i8255::I8255, pic8259::Pic8259A, pit8253::Pit8253, uart::Uart},
    memory_map::MemoryMap,
    modules::{
        audio::{
            nukedopl::Opl3,
            pcspeaker::{PcSpeaker, PC_SPEAKER_USE_DIRECT, PC_SPEAKER_USE_TIMER2},
            sb16::SbDevice,
        },
        disk::bios_disk::{BiosDisk, BootDrive, Disk, DiskAccessError},
        input::mouse::Mouse,
        video::vga::Vga,
    },
    ports::{Ports, PortsCalleeId},
    rtc_read,
    timing::Timing,
};

const INS8250_BASE_CLOCK: u32 = 1_843_200;

pub struct DataBus {
    vga: Vga,
    mem_map: MemoryMap,
    ports: Ports,
    bios_disk: BiosDisk,
    i8237: I8237A,
    i8255: I8255,
    pic8259: Pic8259A,
    pit8253: Pit8253,
    uart: [Uart; 2usize],
    pcspeaker: PcSpeaker,
    blaster: SbDevice,
    mouse: Mouse,
    timing: Timing,
    scancode: u8,
    scancode_read: bool,
    port_60_has_new_data: bool,
    pending_key_was_read: bool,
    baudrate: u32,
    post_code: u8,
    last_pit_cpu_cycles: u64,
    last_key_read_cycle: u64,
    mouse_timer_id: Option<u32>,
}

impl DataBus {
    pub fn new() -> DataBus {
        let mem_map = MemoryMap::new();
        DataBus {
            vga: Vga::new(),
            mem_map,
            ports: Ports::new(),
            bios_disk: BiosDisk::new(),
            i8237: I8237A::new(),
            i8255: I8255::new(),
            pic8259: Pic8259A::new(),
            pit8253: Pit8253::new(),
            uart: [Uart::new(), Uart::new()],
            pcspeaker: PcSpeaker::new(),
            blaster: SbDevice::new(),
            mouse: Mouse::new(),
            timing: Timing::new(),
            scancode: 0,
            scancode_read: true,
            port_60_has_new_data: false,
            pending_key_was_read: true,
            baudrate: MOUSE_BAUDRATE,
            post_code: 0,
            last_pit_cpu_cycles: 0,
            last_key_read_cycle: 0,
            mouse_timer_id: None,
        }
    }

    pub fn init(&mut self, config: &MachineConfig, bios_disk: BiosDisk) {
        //Initialize machine memory map
        for mem_config in config.mem_configs.iter() {
            match mem_config.memtype {
                MemoryType::Ram => {
                    let temp: Vec<u8> = vec![0; mem_config.size as usize];
                    self.mem_map.register_memory(temp, mem_config.start, false);
                }
                MemoryType::Rom => match mem_config.data {
                    Some(ref buf) => {
                        self.mem_map
                            .register_memory(buf.clone(), mem_config.start, true);
                    }
                    None => {
                        panic!("ROM data not loaded for {:?}", mem_config.filename);
                    }
                },
                _ => {}
            }
        }
        self.bios_disk = bios_disk;
        self.init_generic_xt(config);
    }

    pub fn render_vga(&mut self) {
        self.vga.render();
    }

    pub fn vga_texture_data(&mut self) -> Option<(&[u32], usize, u32, u32)> {
        self.vga.texture_data()
    }

    pub fn handle_mouse_event(&mut self, evt: &EmuInputEvent) {
        self.mouse.action(evt);
    }

    pub fn scancode_read(&self) -> bool {
        self.scancode_read
    }

    pub fn pending_key_was_read(&self) -> bool {
        self.pending_key_was_read
    }

    pub fn is_irq1_pending(&self) -> bool {
        self.pic8259.is_pending(1)
    }

    pub fn set_scancode(&mut self, code: u8) -> bool {
        if self.i8255.keyboard_disabled() {
            return false;
        }
        self.scancode = code;
        self.scancode_read = false;
        self.port_60_has_new_data = true;
        self.pending_key_was_read = false;
        true
    }

    pub fn set_baudrate(&mut self, rate: u32) {
        self.baudrate = rate;
    }

    pub fn timing_mut(&mut self) -> &mut Timing {
        &mut self.timing
    }

    pub fn timing_freq(&self) -> u64 {
        self.timing.freq()
    }

    pub fn next_fire_cycle(&self) -> u64 {
        self.timing.next_fire_cycle()
    }

    pub fn timing_timer_enable(&mut self, tnum: u32) {
        self.timing.enable_timer(tnum);
    }

    pub fn timing_timer_disable(&mut self, tnum: u32) {
        self.timing.disable_timer(tnum);
    }

    pub fn vga_blink_callback(&mut self) {
        self.vga.blink_callback();
    }

    pub fn vga_draw_callback(&mut self) {
        self.vga.draw_callback();
    }

    pub fn vga_hblank_callback(&mut self) -> Option<TimerRequest> {
        let cycles = self.timing.cycles();
        self.vga.hblank_callback(cycles)
    }

    pub fn vga_hblank_end_callback(&mut self) -> Option<TimerRequest> {
        let cycles = self.timing.cycles();
        self.vga.hblank_end_callback(cycles)
    }

    pub fn mouse_tick(&mut self) -> MouseResponse {
        self.mouse.tick()
    }

    pub fn mouse_uart_index(&self) -> Option<usize> {
        self.mouse.uart_index()
    }

    pub fn uart_rxfifo_push(&mut self, idx: usize, value: u8) {
        self.uart[idx].rxfifo_push(value);
    }

    pub fn uart_receive_tick(&mut self, idx: usize, cycles: u64) -> Option<u8> {
        self.uart[idx].receive_tick(cycles)
    }

    pub fn uart_rcvr_fifo_len(&self, idx: usize) -> usize {
        self.uart[idx].rcvr_fifo_len()
    }

    pub fn timing_cycles(&self) -> u64 {
        self.timing.cycles()
    }

    pub fn pcspeaker_tick(&mut self) {
        let cpu_cycles = self.timing.cycles();
        let cpu_freq = self.timing.freq();
        self.pcspeaker.tick(cpu_cycles, cpu_freq);
    }

    pub fn i8255_tick(&mut self) {
        self.i8255.tick();
    }

    pub fn pit8253_tick(&mut self) -> Pit8253Response {
        let cpu_cycles = self.timing.cycles();
        let cpu_freq = self.timing.freq();
        let res = self.pit8253.tick(cpu_cycles);
        let pit_elapsed_cpu = cpu_cycles.saturating_sub(self.last_pit_cpu_cycles);
        self.last_pit_cpu_cycles = cpu_cycles;
        let pit_elapsed_samples = if cpu_freq == 0 {
            0.0
        } else {
            pit_elapsed_cpu as f64 / cpu_freq as f64 * SAMPLE_RATE
        };
        self.pcspeaker
            .accumulate_pit_tick_samples(pit_elapsed_samples);
        self.pcspeaker.add_transitions(&res.transitions);
        res
    }

    pub fn pic8259_irr(&self) -> u8 {
        self.pic8259.irr()
    }

    pub fn pic8259_imr(&self) -> u8 {
        self.pic8259.imr()
    }

    pub fn pic8259_nextintr(&mut self) -> u8 {
        self.pic8259.nextintr()
    }

    pub fn pic8259_doirq(&mut self, irq: u8) {
        self.pic8259.doirq(irq);
    }

    pub fn is_irq1_in_service(&self) -> bool {
        self.pic8259.is_in_service(1)
    }

    pub fn last_key_read_cycle(&self) -> u64 {
        self.last_key_read_cycle
    }

    pub fn i8237_next_address(&mut self, ch: u8) -> (u32, bool) {
        self.i8237.next_address(ch)
    }

    pub fn i8237_set_dreq(&mut self, ch: u8, active: bool) {
        self.i8237.set_dreq(ch, active);
    }

    pub fn i8237_can_transfer(&self, ch: u8) -> bool {
        self.i8237.can_transfer(ch)
    }

    pub fn i8237_is_terminal_count(&self, ch: u8) -> bool {
        self.i8237.is_terminal_count(ch)
    }

    pub fn i8237_is_channel_masked(&self, ch: u8) -> bool {
        self.i8237.is_channel_masked(ch)
    }

    pub fn drain_audio_samples(&mut self) -> Vec<f32> {
        self.pcspeaker.flush_samples();
        let pc_samples = self.pcspeaker.drain_samples();
        let cpu_cycles = self.timing.cycles();
        self.blaster.drain_mixed_samples(cpu_cycles, pc_samples)
    }

    pub fn sync_blaster_dma_mask(&mut self) {
        let dma8 = self.blaster.dmachan();
        self.blaster
            .set_dma_masked(dma8, self.i8237.is_channel_masked(dma8));
        let dma16 = self.blaster.dma16chan();
        if dma16 != 0 {
            self.blaster
                .set_dma_masked(dma16, self.i8237.is_channel_masked(dma16));
        }
    }

    pub fn blaster_tick(&mut self) -> BlasterResponse {
        self.blaster.tick()
    }

    pub fn is_blaster_stereo(&self) -> bool {
        self.blaster.stereo()
    }

    pub fn blaster_dmachan(&self) -> u8 {
        self.blaster.dmachan()
    }

    pub fn blaster_dma16chan(&self) -> u8 {
        self.blaster.dma16chan()
    }

    pub fn is_blaster_dma16bit(&self) -> bool {
        self.blaster.dma16bit()
    }

    pub fn blaster_active_dmachan(&self) -> u8 {
        self.blaster.active_dmachan()
    }

    pub fn blaster_dma_direction(&self) -> crate::machine::modules::audio::sb16::DmaDirection {
        self.blaster.dma_direction()
    }

    pub fn blaster_dack_w(&mut self, data: u8, is_last_transfer: bool) -> BlasterResponse {
        self.blaster.dack_w(data, is_last_transfer)
    }

    pub fn blaster_dack16_w(&mut self, data: u16, is_last_transfer: bool) -> BlasterResponse {
        self.blaster.dack16_w(data, is_last_transfer)
    }

    pub fn bios_disk_last_ah(&self) -> u8 {
        self.bios_disk.last_ah()
    }

    pub fn bios_disk_last_cf(&self) -> u8 {
        self.bios_disk.last_cf()
    }

    pub fn set_bios_disk_last_ah(&mut self, value: u8) {
        self.bios_disk.set_last_ah(value);
    }

    pub fn set_bios_disk_last_cf(&mut self, value: u8) {
        self.bios_disk.set_last_cf(value);
    }

    pub fn bios_disk_boot_drive(&self) -> BootDrive {
        self.bios_disk.boot_drive()
    }

    pub fn set_bios_disk_boot_drive(&mut self, drive: BootDrive) {
        self.bios_disk.set_boot(drive);
    }

    pub fn bios_disk_disk_ref(&self, disk_idx: usize) -> &Disk {
        self.bios_disk.disk_ref(disk_idx)
    }

    pub fn bios_disk_num_hdds(&mut self) -> u8 {
        self.bios_disk.num_hdds()
    }

    pub fn bios_disk_inserted(&self, curdisk: usize) -> bool {
        self.bios_disk.inserted(curdisk)
    }

    pub fn reset_cycles(&mut self, cpu_cycles: u64) {
        self.timing.reset_cycles(cpu_cycles);
        self.pit8253.reset_cpu_cycles(cpu_cycles);
        self.pcspeaker.reset_cpu_cycles(cpu_cycles);
        self.last_pit_cpu_cycles = cpu_cycles;
    }

    pub fn update_timing(&mut self, cpu_cycles: u64) {
        self.timing.update(cpu_cycles);
        self.blaster
            .update_opl3_timer(cpu_cycles, self.timing.freq());
    }

    pub fn remaining_cycles(&self) -> u64 {
        self.timing.remaining_cycles()
    }

    pub fn can_continue_exec(&self) -> bool {
        if self.timing.remaining_cycles() == 0 {
            return false;
        }
        !self.timing.has_ready_event()
    }

    pub fn take_callees(&mut self) -> Vec<TimerCalleeId> {
        self.timing.take_callees()
    }

    pub fn bios_disk_insert(
        &mut self,
        drive_num: usize,
        data: Vec<u8>,
        path: Option<PathBuf>,
    ) -> Result<Option<(u32, u8)>> {
        self.bios_disk.insert(drive_num, data, path)
    }

    pub fn bios_disk_read(
        &mut self,
        drive_num: u8,
        dstseg: u16,
        dstoff: u16,
        cyl: u16,
        sect: u16,
        head: u16,
        sectcount: u16,
    ) -> Result<(Vec<u8>, u32, u32), DiskAccessError> {
        self.bios_disk
            .read(drive_num, dstseg, dstoff, cyl, sect, head, sectcount)
    }

    pub fn bios_disk_write(
        &mut self,
        data: Vec<u8>,
        drive_num: u8,
        cyl: u16,
        sect: u16,
        head: u16,
    ) -> Result<(), DiskAccessError> {
        self.bios_disk.write(data, drive_num, cyl, sect, head)
    }

    pub fn flush_bios_disk_to_disk(&self) -> Result<()> {
        self.bios_disk.flush_to_disk()
    }

    pub fn read8(&mut self, addr32: u32) -> u8 {
        match self.mem_map.read(addr32) {
            Ok((value, is_vram)) => {
                if is_vram {
                    return self.vga.read_memory(addr32);
                }
                return value;
            }
            #[allow(unused)]
            Err(e) => {
                return 0xFF;
            }
        }
    }

    pub fn read16(&mut self, addr32: u32) -> u16 {
        let v1 = self.read8(addr32) as u16;
        let v2 = (self.read8(addr32 + 1) as u16) << 8;
        v1 | v2
    }

    pub fn write8(&mut self, addr32: u32, value: u8) {
        match self.mem_map.write(addr32, value) {
            Ok(is_vram) => {
                if is_vram {
                    match self.vga.write_memory(addr32 as u32, value) {
                        Ok(()) => {}
                        #[allow(unused)]
                        Err(e) => {}
                    }
                }
            }
            #[allow(unused)]
            Err(e) => {}
        }
    }

    pub fn write16(&mut self, addr32: u32, value: u16) {
        self.write8(addr32, value as u8);
        self.write8(addr32 + 1, (value >> 8) as u8);
    }

    pub fn read_segment_u8(&mut self, x: u16, y: u16) -> u8 {
        self.read8(Self::segment_base(x) + y as u32)
    }

    pub fn read_segment_u16(&mut self, x: u16, y: u16) -> u16 {
        self.read16(Self::segment_base(x) + y as u32)
    }

    pub fn write_segment_u8(&mut self, x: u16, y: u16, z: u8) {
        self.write8(Self::segment_base(x) + y as u32, z);
    }

    pub fn write_segment_u16(&mut self, x: u16, y: u16, z: u16) {
        self.write16(Self::segment_base(x) + y as u32, z);
    }

    pub fn read_port_u8(&mut self, portnum: u16) -> u8 {
        let id = self.ports.callee_id_r8(portnum);
        if let Some(id) = id {
            match id {
                PortsCalleeId::PostRead => return self.post_code,
                PortsCalleeId::I8237ReadPort => return self.i8237.read_port(portnum),
                PortsCalleeId::I8237ReadPage => return self.i8237.read_page(portnum),
                PortsCalleeId::Pit8253Read => return self.pit8253.read(portnum),
                PortsCalleeId::I8255ReadPort => {
                    let pit2_out = self.pit8253.pit2_output_state();
                    if let Some(v) = self.i8255.read_port(portnum, pit2_out) {
                        return v;
                    }
                    // Port 0x60 read: IRQ1 clear is handled inside scancode()
                    return self.scancode();
                }
                PortsCalleeId::Pic8259Read => return self.pic8259.read(portnum),
                PortsCalleeId::UartReadPort => {
                    let idx: usize = if portnum >= 0x3F8 && portnum < 0x400 {
                        0
                    } else {
                        1
                    };
                    let (val, irq) = self.uart[idx].read_port(portnum);
                    if let Some(irq) = irq {
                        self.pic8259.doirq(irq);
                    }
                    return val;
                }
                PortsCalleeId::BlasterRead1 | PortsCalleeId::BlasterRead2 => {
                    let cycles = self.timing.cycles();
                    let res = self.blaster.read(portnum, cycles);
                    if res.clear_irq {
                        self.pic8259.clear_irq(res.irq);
                    }
                    return res.value;
                }
                PortsCalleeId::Mpu401Read => {
                    let res = self.blaster.read_mpu401(portnum);
                    return res.value;
                }
                PortsCalleeId::AdlibRead
                | PortsCalleeId::SbOpl3Read
                | PortsCalleeId::SbOpl2Read => return self.blaster.opl3_read(portnum),
                PortsCalleeId::RtcRead => return rtc_read(portnum),
                PortsCalleeId::VgaReadPort => {
                    let cycles = self.timing.cycles();
                    return self.vga.read_port(portnum, cycles);
                }
                _ => {}
            };
        }
        0xFF
    }

    pub fn read_port_u16(&mut self, portnum: u16) -> u16 {
        let portnum = portnum & 0x0FFF;
        if portnum == POST_PORT {
            return self.post_code as u16 | ((self.read_port_u8(portnum + 1) as u16) << 8);
        }
        let lo = self.read_port_u8(portnum) as u16;
        lo | ((self.read_port_u8(portnum + 1) as u16) << 8)
    }

    pub fn write_port_u8(&mut self, portnum: u16, value: u8) {
        let id = self.ports.callee_id_w8(portnum);
        if let Some(id) = id {
            match id {
                PortsCalleeId::PostWrite => {
                    self.post_code = value;
                    return;
                }
                PortsCalleeId::I8237WritePort => {
                    self.i8237.write_port(portnum, value);
                    let port_lo = portnum & 0x0F;
                    let is_secondary = portnum >= 0xC0;
                    let is_mask_reg = (!is_secondary && (port_lo == 0x0A || port_lo == 0x0F))
                        || (is_secondary && (port_lo == 0x04 || port_lo == 0x0E));
                    if is_mask_reg {
                        let dma8_chan = self.blaster_dmachan();
                        let masked8 = self.i8237.is_channel_masked(dma8_chan);
                        self.blaster.set_dma_masked(dma8_chan, masked8);
                        let dma16_chan = self.blaster.dma16chan();
                        if dma16_chan != 0 {
                            let masked16 = self.i8237.is_channel_masked(dma16_chan);
                            self.blaster.set_dma_masked(dma16_chan, masked16);
                        }
                    }
                    return;
                }
                PortsCalleeId::I8237WritePage => {
                    self.i8237.write_page(portnum, value);
                    return;
                }
                PortsCalleeId::Pit8253Write => {
                    let cpu_cycles = self.timing.cycles();
                    let cpu_freq = self.timing.freq();
                    let pit_elapsed_cpu = cpu_cycles.saturating_sub(self.last_pit_cpu_cycles);
                    let pit_elapsed_samples = if cpu_freq == 0 {
                        0.0
                    } else {
                        pit_elapsed_cpu as f64 / cpu_freq as f64 * SAMPLE_RATE
                    };
                    self.pcspeaker
                        .accumulate_pit_tick_samples(pit_elapsed_samples);
                    self.last_pit_cpu_cycles = cpu_cycles;

                    let transitions = self.pit8253.write(portnum, value, cpu_cycles);
                    self.pcspeaker.add_transitions(&transitions);
                    return;
                }
                PortsCalleeId::I8255WritePort => {
                    let responses = self.i8255.write_port(portnum, value);
                    for res in responses {
                        match res {
                            I8255Response::SetScancode(code) => {
                                let _ = self.set_scancode(code);
                            }
                            I8255Response::PcSpeakerGate(req) => {
                                let cycles = self.timing.cycles();
                                let cpu_freq = self.timing.freq();
                                let pit_elapsed_cpu =
                                    cycles.saturating_sub(self.last_pit_cpu_cycles);
                                let pit_elapsed_samples = if cpu_freq == 0 {
                                    0.0
                                } else {
                                    pit_elapsed_cpu as f64 / cpu_freq as f64 * SAMPLE_RATE
                                };
                                self.pcspeaker
                                    .accumulate_pit_tick_samples(pit_elapsed_samples);
                                self.last_pit_cpu_cycles = cycles;

                                self.pcspeaker.select_gate(if req.use_timer2 {
                                    PC_SPEAKER_USE_TIMER2
                                } else {
                                    PC_SPEAKER_USE_DIRECT
                                });
                                self.pcspeaker.record_direct_event(
                                    cycles,
                                    req.direct_gate,
                                    req.direct_gate != 0,
                                );

                                let timer2_gate = if req.use_timer2 { 1 } else { 0 };
                                self.pcspeaker
                                    .set_gate_state(PC_SPEAKER_GATE_TIMER2, timer2_gate);

                                let transitions = self.pit8253.set_gate(2, req.use_timer2, cycles);
                                self.pcspeaker.add_transitions(&transitions);
                            }
                        }
                    }
                    return;
                }
                PortsCalleeId::Pic8259Write => {
                    self.pic8259.write(portnum, value);
                    return;
                }
                PortsCalleeId::UartWritePort => {
                    let idx: usize = if portnum >= 0x3F8 && portnum < 0x400 {
                        0
                    } else {
                        1
                    };
                    let (i8259_irq, uart_mcr) = self.uart[idx].write_port(portnum, value);

                    if self.mouse_timer_id.is_some() && idx == self.mouse.uart_index().unwrap_or(99)
                    {
                        if portnum & 0x07 == 0x00
                            || portnum & 0x07 == 0x01
                            || portnum & 0x07 == 0x03
                        {
                            let bits_per_byte = 10.0;
                            let divisor = self.uart[idx].divisor().max(1);
                            let baudrate = INS8250_BASE_CLOCK / (16 * divisor as u32);
                            let hz = baudrate as f64 / bits_per_byte;
                            let period_cycles = (self.timing.freq() as f64 / hz) as u64;

                            self.uart[idx].set_receive_period(period_cycles);

                            self.timing
                                .update_interval_freq(self.mouse_timer_id.unwrap(), hz);
                        }
                    }

                    if let Some(irq) = i8259_irq {
                        self.pic8259.doirq(irq);
                    }
                    if let Some(value) = uart_mcr {
                        self.mouse.toggle_reset(value);
                        let new_msr = self.mouse.update_msr(value);
                        self.uart[idx].set_msr(new_msr);
                    }
                    return;
                }
                PortsCalleeId::BlasterWrite1 | PortsCalleeId::BlasterWrite2 => {
                    let res = self.blaster.write(portnum, value, self.timing.cycles());
                    if res.is_none() {
                        return;
                    }
                    let res = res.unwrap();
                    if res.clear_irq {
                        self.pic8259.clear_irq(res.irq);
                    }
                    if res.needs_interval_update {
                        let samplerate = self.blaster.samplerate();
                        self.timing
                            .update_interval_freq(res.interval_timer_id, samplerate);
                    }
                    if res.do_irq {
                        self.pic8259.doirq(res.irq);
                    }
                    if let Some(t_req) = res.timer_request {
                        if t_req.enabled {
                            self.timing.enable_timer(t_req.id);
                        } else {
                            self.timing.disable_timer(t_req.id);
                        }
                    }
                    let dma8_chan = self.blaster_dmachan();
                    self.i8237_set_dreq(dma8_chan, self.blaster.dreq_8bit());
                    let dma16_chan = self.blaster_dma16chan();
                    if dma16_chan != 0 {
                        self.i8237_set_dreq(dma16_chan, self.blaster.dreq_16bit());
                    }
                    if let Some(dma_write_value) = res.dma_write_value {
                        let cycles = self.timing_cycles();
                        let dma8_chan = self.blaster_dmachan();
                        let dma16_chan = self.blaster_dma16chan();
                        let is_16bit = self.is_blaster_dma16bit();
                        let active_dmachan = res.active_dmachan.unwrap_or_else(|| {
                            if is_16bit {
                                dma16_chan
                            } else {
                                dma8_chan
                            }
                        });
                        let direction = self.blaster_dma_direction();
                        if direction == DmaDirection::SbToMemory {
                            let can_transfer = self.i8237_can_transfer(active_dmachan);
                            if can_transfer {
                                let (addr, is_last) = self.i8237_next_address(active_dmachan);
                                let is_16bit_transfer = active_dmachan >= 5 && active_dmachan <= 7;
                                if is_16bit_transfer {
                                    self.write16(addr, dma_write_value);
                                    let dack_res = self.blaster_dack16_w(0, is_last);
                                    self.i8237_set_dreq(active_dmachan, dack_res.dma_dreq_active);
                                    if dack_res.do_irq {
                                        self.pic8259_doirq(dack_res.irq);
                                    }
                                } else {
                                    self.write8(addr, dma_write_value as u8);
                                    let dack_res = self.blaster_dack_w(0, is_last);
                                    self.i8237_set_dreq(active_dmachan, dack_res.dma_dreq_active);
                                    if dack_res.do_irq {
                                        self.pic8259_doirq(dack_res.irq);
                                    }
                                }
                                let events = self.i8237_drain_events();
                                for ev in events {
                                    self.blaster_handle_dma_event(ev, cycles);
                                }
                            }
                        }
                    }
                    return;
                }
                PortsCalleeId::Mpu401Write => {
                    self.blaster.write_mpu401(portnum, value);
                    return;
                }
                PortsCalleeId::AdlibWrite
                | PortsCalleeId::SbOpl3Write
                | PortsCalleeId::SbOpl2Write => {
                    self.blaster.opl3_write(portnum, value);
                    return;
                }
                PortsCalleeId::VgaWritePort => {
                    let timing_freq = self.timing.freq() as f64;
                    if let Some(req) = self.vga.write_port(timing_freq, portnum, value) {
                        self.timing.update_interval(
                            req.interval_update_values[0].0,
                            req.interval_update_values[0].1,
                        );
                        self.timing.update_interval(
                            req.interval_update_values[1].0,
                            req.interval_update_values[1].1,
                        );
                        assert!(req.timer_requests[0].enabled == true);
                        self.timing.enable_timer(req.timer_requests[0].id);
                        assert!(req.timer_requests[1].enabled == false);
                        self.timing.disable_timer(req.timer_requests[1].id);
                    }
                    return;
                }
                _ => {}
            };
        }
    }

    pub fn write_port_u16(&mut self, portnum: u16, value: u16) {
        let portnum = portnum & 0x0FFF;
        if portnum == POST_PORT {
            self.post_code = value as u8;
            self.write_port_u8(portnum + 1, (value >> 8) as u8);
            return;
        }
        self.write_port_u8(portnum, value as u8);
        self.write_port_u8(portnum + 1, (value >> 8) as u8);
    }

    pub fn i8237_drain_events(&mut self) -> Vec<DmaEvent> {
        self.i8237.drain_events()
    }

    pub fn blaster_handle_dma_event(&mut self, event: DmaEvent, cycles: u64) {
        self.blaster.handle_dma_event(event, cycles);
    }

    // #[cfg(debug_assertions)]
    // pub fn i8237_get_dreq(&self, ch: usize) -> u8 {
    //     self.i8237.dreq(ch)
    // }

    // #[cfg(debug_assertions)]
    // pub fn blaster_last_d1_cycle(&self) -> u64 {
    //     self.blaster.last_d1_cycle()
    // }

    // #[cfg(debug_assertions)]
    // pub fn blaster_d1_count(&self) -> u32 {
    //     self.blaster.d1_count()
    // }

    // #[cfg(debug_assertions)]
    // pub fn blaster_last_zero_dma_tc_cycle(&self) -> u64 {
    //     self.blaster.last_zero_dma_tc_cycle()
    // }

    fn scancode(&mut self) -> u8 {
        let code = self.scancode;
        if self.port_60_has_new_data {
            self.port_60_has_new_data = false;
            self.pending_key_was_read = true;
            self.scancode_read = true;
            self.pic8259.clear_irq(1);
            self.last_key_read_cycle = self.timing.cycles();
        }
        code
    }

    fn init_generic_xt(&mut self, config: &MachineConfig) {
        {
            let timing = &mut self.timing;

            let (rp, wp) = Self::post_port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));

            self.pic8259.init();
            let (rp, wp) = Pic8259A::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));

            self.pit8253.init(timing);
            let (rp, wp) = Pit8253::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));

            self.i8237.init();
            let (((rp1, wp1), (rp2, wp2)), (rp3, wp3)) = I8237A::port_ranges();
            self.ports.reqister_ranges(rp1, Some(wp1));
            self.ports.reqister_ranges(rp2, Some(wp2));
            self.ports.reqister_ranges(rp3, Some(wp3));

            self.i8255.init(timing);
            let (rp, wp) = I8255::port_ranges();
            self.ports.reqister_ranges(rp, Some(wp));

            //check machine HW flags and init devices accordingly
            if config.attributes.contains(&MachineAttribute::HasBlaster) {
                let sb_cfg = &config.sound_blaster;
                let sb_base = sb_cfg.base_port;
                let mpu_base = sb_cfg.mpu_base_port;
                self.blaster.init(
                    timing,
                    sb_cfg.dma,
                    sb_cfg.dma16,
                    sb_cfg.irq,
                    Some(sb_base),
                    Some(mpu_base),
                    true,
                    true,
                );

                let ((rp1, wp1), (rp2, wp2)) = SbDevice::dsp_port_ranges(sb_base);
                self.ports.reqister_ranges(rp1, Some(wp1));
                self.ports.reqister_ranges(rp2, Some(wp2));

                let (rp1, wp1) = Opl3::adlib_port_ranges();
                self.ports.reqister_ranges(rp1, Some(wp1));
                let ((rp2, wp2), (rp3, wp3)) = Opl3::sb_port_ranges(sb_base);
                self.ports.reqister_ranges(rp2, Some(wp2));
                self.ports.reqister_ranges(rp3, Some(wp3));

                let (rp, wp) = SbDevice::mpu_port_ranges(mpu_base);
                self.ports.reqister_ranges(rp, Some(wp));
            } else if config.attributes.contains(&MachineAttribute::HasOpl) {
                // Adlib-only: DSP disabled, OPL enabled.
                self.blaster.init(timing, 0, 0, 0, None, None, true, false);
                let (rp, wp) = Opl3::adlib_port_ranges();
                self.ports.reqister_ranges(rp, Some(wp));
            } else {
                // PC Speaker-only
                self.blaster.init(timing, 0, 0, 0, None, None, false, false);
            }
            if config.attributes.contains(&MachineAttribute::HasRtc) {
                let read8_pair = rtc_init();
                self.ports.reqister_ranges(read8_pair, None);
            }
        }
        let mut has_mouse = false;
        if config.attributes.contains(&MachineAttribute::HasMouseUart0) {
            self.init_mouse_uart(true, 0, 4, 0x3F8);
            has_mouse = true;
        } else {
            self.init_mouse_uart(false, 0, 4, 0x3F8);
        }
        if !has_mouse && config.attributes.contains(&MachineAttribute::HasMouseUart1) {
            self.init_mouse_uart(true, 1, 3, 0x2F8);
        } else {
            self.init_mouse_uart(false, 1, 3, 0x2F8);
        }

        let timing = &mut self.timing;
        self.vga.init(timing);
        let (rp, wp) = Vga::port_ranges();
        self.ports.reqister_ranges(rp, Some(wp));
        for mem_config in config.mem_configs.iter() {
            match mem_config.memtype {
                MemoryType::VideoRam => {
                    self.mem_map
                        .register_vram_range(mem_config.start, mem_config.size);
                }
                MemoryType::VideoRom => {
                    if let Some(ref buf) = mem_config.data {
                        if buf.len() == mem_config.size as usize {
                            self.mem_map
                                .register_memory(buf.clone(), mem_config.start, true);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn init_mouse_uart(&mut self, has_mouse: bool, mouse_uart_idx: usize, irq: u8, port_base: u16) {
        if !has_mouse {
            self.uart[mouse_uart_idx].init(irq, false);
            let (rp, wp) = Uart::port_ranges(port_base);
            self.ports.reqister_ranges(rp, Some(wp));
            return;
        }

        let interval = {
            let bits_per_byte = 10.0; // 1 start + 8 data + 1 stop (default LCR)
            (MOUSE_BAUDRATE as f64 / bits_per_byte) as u64
        };
        self.uart[mouse_uart_idx].init(irq, true);
        let (rp, wp) = Uart::port_ranges(port_base);
        self.ports.reqister_ranges(rp, Some(wp));

        let bits_per_byte = 10.0;
        let divisor = self.uart[mouse_uart_idx].divisor().max(1);
        let baudrate = INS8250_BASE_CLOCK / (16 * divisor as u32);
        let hz = baudrate as f64 / bits_per_byte;
        let period_cycles = (self.timing.freq() as f64 / hz) as u64;
        self.uart[mouse_uart_idx].set_receive_period(period_cycles);

        self.mouse.init(mouse_uart_idx);
        let timer = Timer {
            interval,
            previous: 0,
            callee_id: TimerCalleeId::Mouse,
            enabled: true,
            hz: 0,
        };
        let timer_id = Some(self.timing.add_timer(timer));
        self.mouse_timer_id = timer_id;
    }

    fn segment_base(x: u16) -> u32 {
        (x as u32) << 4
    }

    fn post_port_ranges() -> (PortsPair, PortsPair) {
        let start: u16 = POST_PORT;
        let range = start..start + 1;
        let read8_pair: PortsPair = (range.clone(), PortsCalleeId::PostRead);
        let write8_pair: PortsPair = (range, PortsCalleeId::PostWrite);
        (read8_pair, write8_pair)
    }
}

#[cfg(debug_assertions)]
impl DataBus {
    pub fn post_code(&self) -> u8 {
        return self.post_code;
    }

    pub fn dump_memory(&self) -> &[u8] {
        return self.mem_map.dump_memory();
    }
}

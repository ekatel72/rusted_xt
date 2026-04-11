#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8259_t {
    pub imr: u8,
    pub irr: u8,
    pub isr: u8,
    pub icwstep: u8,
    pub icw: [u8; 5usize],
    pub ocw: [u8; 5usize],
    pub intoffset: u8,
    pub priority: u8,
    pub autoeoi: u8,
    pub readmode: u8,
    pub vector: u8,
    pub lastintr: u8,
    pub enabled: u8,
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_doirq(i8259: *mut I8259_t, irqnum: u8) {
    unsafe {
        (*i8259).irr |= (1 << irqnum) & (!(*i8259).imr);
    }
}
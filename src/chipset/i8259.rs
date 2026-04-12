use core::ffi::{c_void, c_uchar, c_ushort, c_uint};
use core::option::Option;
use core::mem::size_of;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct I8259_t {
    pub imr: c_uchar,
    pub irr: c_uchar,
    pub isr: c_uchar,
    pub icwstep: c_uchar,
    pub icw: [c_uchar; 5usize],
    pub ocw: [c_uchar; 5usize],
    pub intoffset: c_uchar,
    pub priority: c_uchar,
    pub autoeoi: c_uchar,
    pub readmode: c_uchar,
    pub vector: c_uchar,
    pub lastintr: c_uchar,
    pub enabled: c_uchar,
}

pub type ReadB  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_uchar;
pub type ReadW  = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint) -> c_ushort;
pub type WriteB = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_uchar);
pub type WriteW = unsafe extern "C" fn(udata: *mut c_void, addr: c_uint, data: c_ushort);
unsafe extern "C" {
    fn memset(dest: *mut c_void, c: i32, n: usize) -> *mut c_void;

    fn ports_cbRegister(
        start: c_uint,
        count: c_uint,
        readb: Option<ReadB>,
        readw: Option<ReadW>,
        writeb: Option<WriteB>,
        writew: Option<WriteW>,
        udata: *mut c_void,
    );
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_write(i8259: *mut c_void, portnum: c_uint, value: c_uchar) {
    unsafe {
        let i8259 = i8259 as *mut I8259_t;
        if (portnum & 1) == 0 {
            if (value & 0x10) != 0 { //ICW1
                (*i8259).imr = 0x00;
                (*i8259).icw[1] = value;
                (*i8259).icwstep = 2;
                (*i8259).readmode = 0;
            } else if (value & 0x08) == 0 { //OCW2
                (*i8259).ocw[2] = value;
                match value & 0xE0 {
                    0x60 => { //specific EOI
                        (*i8259).irr &= !(1 << (value & 0x03));
                        (*i8259).isr &= !(1 << (value & 0x03));
                    }
                    0x20 => { //non-specific EOI
                        (*i8259).irr &= !(*i8259).isr;
                        (*i8259).isr = 0x00;
                    }
                    0x40 | _ => {} //other
                }
            } else { //OCW3
                (*i8259).ocw[3] = value;
                if value & 0x02 != 0 {
                    (*i8259).readmode = value & 1;
                }
            }
            return;
        }
        match (*i8259).icwstep {
            2 => { //ICW2
                (*i8259).icw[2] = value;
                (*i8259).intoffset = value & 0xF8;
                if (*i8259).icw[1] & 0x02 != 0 {
                    (*i8259).icwstep = 4;
                } else {
                    (*i8259).icwstep = 3;
                }
            }
            3 => { //ICW3
                (*i8259).icw[3] = value;
                if (*i8259).icw[1] & 0x01 != 0 {
                    (*i8259).icwstep = 4;
                } else {
                    (*i8259).icwstep = 5; //done with ICWs
                }
            }
            4 => { //ICW4
                (*i8259).icw[4] = value;
                (*i8259).icwstep = 5; //done with ICWs
            }
            5 => { //just set IMR value now
                (*i8259).imr = value;
            }
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_read(i8259: *mut c_void, portnum: c_uint) -> c_uchar {
    unsafe {
        let i8259 = i8259 as *mut I8259_t;
        if (portnum & 1) == 0 {
            if (*i8259).readmode == 0 {
                return (*i8259).irr;
            } else {
                return (*i8259).isr;
            }
        }
        return (*i8259).imr;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_nextintr(i8259: *mut I8259_t) -> c_uchar {
    unsafe {
        //AND request register with inverted mask register
        let tmpirr: c_uchar = (*i8259).irr & (!(*i8259).imr);
        for i in 0usize..8 {
            if ((tmpirr >> i) & 1) != 0 {
                (*i8259).irr &= !(1 << i);
                (*i8259).isr |= 1 << i;
                return (*i8259).icw[2] + i as c_uchar;
            }
        }
        return 0;
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_doirq(i8259: *mut I8259_t, irqnum: c_uchar) {
    unsafe {
        (*i8259).irr |= (1 << irqnum) & (!(*i8259).imr);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn i8259_init(i8259: *mut I8259_t) {
    unsafe {
        memset(i8259 as *mut c_void, 0, size_of::<I8259_t>());
        (*i8259).intoffset = 8;
        ports_cbRegister(0x20, 2, Some(i8259_read), None, Some(i8259_write), None, i8259 as *mut c_void);
    }
}

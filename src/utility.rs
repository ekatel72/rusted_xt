#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::types::{fclose, fopen, fread, free, nanosleep, timespec};

use core::ffi::{c_char, c_int, c_uchar, c_uint, c_ulong, c_void};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn utility_loadFile(
    dst: *mut c_uchar,
    len: usize,
    srcfile: *mut c_char,
) -> c_int {
    unsafe {
        if dst.is_null() {
            return -1;
        }

        let file = fopen(srcfile, b"rb\0".as_ptr() as *const c_char);
        if file.is_null() {
            free(dst as *mut c_void);
            return -1;
        }

        let bytes_read = fread(dst as *mut c_void, 1, len as c_ulong, file);
        if bytes_read < len as c_ulong {
            free(dst as *mut c_void);
            fclose(file);
            return -1;
        }

        fclose(file);
        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn utility_sleep(ms: c_uint) {
    unsafe {
        let mut ts = timespec {
            tv_sec: 0,
            tv_nsec: ms as i64 * 1000,
        };

        let mut res: c_int;
        loop {
            res = nanosleep(&ts, &mut ts);
            if res == 0 {
                break;
            }
        }
    }
}

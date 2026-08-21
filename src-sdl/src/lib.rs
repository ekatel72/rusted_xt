#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use crate::emulator::emulator_main;

mod config;
mod emulator;
mod sdlaudio;
mod sdlconsole;

pub fn run() {
    // env_logger::init();
    // env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    if let Err(e) = emulator_main() {
        log::warn!("{:#?}", e);
    }
}

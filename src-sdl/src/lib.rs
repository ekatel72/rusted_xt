#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(unused)]

use image::{load_from_memory, DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};
use serde_yaml;
use std::{rc::Rc, string, thread};

use crate::config::ConfigLoader;
use rusted_xt_core::machine::modules::disk::BiosDisk;
use rusted_xt_core::machine::{BootDrive, MachineConfig};

mod config;

// fn get_machine_config(state: State<ConfigLoader>) -> Result<MachineConfig, String> {
//     Ok(state.machine_config().clone())
// }

// fn get_disk_data(state: State<ConfigLoader>, drive: usize) -> Result<Vec<u8>, String> {
//     state
//         .bios_disk()
//         .get_disk_data(drive)
//         .ok_or_else(|| format!("Drive {} not inserted or invalid", drive))
// }

// fn get_boot_drive(state: State<ConfigLoader>) -> Result<u8, String> {
//     Ok(state.bios_disk().boot_drive() as u8)
// }

// fn get_rom_data(state: State<ConfigLoader>, index: usize) -> Result<Vec<u8>, String> {
//     state
//         .machine_config()
//         .mem_configs
//         .get(index)
//         .and_then(|mem| mem.data.clone())
//         .ok_or_else(|| format!("ROM data not found at index {}", index))
// }

pub fn run() {}

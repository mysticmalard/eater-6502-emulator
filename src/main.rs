use clap::Parser;
use winit::event_loop::EventLoop;

mod hardware;
use std::path::{Path, PathBuf};

use hardware::*;

use crate::hardware::{core::{cpu::{AddrMap, Core, Memory}, via::VIA}, lcd::LCD};

fn get_eater_hardware(rom: &[u8; 32768]) -> Hardware {
    let mut via = VIA::new();
    let [port_a, port_b] = via.handout().clone();
    let mut lcd = LCD::new(port_a.nth(0), port_a.nth(1), port_a.nth(2), lcd::LCDBus::Nybl(port_b.slice(0)));
    lcd.cheat_text("Hello, World!");

    let mut mem = Memory::new(AddrMap::new([(0x6000u16..0x6010u16, Box::new(via))]));

    mem.give_mem()[32768..].copy_from_slice(rom);
    // println!("Help");
    // assert_eq!(&mem.give_mem()[32768..], rom.as_slice());

    Hardware::new(vec![Box::new(lcd)], Vec::from([Core::new(mem)]))
}

fn get_bios(path: &Path) -> Box<[u8; 32768]> {
    let file = std::fs::read(path).expect("Expected file path");

    let file_content: &[u8; 32768] = file.as_array().expect("BIOS must be exactly 32kB");

    Box::new(*file_content)
}

#[derive(Parser)]
struct Args {
    // File path to "bios" binary
    bios: PathBuf
}

fn main() {
    let bios = get_bios(Args::parse().bios.as_path());
    let mut hardware = get_eater_hardware(bios.as_ref());

    let event_loop = EventLoop::new().expect("Create an event loop");
    event_loop.run_app(hardware.get_app()).expect("run app");
}
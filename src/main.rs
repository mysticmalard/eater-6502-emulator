mod hardware;
use hardware::*;
use rangemap::RangeMap;

use crate::hardware::{core::{cpu::{AddrMap, Core, Memory}, via::{VIA, VIAPort}}, lcd::LCD};

fn get_eater_hardware(rom: &[u8; 32768]) -> Hardware {
    let mut via = VIA::new();
    let [port_a, port_b] = via.handout().clone();
    let lcd = LCD::new(port_a.nth(0), port_a.nth(1), port_a.nth(2), lcd::LCDBus::Nybl(port_b.slice(0)));

    let mem = AddrMap::new([(0x6000u16..0x6010u16, Box::new(via))]);

    Hardware::new([Box::new(lcd)], Vec::from([Core::new(Memory::new(mem))]))
}

fn get_bios() -> Box<[u8; 32768]> {
    todo!()
}

fn main() {
    let bios = get_bios();
    let hardware = get_eater_hardware(bios.as_ref());
}
use std::ops::Range;

use w65c02s::{System, W65C02S};
use rangemap::map::RangeMap;

pub trait MemIO {
    fn read(&mut self, addr: u16) -> u8;

    fn write(&mut self, addr: u16, data: u8);
}

type MemDevice = Box<dyn MemIO>;

pub struct AddrMap {
    ranges: RangeMap<u16, usize>,
    devices: Vec<MemDevice>
}

impl AddrMap {
    pub fn new<const N: usize>(devices: [(Range<u16>, MemDevice); N]) -> Self {
        let mut r = RangeMap::new();
        let mut v = Vec::new();
        for (range, device) in devices {
            r.insert(range, v.len());
            v.push(device);
        }
        Self { ranges: r, devices: v }
    }

    pub fn get(&mut self, addr: u16) -> Option<&mut dyn MemIO> {
        if let Some(&index) = self.ranges.get(&addr) {
            Some(self.devices.get_mut(index).unwrap().as_mut())
        } else {
            None
        }
    }

    pub fn get_key_value(&mut self, addr: u16) -> Option<(Range<u16>, &mut dyn MemIO)> {
        if let Some((range, &index)) = self.ranges.get_key_value(&addr) {
            Some((range.clone(), self.devices.get_mut(index).unwrap().as_mut()))
        } else {
            None
        }
    }
}

pub struct Memory {
    mem: [u8; 0x10000],
    hardware: AddrMap,
}

impl Memory {
    pub fn new(hardware: AddrMap) -> Self {
        Self { mem: [0u8; 65536], hardware }
    }

    pub fn give_mem(&mut self) -> &mut [u8; 0x10000] {
        &mut self.mem
    }
}

impl System for Memory {
    fn read(&mut self, _cpu: &mut W65C02S, addr: u16) -> u8 {
        if let Some((range, hwd)) = self.hardware.get_key_value(addr) {
            hwd.read(addr - range.start)
        } else {
            self.mem[addr as usize]
        }
    }

    fn write(&mut self, _cpu: &mut W65C02S, addr: u16, data: u8) {
        if let Some((range, hwd)) = self.hardware.get_key_value(addr) {
            hwd.write(addr - range.start, data)
        } else {
            self.mem[addr as usize] = data;
        }
    }
}

pub struct Core {
    cpu: Box<W65C02S>,
    mem: Box<Memory>,
}

impl Core {
    pub fn new(mem: Memory) -> Self {
        Self { cpu: Box::new(W65C02S::new()), mem: Box::new(mem) }
    }

    pub fn tick(&mut self) {
        let _state = self.cpu.step(&mut *self.mem);

        todo!()
    }
}
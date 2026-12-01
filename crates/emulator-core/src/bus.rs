use crate::controller::floppy_disk::FloppyDiskController;
use crate::controller::interrupt::ProgrammableInterruptController;
use crate::controller::keyboard::KeyboardController;
use crate::controller::serial::Serial;
use crate::controller::timer::ProgrammableIntervalTimer;
use crate::memory::Memory;
use crate::port::Ports;
use crate::video::VideoAdapter;

#[derive(Debug)]
pub struct Bus {
    pub memory: Memory,
    pub ports: Ports,
    pub pic: ProgrammableInterruptController,
    pub video_adapter: VideoAdapter,
    pub serial: Serial,
    pub timer: ProgrammableIntervalTimer,
    pub keyboard_controller: KeyboardController,
    pub floppy_disk_controller: FloppyDiskController,
}

impl Bus {
    pub fn new(
        memory: Memory,
        pic: ProgrammableInterruptController,
        video_adapter: VideoAdapter,
        serial: Serial,
        timer: ProgrammableIntervalTimer,
        keyboard_controller: KeyboardController,
        floppy_disk_controller: FloppyDiskController,
    ) -> Self {
        Self {
            memory,
            ports: Ports::new(),
            pic,
            video_adapter,
            serial,
            timer,
            keyboard_controller,
            floppy_disk_controller,
        }
    }

    pub fn read_byte_from_port(&mut self, port: u16) -> u8 {
        match self.ports.byte_read_handler(port) {
            Some(reader) => reader(self, port),
            _ => panic!("unmapped byte read from port {port:#x}"),
        }
    }

    pub fn read_byte_from_memory(&self, address: u32) -> u8 {
        self.memory.read_byte(address)
    }

    pub fn read_word_from_port(&mut self, port: u16) -> u16 {
        let low = self.read_byte_from_port(port) as u16;
        let high = self.read_byte_from_port(port.wrapping_add(1)) as u16;
        (high << 8) | low
    }

    pub fn read_word_from_memory(&self, address: u32) -> u16 {
        self.memory.read_word(address)
    }

    pub fn write_byte_to_port(&mut self, port: u16, value: u8) {
        if let Some(writer) = self.ports.byte_write_handler(port) {
            writer(self, port, value);
        }
    }

    pub fn write_byte_to_memory(&mut self, address: u32, value: u8) {
        self.memory.write_byte(address, value);
    }

    pub fn write_word_to_port(&mut self, port: u16, value: u16) {
        self.write_byte_to_port(port, value as u8);
        self.write_byte_to_port(port.wrapping_add(1), (value >> 8) as u8);
    }

    pub fn write_word_to_memory(&mut self, address: u32, value: u16) {
        self.memory.write_word(address, value);
    }
}

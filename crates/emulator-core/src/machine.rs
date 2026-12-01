use crate::bios;
use crate::bus::Bus;
use crate::cpu::Cpu;
use std::io;
use std::path::Path;

pub struct Machine {
    cpu: Cpu,
    bus: Bus,
}

impl Machine {
    pub fn new(cpu: Cpu, bus: Bus) -> Self {
        Self { cpu, bus }
    }

    pub fn initialize(&mut self, bios_image_path: &Path) {
        let ports = &mut self.bus.ports;

        ports.register_byte_reader(&[0x20, 0x21], |bus, port_address| {
            bus.pic.read(port_address)
        });

        ports.register_byte_writer(&[0x20, 0x21], |bus, port_address, value| {
            bus.pic.write(port_address, value);
        });

        ports.register_byte_writer(&[0x3B4, 0x3B5, 0x3B8], |bus, port, value| {
            bus.video_adapter.write(port, value);
        });

        ports.register_byte_reader(&[0x3B5, 0x3BA], |bus, port| bus.video_adapter.read(port));

        ports.register_byte_writer(
            &[0x3F8, 0x3F9, 0x3FA, 0x3FB, 0x3FC, 0x3FD, 0x3FE, 0x3FF],
            |bus, _port, value| {
                bus.serial.write(value);
            },
        );

        ports.register_byte_reader(&[0x40, 0x41, 0x42], |bus, port| bus.timer.read(port));

        ports.register_byte_writer(
            &[0x40, 0x41, 0x42, 0x43],
            |bus, port_address, byte_value| {
                bus.timer.write(port_address, byte_value);
                if bus.timer.take_output_rising_edge(0) {
                    bus.pic.request(0);
                }
            },
        );

        ports.register_byte_reader(&[0x60], |bus, _| {
            bus.keyboard_controller.read_data(&mut bus.pic)
        });

        ports.register_byte_reader(&[0x3F4, 0x3F5], |bus, port| {
            bus.floppy_disk_controller.read(port)
        });

        ports.register_byte_writer(&[0x3F2, 0x3F5], |bus, port, value| {
            bus.floppy_disk_controller.write(port, value);
        });

        self.cpu.reset();

        bios::load(bios_image_path, &mut self.bus).unwrap();
    }

    pub fn step(&mut self) {
        let elapsed_ticks = self.timer_ticks_for_step();
        self.advance_timer_ticks(elapsed_ticks);

        self.cpu.step(&mut self.bus);
    }

    fn timer_ticks_for_step(&mut self) -> u32 {
        if self.cpu.halted() && self.cpu.can_accept_interrupt() {
            let interrupt_controller = &mut self.bus.pic;
            if interrupt_controller.get_pending().is_some() {
                return 0;
            }

            if interrupt_controller.read(0x21) & 1 == 0 {
                return self
                    .bus
                    .timer
                    .ticks_until_output_rising_edge(0)
                    .unwrap_or(1);
            }
        }

        1
    }

    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    pub fn bus(&self) -> &Bus {
        &self.bus
    }

    pub fn request_interrupt(&mut self, line: u8) {
        self.bus.pic.request(line);
    }

    pub fn advance_timer_ticks(&mut self, elapsed_ticks: u32) {
        self.bus.timer.advance_ticks(elapsed_ticks);
        self.timer_interrupt();
    }

    fn timer_interrupt(&mut self) {
        if self.bus.timer.take_output_rising_edge(0) {
            self.request_interrupt(0);
        }
    }

    pub fn push_scan_code(&mut self, value: u8) {
        self.bus
            .keyboard_controller
            .push_scan_code(value, &mut self.bus.pic);
    }

    pub fn insert_floppy_image(&mut self, path: &Path) -> io::Result<()> {
        self.bus.floppy_disk_controller.insert(path)
    }
}

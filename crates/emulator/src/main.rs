mod keyboard;

use emulator_core::bus::Bus;
use emulator_core::controller::floppy_disk::{self, FloppyDiskController};
use emulator_core::controller::interrupt::ProgrammableInterruptController;
use emulator_core::controller::keyboard::KeyboardController;
use emulator_core::controller::serial::Serial;
use emulator_core::controller::timer::ProgrammableIntervalTimer;
use emulator_core::cpu::Cpu;
use emulator_core::machine::Machine;
use emulator_core::memory::Memory;
use emulator_core::video::{AdapterKind, VideoAdapter};
use std::path::Path;

fn main() {
    let memory = Memory::new();
    let pic = ProgrammableInterruptController::new();
    let video_adapter = VideoAdapter::new(AdapterKind::Monochrome);
    let serial = Serial::new();
    let timer = ProgrammableIntervalTimer::new();
    let keyboard_controller = KeyboardController::new();
    let floppy_disk_controller = FloppyDiskController::new();

    let bus = Bus::new(
        memory,
        pic,
        video_adapter,
        serial,
        timer,
        keyboard_controller,
        floppy_disk_controller,
    );
    let cpu = Cpu::new();

    let mut machine = Machine::new(cpu, bus);
    machine
        .insert_floppy_image(Path::new("resources/boot.img"))
        .unwrap();

    let bios_image_path = Path::new("resources/bios.bin");
    machine.initialize(bios_image_path);

    let scan_codes = keyboard::read_scan_codes();
    loop {
        for scan_code in scan_codes.try_iter().flatten() {
            machine.push_scan_code(scan_code);
        }

        machine.step();
    }
}

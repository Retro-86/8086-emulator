mod keyboard;
pub mod gui;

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
use std::sync::mpsc;
use std::thread;
use std::thread::JoinHandle;

pub enum Commands {
    ScanCode(u8),
}

fn main() {
    let memory = Memory::new();
    let pic = ProgrammableInterruptController::new();
    let video_adapter = VideoAdapter::new(AdapterKind::Monochrome);
    let serial = Serial::new();
    let timer = ProgrammableIntervalTimer::new();
    let keyboard_controller = KeyboardController::new();
    let floppy_disk_controller = FloppyDiskController::new();

    let cpu = Cpu::new();
    let bus = Bus::new(
        memory,
        pic,
        video_adapter,
        serial,
        timer,
        keyboard_controller,
        floppy_disk_controller,
    );

    let mut machine = Machine::new(cpu, bus);
    machine
        .insert_floppy_image(Path::new("resources/boot.img"))
        .unwrap();

    let bios_image_path = Path::new("resources/bios.bin");
    machine.initialize(bios_image_path);

    let (emulator_thread_sender, _emulator_thread_handle) = run_emulation_loop(machine);

    gui::create_window(emulator_thread_sender);
}

pub fn run_emulation_loop(mut machine: Machine) -> (mpsc::Sender<Commands>, JoinHandle<()>) {
    const BATCH_SIZE: usize = 128;

    let (sender, receiver) = mpsc::channel::<Commands>();

    let handle = thread::spawn(move || {
        loop {
            for command in receiver.try_iter() {
                match command {
                    Commands::ScanCode(code) => machine.push_scan_code(code),
                }
            }

            for _ in 0..=BATCH_SIZE {
            machine.step();
            }
        }
    });

    (sender, handle)
}

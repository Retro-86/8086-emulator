use emulator_app::command::Command;
use emulator_app::event::Event;
use emulator_core::bus::Bus;
use emulator_core::controller::floppy_disk::FloppyDiskController;
use emulator_core::controller::interrupt::ProgrammableInterruptController;
use emulator_core::controller::keyboard::KeyboardController;
use emulator_core::controller::serial::Serial;
use emulator_core::controller::timer::ProgrammableIntervalTimer;
use emulator_core::cpu::Cpu;
use emulator_core::machine::Machine;
use emulator_core::memory::Memory;
use emulator_core::video::{AdapterKind, VideoAdapter};
use std::path::Path;
use std::process::exit;
use std::sync::mpsc;
use std::thread;
use std::thread::JoinHandle;

fn main() {
    let memory = Memory::new();
    let pic = ProgrammableInterruptController::new();
    let video_adapter = VideoAdapter::new(AdapterKind::Monochrome);

    let (event_sender, event_receiver) = async_channel::unbounded::<Event>();

    let serial = Serial::with_output_handler({
        let event_sender = event_sender.clone();

        move |value| {
            event_sender.try_send(Event::SerialOutput(value)).unwrap();
        }
    });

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

    let (command_sender, _thread_handle) = run_emulation_loop(machine);

    emulator_app::initialize(command_sender, event_receiver);
}

pub fn run_emulation_loop(mut machine: Machine) -> (mpsc::Sender<Command>, JoinHandle<()>) {
    const BATCH_SIZE: usize = 512;

    let (sender, receiver) = mpsc::channel::<Command>();

    let handle = thread::spawn(move || {
        loop {
            for command in receiver.try_iter() {
                match command {
                    Command::ScanCode(code) => machine.push_scan_code(code),
                    Command::Quit => {
                        //TODO graceful machine shutdown
                        exit(0);
                    }
                }
            }

            for _ in 0..=BATCH_SIZE {
                machine.step();
            }
        }
    });

    (sender, handle)
}

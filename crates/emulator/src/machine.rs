use emulator_app::event::{Event, EventBus};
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
use std::io;
use std::path::Path;

pub fn create_machine(event_bus: &EventBus) -> io::Result<Machine> {
    let serial = Serial::with_output_handler({
        let event_bus = event_bus.clone();

        move |byte| {
            let _ = event_bus.publish(Event::SerialOutput(byte));
        }
    });

    let bus = Bus::new(
        Memory::new(),
        ProgrammableInterruptController::new(),
        VideoAdapter::new(AdapterKind::Vga),
        serial,
        ProgrammableIntervalTimer::new(),
        KeyboardController::new(),
        FloppyDiskController::new(),
    );

    let mut machine = Machine::new(Cpu::new(), bus);

    let floppy_image_path = Path::new("resources/boot.img");
    machine.insert_floppy_image(floppy_image_path)?;

    let bios_path = Path::new("resources/bios.bin");
    machine.initialize(bios_path);

    Ok(machine)
}

mod machine;
pub mod runtime;

use crate::runtime::Runtime;
use emulator_app::command::Command;
use emulator_app::event::EventBus;

fn main() {
    let event_bus = EventBus::new(8192);

    let (command_sender, thread_handle) = Runtime::spawn(event_bus.clone());

    emulator_app::initialize(command_sender.clone(), event_bus);

    let _ = command_sender.send(Command::Quit);
    thread_handle.join().expect("Runtime thread panicked");
}

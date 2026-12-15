use crate::machine::create_machine;
use emulator_app::command::Command;
use emulator_app::event::{Event, EventBus, MachineState};
use emulator_core::machine::Machine;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread;
use std::thread::JoinHandle;

const BATCH_SIZE: usize = 512;

pub struct Runtime {
    machine: Option<Machine>,
    state: MachineState,
    event_bus: EventBus,
}

impl Runtime {
    pub fn new(event_bus: EventBus) -> Self {
        Self {
            machine: None,
            state: MachineState::PoweredOff,
            event_bus,
        }
    }

    pub fn spawn(event_bus: EventBus) -> (Sender<Command>, JoinHandle<()>) {
        let (sender, receiver) = mpsc::channel();

        let thread = thread::spawn(move || {
            Self::new(event_bus).run(receiver);
        });

        (sender, thread)
    }
}

impl Runtime {
    fn run(&mut self, receiver: Receiver<Command>) {
        loop {
            let command = match self.state {
                MachineState::Running => match receiver.try_recv() {
                    Ok(command) => Some(command),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => break,
                },
                MachineState::PoweredOff | MachineState::Paused => match receiver.recv() {
                    Ok(command) => Some(command),
                    Err(_) => break,
                },
            };

            if let Some(command) = command {
                if matches!(command, Command::Quit) {
                    break;
                }

                self.handle_command(command);
            }

            if self.state == MachineState::Running {
                if let Some(machine) = &mut self.machine {
                    for _ in 0..BATCH_SIZE {
                        machine.step();
                    }
                }
            }
        }
    }

    fn handle_command(&mut self, command: Command) {
        match command {
            Command::PowerOn => self.power_on(),
            Command::PowerOff => self.power_off(),
            Command::Pause => {
                if self.state == MachineState::Running {
                    self.set_state(MachineState::Paused);
                }
            }
            Command::Resume => {
                if self.state == MachineState::Paused {
                    self.set_state(MachineState::Running);
                }
            }
            Command::ScanCode(code) => {
                if let Some(machine) = &mut self.machine {
                    machine.push_scan_code(code);
                }
            }
            Command::Quit => {}
        }
    }

    fn power_on(&mut self) {
        if self.machine.is_some() {
            return;
        }

        match create_machine(&self.event_bus) {
            Ok(machine) => {
                self.machine = Some(machine);
                self.set_state(MachineState::Running);
            }

            Err(error) => {
                let _ = self.event_bus.publish(Event::Error(error.to_string()));
            }
        }
    }

    fn power_off(&mut self) {
        self.machine = None;
        self.set_state(MachineState::PoweredOff);
    }

    fn set_state(&mut self, state: MachineState) {
        self.state = state;
        let _ = self.event_bus.publish(Event::MachineStateChanged(state));
    }
}

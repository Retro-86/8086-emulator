use std::sync::mpsc::{SendError, Sender};

pub enum Command {
    ScanCode(u8),
    Quit,
}

#[derive(Clone)]
pub struct EmulatorHandle {
    sender: Sender<Command>,
}

impl EmulatorHandle {
    pub fn new(sender: Sender<Command>) -> EmulatorHandle {
        EmulatorHandle { sender }
    }

    pub fn push_scan_code(&self, value: u8) -> Result<(), SendError<Command>> {
        self.sender.send(Command::ScanCode(value))
    }
}

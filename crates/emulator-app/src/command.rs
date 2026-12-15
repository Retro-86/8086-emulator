use std::sync::mpsc::{SendError, Sender};

#[derive(Debug)]
pub enum Command {
    PowerOn,
    PowerOff,
    Pause,
    Resume,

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

    pub fn send(&self, command: Command) -> Result<(), SendError<Command>> {
        self.sender.send(command)
    }

    pub fn power_on(&self) -> Result<(), SendError<Command>> {
        self.send(Command::PowerOn)
    }

    pub fn power_off(&self) -> Result<(), SendError<Command>> {
        self.send(Command::PowerOff)
    }

    pub fn pause(&self) -> Result<(), SendError<Command>> {
        self.send(Command::Pause)
    }

    pub fn resume(&self) -> Result<(), SendError<Command>> {
        self.send(Command::Resume)
    }

    pub fn reset(&self) -> Result<(), SendError<Command>> {
        self.send(Command::PowerOff)?;
        self.send(Command::PowerOn)
    }

    pub fn quit(&self) -> Result<(), SendError<Command>> {
        self.send(Command::Quit)
    }

    pub fn push_scan_code(&self, value: u8) -> Result<(), SendError<Command>> {
        self.sender.send(Command::ScanCode(value))
    }
}

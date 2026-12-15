use async_broadcast::{InactiveReceiver, Receiver, Sender, TrySendError, broadcast};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachineState {
    PoweredOff,
    Running,
    Paused,
}
#[derive(Debug, Clone)]
pub enum Event {
    SerialOutput(u8),
    MachineStateChanged(MachineState),
    Error(String),
}

#[derive(Clone)]
pub struct EventBus {
    sender: Sender<Event>,
    _receiver: InactiveReceiver<Event>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, receiver) = broadcast(capacity);

        Self {
            sender,
            _receiver: receiver.deactivate(),
        }
    }

    pub fn publish(&self, event: Event) -> Result<(), TrySendError<Event>> {
        self.sender.try_broadcast(event).map(|_| ())
    }

    pub fn subscribe(&self) -> Receiver<Event> {
        self.sender.new_receiver()
    }
}

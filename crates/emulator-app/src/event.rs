use crate::workspace::Workspace;
use async_channel::Receiver;
use gpui_kit::{App, Entity, Task};

#[derive(Debug)]
pub enum Event {
    SerialOutput(u8),
}

pub struct EventHandler {
    _task: Task<()>,
}

impl EventHandler {
    pub fn new(
        receiver: Receiver<Event>,
        workspace: &Entity<Workspace>,
        context: &mut App,
    ) -> Self {
        let workspace = workspace.downgrade();

        let task = context.spawn(async move |context| {
            while let Ok(event) = receiver.recv().await {
                let result = workspace.update(context, |workspace, context| {
                    Self::handle_event(event, workspace, context);
                });

                if result.is_err() {
                    break;
                }
            }
        });

        Self { _task: task }
    }

    fn handle_event(
        event: Event,
        workspace: &mut Workspace,
        context: &mut gpui_kit::Context<Workspace>,
    ) {
        match event {
            Event::SerialOutput(byte) => {
                workspace.write_serial(byte, context);
            }
        }
    }
}

use crate::command::{Command, EmulatorHandle};
use crate::event::{Event, EventHandler};
use crate::workspace::Workspace;
use gpui_kit::base::async_util::Receiver;
use gpui_kit::{
    AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled, TaskExt,
    Window, WindowBounds, WindowOptions, application, assets, div, init, open_window, point, px,
    size,
};
use std::sync::mpsc::Sender;

struct Application {
    emulator_handle: EmulatorHandle,
    _event_handler: EventHandler,
    workspace: Entity<Workspace>,
}

impl Application {
    pub fn new(
        window: &mut Window,
        context: &mut Context<Application>,
        emulator_handle: EmulatorHandle,
        event_receiver: Receiver<Event>,
    ) -> Self {
        let workspace =
            context.new(|context| Workspace::new(window, context, emulator_handle.clone()));

        let event_handler = EventHandler::new(event_receiver, &workspace, context);

        Self {
            emulator_handle,
            _event_handler: event_handler,
            workspace,
        }
    }
}

impl Render for Application {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().overflow_hidden().child(
            div()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .child(self.workspace.clone()),
        )
    }
}

pub fn initialize(command_sender: Sender<Command>, event_receiver: Receiver<Event>) {
    application()
        .with_assets(assets::Assets)
        .run(move |context| {
            init(context);

            let mut window_options = WindowOptions::default();

            window_options.window_bounds = Some(WindowBounds::Windowed(Bounds {
                origin: point(px(100.0), px(100.0)),
                size: size(px(640.0), px(480.0)),
            }));

            open_window(window_options, context, move |window, context| {
                context.new(|context| {
                    let emulator_handle = EmulatorHandle::new(command_sender);

                    Application::new(window, context, emulator_handle, event_receiver)
                })
            })
            .detach_and_log_err(context);
        })
}

use crate::actions::{emulator, application};
use crate::command::{Command, EmulatorHandle};
use crate::event::EventBus;
use crate::menu;
use crate::workspace::Workspace;
use gpui_kit::{
    AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, TaskExt, Window, WindowBounds, WindowOptions, application, assets, div, init,
    open_window, point, px, size,
};
use std::sync::mpsc::{SendError, Sender};

struct Application {
    emulator_handle: EmulatorHandle,
    workspace: Entity<Workspace>,
}

impl Application {
    pub fn new(
        window: &mut Window,
        context: &mut Context<Application>,
        emulator_handle: EmulatorHandle,
        event_bus: EventBus,
    ) -> Self {
        menu::initialize(context);

        let workspace_emulator_handle = emulator_handle.clone();
        let workspace = context.new(move |context| {
            Workspace::new(
                window,
                context,
                workspace_emulator_handle.clone(),
                event_bus,
            )
        });

        let _ = emulator_handle.power_on();

        Self {
            emulator_handle,
            workspace,
        }
    }

    fn emulator_action<A: 'static>(
        run: fn(&EmulatorHandle) -> Result<(), SendError<Command>>,
    ) -> impl Fn(&mut Self, &A, &mut Window, &mut Context<Self>) + 'static {
        move |this, _, _, _| {
            if let Err(error) = run(&this.emulator_handle) {
                eprintln!("{error}");
            }
        }
    }

    fn quit(&self, context: &mut Context<Application>) {
        self.emulator_handle.quit().unwrap();
        context.quit()
    }
}

impl Render for Application {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("application")
            .size_full()
            .flex()
            .flex_col()
            .on_action(context.listener(Self::emulator_action::<emulator::PowerOn>(EmulatorHandle::power_on)))
            .on_action(
                context.listener(Self::emulator_action::<emulator::PowerOff>(EmulatorHandle::power_off)),
            )
            .on_action(context.listener(Self::emulator_action::<emulator::Resume>(EmulatorHandle::resume)))
            .on_action(context.listener(Self::emulator_action::<emulator::Pause>(EmulatorHandle::pause)))
            .on_action(context.listener(Self::emulator_action::<emulator::Reset>(EmulatorHandle::reset)))
            .on_action(context.listener(|this, _: &application::Quit, _, context| this.quit(context)))
            .child(self.workspace.clone())
    }
}

pub fn initialize(command_sender: Sender<Command>, event_bus: EventBus) {
    application()
        .with_assets(assets::Assets)
        .run(move |context| {
            init(context);

            let mut window_options = WindowOptions::default();

            window_options.window_bounds = Some(WindowBounds::Windowed(Bounds {
                origin: point(px(100.0), px(100.0)),
                size: size(px(640.0), px(480.0)),
            }));

            if let Some(titlebar) = window_options.titlebar.as_mut() {
                titlebar.appears_transparent = true;
            }

            open_window(window_options, context, move |window, context| {
                context.new(|context| {
                    let emulator_handle = EmulatorHandle::new(command_sender);

                    Application::new(window, context, emulator_handle, event_bus)
                })
            })
            .detach_and_log_err(context);
        })
}

use crate::keyboard::ascii_to_scan_code;
use crate::{Commands, keyboard};
use gpui_kit::{application, assets, div, init, open_window, App, AppContext, Context, IntoElement, Render, TaskExt, Window, WindowBounds, WindowOptions, Bounds, point, px, size};
use std::sync::mpsc::Sender;

struct Application;

impl Render for Application {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

pub fn create_window(emulator_thread_sender: Sender<Commands>) {
    application().with_assets(assets::Assets).run(|context| {
        init(context);

        let mut window_options = WindowOptions::default();

        window_options.window_bounds = Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(320.0), px(240.0)),
        }));

        open_window(window_options, context, |window, context| {
            create_input_handler(window, context, emulator_thread_sender);

            context.new(|_| Application)
        })
        .detach_and_log_err(context);
    })
}

pub fn create_input_handler(window: &mut Window, context: &mut App, sender: Sender<Commands>) {
    let window_handle = window.window_handle();

    context
        .intercept_keystrokes(move |event, window, context| {
            if window.window_handle() != window_handle {
                return;
            }

            if let Some(scan_code) =
                keyboard::keystroke_to_ascii(&event.keystroke).and_then(ascii_to_scan_code)
            {
                sender.send(Commands::ScanCode(scan_code)).unwrap();
            }

            context.stop_propagation();
        })
        .detach();
}

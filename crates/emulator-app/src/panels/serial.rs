use gpui_kit::{
    App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, InteractiveElement,
    IntoElement, KeyDownEvent, Keystroke, MouseButton, ParentElement, Render, Styled, Task, Window,
    div,
};

use crate::command::EmulatorHandle;
use crate::components::terminal::Terminal;
use crate::event::{Event, EventBus};
use emulator_core::controller::keyboard::ascii_to_scan_code;
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};

pub struct SerialPanel {
    terminal: Entity<Terminal>,
    emulator_handle: EmulatorHandle,
    focus_handle: FocusHandle,

    _event_task: Task<()>,
}

impl SerialPanel {
    pub fn new(
        context: &mut Context<Self>,
        emulator_handle: EmulatorHandle,
        event_bus: &EventBus,
    ) -> Self {
        let terminal = context.new(|_| Terminal::new(80, 25));

        let mut subscription = event_bus.subscribe();
        let event_task = context.spawn(async move |this, context| {
            while let Ok(event) = subscription.recv().await {
                if let Event::SerialOutput(byte) = event {
                    if this
                        .update(context, |panel, context| {
                            panel.write(byte, context);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        });

        Self {
            terminal,
            emulator_handle,
            focus_handle: context.focus_handle(),
            _event_task: event_task,
        }
    }

    pub fn write(&mut self, value: u8, context: &mut Context<Self>) {
        self.write_bytes(&[value], context);
    }

    pub fn write_bytes(&mut self, bytes: &[u8], context: &mut Context<Self>) {
        self.terminal.update(context, |terminal, context| {
            terminal.write(bytes, context);
        });
    }

    pub fn clear(&mut self, context: &mut Context<Self>) {
        self.terminal.update(context, |terminal, context| {
            terminal.clear(context);
        });
    }

    fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if let Some(scan_code) = keystroke_to_ascii(&event.keystroke).and_then(ascii_to_scan_code) {
            if let Err(error) = self.emulator_handle.push_scan_code(scan_code) {
                eprintln!("Failed to send scan code: {error}");
            }

            context.stop_propagation();
        }
    }

    fn on_mouse_down(
        &mut self,
        _event: &gpui_kit::MouseDownEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.focus_handle.focus(window, context);
    }
}

impl EventEmitter<PanelEvent> for SerialPanel {}

impl Focusable for SerialPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for SerialPanel {
    fn panel_name(&self) -> &'static str {
        "SerialPanel"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for SerialPanel {
    fn title(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        "Serial"
    }

    fn inner_padding(&self, _: &App) -> bool {
        false
    }
}

impl Render for SerialPanel {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("serial-panel")
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .track_focus(&self.focus_handle)
            .on_key_down(context.listener(Self::on_key_down))
            .on_mouse_down(MouseButton::Left, context.listener(Self::on_mouse_down))
            .child(self.terminal.clone())
    }
}

fn keystroke_to_ascii(keystroke: &Keystroke) -> Option<u8> {
    if let Some(byte) = keystroke.key_char.as_deref().and_then(single_ascii_byte) {
        return Some(byte);
    }

    match keystroke.key.as_str() {
        "escape" => Some(0x1B),
        "backspace" => Some(0x08),
        "tab" => Some(0x09),
        "enter" => Some(b'\r'),
        "space" => Some(b' '),
        other => single_ascii_byte(other),
    }
}

fn single_ascii_byte(string: &str) -> Option<u8> {
    let bytes = string.as_bytes();
    (bytes.len() == 1 && bytes[0].is_ascii()).then_some(bytes[0])
}

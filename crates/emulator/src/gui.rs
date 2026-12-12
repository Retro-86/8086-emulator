use crate::keyboard::ascii_to_scan_code;
use crate::{Commands, keyboard};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::{
    AnyElement, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Render, Styled, TaskExt, Window, WindowBounds,
    WindowOptions, application, assets, div, init, open_window, point, px, size,
};
use std::sync::mpsc::Sender;

struct Application {
    tabs: Vec<Box<dyn TabWithContent>>,
    selected_tab: usize,
}

impl Render for Application {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let tabs = TabBar::new("view-tab-bar")
            .underline()
            .selected_index(self.selected_tab)
            .children(self.tabs.iter().map(|page| Tab::new().label(page.label())))
            .on_click(context.listener(|this, index, _, context| {
                this.selected_tab = *index;
                context.notify();
            }));

        let content = self.tabs.get(self.selected_tab).map(|page| page.render());

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(tabs)
            .child(div().flex_1().min_h_0().children(content))
    }
}

pub fn create_window(emulator_thread_sender: Sender<Commands>) {
    application().with_assets(assets::Assets).run(move |context| {
        init(context);

        let mut window_options = WindowOptions::default();

        window_options.window_bounds = Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(320.0), px(240.0)),
        }));

        let serial_tab = context.new(|context| {
            SerialTab::new(context.focus_handle(), emulator_thread_sender.clone())
        });

        let tabs: Vec<Box<dyn TabWithContent>> = vec![Box::new(serial_tab)];

        open_window(window_options, context, |_window, context| {
            context.new(|_| Application {
                selected_tab: 0,
                tabs,
            })
        })
        .detach_and_log_err(context);
    })
}

trait TabWithContent {
    fn label(&self) -> String;
    fn render(&self) -> AnyElement;
}

pub struct SerialTab {
    focus_handle: FocusHandle,
    sender: Sender<Commands>,
}

impl SerialTab {
    pub fn new(focus_handle: FocusHandle, sender: Sender<Commands>) -> Self {
        Self {
            focus_handle,
            sender,
        }
    }

    fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if let Some(scan_code) =
            keyboard::keystroke_to_ascii(&event.keystroke).and_then(ascii_to_scan_code)
        {
            let _ = self.sender.send(Commands::ScanCode(scan_code));
            context.stop_propagation();
        }
    }
}

impl Render for SerialTab {
    fn render(&mut self, _window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("serial-view")
            .size_full()
            .track_focus(&self.focus_handle)
            .on_key_down(context.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, _, window, context| {
                    this.focus_handle.focus(window, context);
                }),
            )
    }
}

impl TabWithContent for Entity<SerialTab> {
    fn label(&self) -> String {
        "Serial".to_string()
    }

    fn render(&self) -> AnyElement {
        self.clone().into_any_element()
    }
}

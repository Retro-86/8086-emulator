use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement, IntoElement, Render,
    Styled, Window, div, rgb,
};

use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};

pub struct DisplayPanel {
    focus_handle: FocusHandle,
}

impl DisplayPanel {
    pub fn new(context: &mut Context<Self>) -> Self {
        Self {
            focus_handle: context.focus_handle(),
        }
    }
}

impl EventEmitter<PanelEvent> for DisplayPanel {}

impl Focusable for DisplayPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for DisplayPanel {
    fn panel_name(&self) -> &'static str {
        "Display Panel"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for DisplayPanel {
    fn title(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        "Display"
    }

    fn inner_padding(&self, _: &App) -> bool {
        false
    }
}

impl Render for DisplayPanel {
    fn render(&mut self, _window: &mut Window, _context: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("display-panel")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(rgb(0))
            .flex()
    }
}

mod buffer;
mod render;
mod selection;

use self::buffer::Buffer;
use self::selection::Position;
use gpui_kit::{
    App, Context, FocusHandle, Focusable, ScrollHandle, ScrollStrategy, UniformListScrollHandle, px,
};

const COLUMNS: usize = 80;
const LINE_HEIGHT: f32 = 18.0;

pub struct Terminal {
    buffer: Buffer,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    selection: Option<(Position, Position)>,
    selecting: bool,
}

impl Terminal {
    pub fn new(context: &mut Context<Self>) -> Self {
        Self {
            buffer: Buffer::new(),
            focus: context.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            selection: None,
            selecting: false,
        }
    }

    pub fn write(&mut self, bytes: &[u8], context: &mut Context<Self>) {
        let follow = self.follows_output();
        let line_count = self.buffer.lines.len();

        let removed = self.buffer.write(bytes);

        if removed != 0 {
            self.trim_selection(removed);
        }

        if follow && (removed != 0 || self.buffer.lines.len() != line_count) {
            self.scroll.scroll_to_bottom();
        } else if removed != 0 {
            self.preserve_scroll(removed);
        }

        if bytes != b"\r" || !Self::redraw_on_next_frame(context) {
            context.notify();
        }
    }

    fn redraw_on_next_frame(context: &mut Context<Self>) -> bool {
        let terminal = context.entity_id();
        context
            .with_window(terminal, |window, _| {
                window.on_next_frame(move |_, context| context.notify(terminal));
            })
            .is_some()
    }

    pub fn clear(&mut self, context: &mut Context<Self>) {
        self.buffer = Buffer::new();
        self.selection = None;
        self.selecting = false;

        self.scroll.scroll_to_item_strict(0, ScrollStrategy::Top);
        context.notify();
    }

    fn follows_output(&self) -> bool {
        self.scroll.is_scrolled_to_end() != Some(false)
            && self.selected_range().is_none()
            && !self.selecting
    }

    fn preserve_scroll(&self, removed: usize) {
        let scroll = self.scroll_handle();
        let mut offset = scroll.offset();

        offset.y = (offset.y + px(LINE_HEIGHT * removed as f32)).min(px(0.0));
        scroll.set_offset(offset);
    }

    fn scroll_handle(&self) -> ScrollHandle {
        self.scroll.0.borrow().base_handle.clone()
    }
}

impl Focusable for Terminal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

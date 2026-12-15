use super::render::cell_width;
use super::{LINE_HEIGHT, Terminal};
use gpui_kit::{
    ClipboardItem, Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Window,
};
use std::ops::Range;

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub row: usize,
    pub column: usize,
}

impl Terminal {
    pub fn selected_range(&self) -> Option<Range<Position>> {
        let (anchor, head) = self.selection?;
        let start = anchor.min(head);
        let end = anchor.max(head);

        (start < end).then_some(start..end)
    }

    pub fn trim_selection(&mut self, removed: usize) {
        if let Some((anchor, head)) = &mut self.selection {
            for position in [anchor, head] {
                if position.row < removed {
                    *position = Position::default();
                } else {
                    position.row -= removed;
                }
            }
        }
    }

    pub fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let position = self.position_at(event.position, cell_width(window));
        let anchor = match self.selection {
            Some((anchor, _)) if event.modifiers.shift => anchor,
            _ => position,
        };

        self.focus.focus(window, context);
        self.selection = Some((anchor, position));
        self.selecting = true;

        context.notify();
    }

    pub fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if !self.selecting || event.pressed_button != Some(MouseButton::Left) {
            return;
        }

        let position = self.position_at(event.position, cell_width(window));
        if let Some((_, head)) = &mut self.selection {
            *head = position;
        }

        context.notify();
    }

    pub fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
    }

    pub fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        context: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if !key.modifiers.control && !key.modifiers.platform {
            return;
        }

        match key.key.as_str() {
            "a" => self.select_all(context),
            "c" => self.copy_selection(context),
            _ => return,
        }

        context.stop_propagation();
    }

    fn position_at(&self, mouse: Point<Pixels>, cell_width: Pixels) -> Position {
        let scroll = self.scroll_handle();
        let point = mouse - scroll.bounds().origin - scroll.offset();

        let row =
            ((f32::from(point.y) / LINE_HEIGHT).floor() as usize).min(self.buffer.lines.len() - 1);
        let column = ((point.x / cell_width).round() as usize).min(self.buffer.lines[row].len());

        Position { row, column }
    }

    fn select_all(&mut self, context: &mut Context<Self>) {
        let end = Position {
            row: self.buffer.lines.len() - 1,
            column: self.buffer.lines.back().unwrap().len(),
        };

        self.selection = Some((Position::default(), end));
        context.notify();
    }

    fn copy_selection(&self, context: &mut Context<Self>) {
        let Some(range) = self.selected_range() else {
            return;
        };

        let mut text = String::new();
        for row in range.start.row..=range.end.row {
            let line = &self.buffer.lines[row];
            let columns = selected_columns(&range, row, line.len());
            if row != range.start.row {
                text.push('\n');
            }

            text.extend(line[columns].iter().copied().map(char::from));
        }

        context.write_to_clipboard(ClipboardItem::new_string(text));
    }
}

pub fn selected_columns(range: &Range<Position>, row: usize, width: usize) -> Range<usize> {
    let start = if row == range.start.row {
        range.start.column.min(width)
    } else {
        0
    };

    let end = if row == range.end.row {
        range.end.column.min(width)
    } else {
        width
    };

    start..end
}

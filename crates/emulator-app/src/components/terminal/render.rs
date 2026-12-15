use super::selection::{Position, selected_columns};
use super::{COLUMNS, LINE_HEIGHT, Terminal};
use gpui_kit::component::scroll::{ScrollableElement, ScrollbarAxis};
use gpui_kit::{
    Context, Div, HighlightStyle, InteractiveElement, IntoElement, ListHorizontalSizingBehavior,
    MouseButton, ParentElement, Pixels, Render, Rgba, Styled, StyledText, UniformList, Window, div,
    font, px, rgb, uniform_list,
};
use std::ops::Range;

const FONT_FAMILY: &str = "Consolas";
const FONT_SIZE: f32 = 14.0;

impl Render for Terminal {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("terminal")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(0x0C0C0C))
            .text_color(rgb(0xCCCCCC))
            .font_family(FONT_FAMILY)
            .text_size(px(FONT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .track_focus(&self.focus)
            .on_mouse_down(MouseButton::Left, context.listener(Self::on_mouse_down))
            .on_mouse_move(context.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, context.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, context.listener(Self::on_mouse_up))
            .on_key_down(context.listener(Self::on_key_down))
            .child(self.render_lines(cell_width(window), context))
            .scrollbar(&self.scroll, ScrollbarAxis::Both)
    }
}

impl Terminal {
    fn render_lines(&self, cell_width: Pixels, context: &Context<Self>) -> UniformList {
        let terminal = context.entity();
        uniform_list(
            "terminal-lines",
            self.buffer.lines.len(),
            move |range, _, context| {
                let terminal = terminal.read(context);
                let selection = terminal.selected_range();
                range
                    .map(|index| terminal.render_line(index, cell_width, selection.as_ref()))
                    .collect()
            },
        )
        .size_full()
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.scroll)
    }

    fn render_line(
        &self,
        index: usize,
        cell_width: Pixels,
        selection: Option<&Range<Position>>,
    ) -> Div {
        let line = &self.buffer.lines[index];
        let cursor = (index + 1 == self.buffer.lines.len()).then_some(self.buffer.cursor_column());
        let selection = selection
            .filter(|range| (range.start.row..=range.end.row).contains(&index))
            .map(|range| selected_columns(range, index, line.len()));

        div()
            .relative()
            .w(cell_width * COLUMNS as f32)
            .h(px(LINE_HEIGHT))
            .whitespace_nowrap()
            .children(selection.map(|columns| cell_background(columns, cell_width, rgb(0x264F78))))
            .children(
                cursor.map(|column| cell_background(column..column + 1, cell_width, rgb(0xCCCCCC))),
            )
            .child(render_text(line, cursor))
    }
}

pub fn cell_width(window: &Window) -> Pixels {
    let text = window.text_system();
    text.layout_width(text.resolve_font(&font(FONT_FAMILY)), px(FONT_SIZE), 'M')
}

fn cell_background(columns: Range<usize>, cell_width: Pixels, color: Rgba) -> Div {
    div()
        .absolute()
        .top_0()
        .left(cell_width * columns.start as f32)
        .w(cell_width * columns.len() as f32)
        .h_full()
        .bg(color)
}

fn render_text(line: &[u8], cursor: Option<usize>) -> StyledText {
    let text: String = line.iter().copied().map(char::from).collect();
    let highlight = cursor.and_then(|column| {
        let (start, character) = text.char_indices().nth(column)?;
        let style = HighlightStyle {
            color: Some(rgb(0x0C0C0C).into()),
            ..Default::default()
        };

        Some((start..start + character.len_utf8(), style))
    });

    StyledText::new(text).with_highlights(highlight)
}

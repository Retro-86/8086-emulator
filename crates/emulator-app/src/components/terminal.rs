use gpui_kit::component::ElementExt;
use gpui_kit::{
    Context, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, font, px, rgb,
};

const FONT_FAMILY: &str = "Consolas";
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 18.0;

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub character: u8,
    pub foreground: u8,
    pub background: u8,
    pub attributes: u8,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            character: b' ',
            foreground: 7,
            background: 0,
            attributes: 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
}

pub struct Buffer {
    cells: Vec<Cell>,
    columns: usize,
    rows: usize,
    cursor: Cursor,
    wrap_pending: bool,
}

impl Buffer {
    pub fn new(columns: usize, rows: usize) -> Self {
        assert!(columns > 0 && rows > 0);

        Self {
            cells: vec![Cell::default(); columns * rows],
            columns,
            rows,
            cursor: Cursor::default(),
            wrap_pending: false,
        }
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    fn offset(&self, x: usize, y: usize) -> usize {
        y * self.columns + x
    }

    pub fn cell(&self, x: usize, y: usize) -> Option<&Cell> {
        if x >= self.columns || y >= self.rows {
            return None;
        }

        self.cells.get(self.offset(x, y))
    }

    pub fn row(&self, y: usize) -> Option<&[Cell]> {
        if y >= self.rows {
            return None;
        }

        let offset = y * self.columns;

        Some(&self.cells[offset..offset + self.columns])
    }

    pub fn lines(&self) -> impl Iterator<Item = &[Cell]> {
        self.cells.chunks_exact(self.columns)
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    fn line_feed(&mut self) {
        if self.cursor.y + 1 < self.rows {
            self.cursor.y += 1;
        } else {
            self.scroll_up();
        }
    }

    fn scroll_up(&mut self) {
        self.cells.copy_within(self.columns.., 0);

        let last_row = (self.rows - 1) * self.columns;

        self.cells[last_row..].fill(Cell::default());
    }

    pub fn resize(&mut self, columns: usize, rows: usize) {
        assert!(columns > 0 && rows > 0);

        if self.columns == columns && self.rows == rows {
            return;
        }

        let mut cells = vec![Cell::default(); columns * rows];

        let copy_columns = self.columns.min(columns);
        let copy_rows = self.rows.min(rows);

        for y in 0..copy_rows {
            let old_offset = y * self.columns;
            let new_offset = y * columns;

            cells[new_offset..new_offset + copy_columns]
                .copy_from_slice(&self.cells[old_offset..old_offset + copy_columns]);
        }

        self.cells = cells;
        self.columns = columns;
        self.rows = rows;

        self.cursor.x = self.cursor.x.min(columns - 1);
        self.cursor.y = self.cursor.y.min(rows - 1);
        self.wrap_pending = false;
    }

    pub fn set_cursor(&mut self, x: usize, y: usize) {
        self.cursor.x = x.min(self.columns - 1);
        self.cursor.y = y.min(self.rows - 1);
        self.wrap_pending = false;
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());

        self.cursor = Cursor::default();
        self.wrap_pending = false;
    }

    pub fn clear_line(&mut self) {
        let offset = self.cursor.y * self.columns;

        self.cells[offset..offset + self.columns].fill(Cell::default());
    }
}

impl Buffer {
    pub fn write(&mut self, byte: u8) {
        match byte {
            b'\r' => {
                self.cursor.x = 0;
                self.wrap_pending = false;
            }

            b'\n' => {
                self.wrap_pending = false;
                self.line_feed();
            }

            0x08 => {
                self.wrap_pending = false;
                self.cursor.x = self.cursor.x.saturating_sub(1);
            }

            b'\t' => {
                self.wrap_pending = false;

                let next_tab = (self.cursor.x / 8 + 1) * 8;

                self.cursor.x = next_tab.min(self.columns - 1);
            }

            0x20..=0x7E | 0x80..=0xFF => {
                self.write_character(byte);
            }

            _ => {}
        }
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write(byte);
        }
    }

    fn write_character(&mut self, character: u8) {
        if self.wrap_pending {
            self.cursor.x = 0;
            self.line_feed();
            self.wrap_pending = false;
        }

        let offset = self.offset(self.cursor.x, self.cursor.y);

        self.cells[offset].character = character;

        if self.cursor.x + 1 < self.columns {
            self.cursor.x += 1;
        } else {
            self.wrap_pending = true;
        }
    }
}

pub struct Terminal {
    buffer: Buffer,
}

impl Terminal {
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            buffer: Buffer::new(columns, rows),
        }
    }

    pub fn write(&mut self, bytes: &[u8], context: &mut Context<Self>) {
        self.buffer.write_bytes(bytes);
        context.notify();
    }

    pub fn resize(&mut self, columns: usize, rows: usize, context: &mut Context<Self>) {
        if self.buffer.columns() == columns && self.buffer.rows() == rows {
            return;
        }

        self.buffer.resize(columns, rows);
        context.notify();
    }

    pub fn clear(&mut self, context: &mut Context<Self>) {
        self.buffer.clear();
        context.notify();
    }

    fn character_width(window: &Window) -> Pixels {
        let text_system = window.text_system();
        let font_id = text_system.resolve_font(&font(FONT_FAMILY));

        text_system.layout_width(font_id, px(FONT_SIZE), 'M')
    }
}

impl Render for Terminal {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        let terminal = context.entity().downgrade();

        let character_width = Self::character_width(window);

        let columns = self.buffer.columns();
        let rows = self.buffer.rows();
        let cursor = self.buffer.cursor();

        div()
            .size_full()
            .relative()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .bg(rgb(0x0C0C0C))
            .text_color(rgb(0xCCCCCC))
            .font_family(FONT_FAMILY)
            .text_size(px(FONT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .on_prepaint(move |bounds, window, _context| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                let cell_width = f32::from(character_width);

                if cell_width <= 0.0 || width < cell_width || height < LINE_HEIGHT {
                    return;
                }

                let new_columns = (width / cell_width).floor() as usize;

                let new_rows = (height / LINE_HEIGHT).floor() as usize;

                if columns == new_columns && rows == new_rows {
                    return;
                }

                window.on_next_frame(move |_, context| {
                    let _ = terminal.update(context, |terminal, context| {
                        terminal.resize(new_columns, new_rows, context);
                    });
                });
            })
            .children(self.buffer.lines().enumerate().map(|(y, cells)| {
                let row = div()
                    .flex()
                    .flex_shrink_0()
                    .h(px(LINE_HEIGHT))
                    .whitespace_nowrap();

                if y != cursor.y {
                    let text: String = cells.iter().map(|cell| cell.character as char).collect();

                    return row.child(text);
                }

                let before: String = cells[..cursor.x]
                    .iter()
                    .map(|cell| cell.character as char)
                    .collect();

                let after: String = cells[cursor.x + 1..]
                    .iter()
                    .map(|cell| cell.character as char)
                    .collect();

                let character = cells[cursor.x].character;

                row.child(before)
                    .child(
                        div()
                            .w(character_width)
                            .h(px(LINE_HEIGHT))
                            .flex_shrink_0()
                            .bg(rgb(0xCCCCCC))
                            .text_color(rgb(0x0C0C0C))
                            .child((character as char).to_string()),
                    )
                    .child(after)
            }))
    }
}

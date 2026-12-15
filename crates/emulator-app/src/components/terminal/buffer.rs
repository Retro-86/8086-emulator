use super::COLUMNS;
use std::collections::VecDeque;

const HISTORY_LINES: usize = 10_000;

pub struct Buffer {
    pub lines: VecDeque<Vec<u8>>,
    column: usize,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            lines: VecDeque::from([Vec::new()]),
            column: 0,
        }
    }

    pub fn cursor_column(&self) -> usize {
        self.column.min(COLUMNS - 1)
    }

    pub fn write(&mut self, bytes: &[u8]) -> usize {
        let mut removed = 0;
        for &byte in bytes {
            match byte {
                b'\r' => self.column = 0,
                b'\n' => {
                    self.column = self.cursor_column();
                    removed += self.line_feed();
                }
                0x08 => self.column = self.cursor_column().saturating_sub(1),
                b'\t' => self.column = ((self.cursor_column() / 8 + 1) * 8).min(COLUMNS - 1),
                0x20..=0x7E | 0x80..=0xFF => {
                    if self.column == COLUMNS {
                        removed += self.line_feed();
                        self.column = 0;
                    }
                    self.write_character(byte);
                }
                _ => {}
            }
        }

        removed
    }

    fn line_feed(&mut self) -> usize {
        self.lines.push_back(Vec::new());
        if self.lines.len() > HISTORY_LINES {
            self.lines.pop_front();
            return 1;
        }

        0
    }

    fn write_character(&mut self, byte: u8) {
        let line = self.lines.back_mut().unwrap();
        if self.column >= line.len() {
            line.resize(self.column + 1, b' ');
        }

        line[self.column] = byte;
        self.column += 1;
    }
}

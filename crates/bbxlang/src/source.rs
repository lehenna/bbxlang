//! Byte spans and line/column positions.

use serde::Serialize;

/// Half-open byte range `[start, end)` into the source text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    /// Builds a span. An `end` before `start` collapses to an empty span.
    pub const fn new(start: usize, end: usize) -> Self {
        let end = if end < start { start } else { end };
        Self {
            start: start as u32,
            end: end as u32,
        }
    }

    pub const fn point(offset: usize) -> Self {
        Self::new(offset, offset)
    }

    #[must_use]
    pub fn join(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    pub const fn start(self) -> usize {
        self.start as usize
    }

    pub const fn end(self) -> usize {
        self.end as usize
    }

    pub const fn len(self) -> usize {
        (self.end - self.start) as usize
    }

    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// The source text covered by the span (empty if out of bounds).
    pub fn slice(self, source: &str) -> &str {
        source.get(self.start()..self.end()).unwrap_or("")
    }
}

/// 1-based line and column. `column` counts UTF-16 code units, which is what
/// JavaScript editors (Monaco, CodeMirror, VS Code) expect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Position {
    pub line: u32,
    pub column: u32,
    pub offset: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

/// Maps byte offsets to positions in `O(log n)`.
pub struct LineIndex<'a> {
    source: &'a str,
    line_starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut line_starts = vec![0];
        line_starts.extend(memchr::memchr_iter(b'\n', source.as_bytes()).map(|i| i + 1));
        Self { source, line_starts }
    }

    pub fn position(&self, offset: usize) -> Position {
        let offset = self.clamp(offset);
        let line = match self.line_starts.binary_search(&offset) {
            Ok(exact) => exact,
            Err(next) => next - 1,
        };
        let line_start = self.line_starts[line];
        let column: usize = self.source[line_start..offset].chars().map(char::len_utf16).sum();
        Position {
            line: line as u32 + 1,
            column: column as u32 + 1,
            offset: offset as u32,
        }
    }

    /// Positions of many offsets in one pass: `O(n + k log k)` instead of
    /// `O(n · k)` when many offsets share a long line.
    pub fn positions(&self, offsets: &[usize]) -> Vec<Position> {
        let mut order: Vec<usize> = (0..offsets.len()).collect();
        order.sort_by_key(|&i| offsets[i]);
        let mut result = vec![Position::default(); offsets.len()];
        let mut cursor: Option<(usize, Position)> = None;
        for i in order {
            let offset = self.clamp(offsets[i]);
            let position = match cursor {
                Some((last, previous)) if self.line_of(last) == self.line_of(offset) => {
                    let column: usize = self.source[last..offset].chars().map(char::len_utf16).sum();
                    Position {
                        line: previous.line,
                        column: previous.column + column as u32,
                        offset: offset as u32,
                    }
                }
                _ => self.position(offset),
            };
            cursor = Some((offset, position));
            result[i] = position;
        }
        result
    }

    fn line_of(&self, offset: usize) -> usize {
        match self.line_starts.binary_search(&offset) {
            Ok(exact) => exact,
            Err(next) => next - 1,
        }
    }

    pub fn range(&self, span: Span) -> Range {
        Range {
            start: self.position(span.start()),
            end: self.position(span.end()),
        }
    }

    fn clamp(&self, offset: usize) -> usize {
        let mut offset = offset.min(self.source.len());
        while !self.source.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_lines_and_utf16_columns() {
        let index = LineIndex::new("ab\ncñ😀d");
        let pos = index.position("ab\ncñ😀".len());
        assert_eq!((pos.line, pos.column), (2, 5));
        assert_eq!(index.position(99).offset, "ab\ncñ😀d".len() as u32);
    }
}

//! Byte ranges into a file's text.

use std::fmt;
use std::ops::Range;

/// A half-open range `start..end` of **byte** offsets into a [`crate::PsiFile`]'s
/// text (UTF-8). Editors that count chars (ropey) convert at their edge, for
/// example with `Rope::byte_to_char`.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextRange {
    pub start: u32,
    pub end: u32,
}

impl TextRange {
    /// `start..end`; `end` is raised to `start` when smaller.
    pub fn new(start: u32, end: u32) -> Self {
        Self {
            start,
            end: end.max(start),
        }
    }

    /// From `usize` offsets (saturating at `u32::MAX`, files beyond 4 GiB
    /// are not parsed).
    pub fn from_usize(r: Range<usize>) -> Self {
        let c = |v: usize| u32::try_from(v).unwrap_or(u32::MAX);
        Self::new(c(r.start), c(r.end))
    }

    /// An empty range at `offset`.
    pub fn empty(offset: u32) -> Self {
        Self::new(offset, offset)
    }

    pub fn len(self) -> u32 {
        self.end - self.start
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// `start <= offset < end`.
    pub fn contains(self, offset: u32) -> bool {
        self.start <= offset && offset < self.end
    }

    /// `start <= offset <= end` (a caret right after the last char counts).
    pub fn contains_inclusive(self, offset: u32) -> bool {
        self.start <= offset && offset <= self.end
    }

    /// Whether `other` lies within this range (equal ranges count).
    pub fn contains_range(self, other: TextRange) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    /// Whether the ranges share at least one byte.
    pub fn intersects(self, other: TextRange) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// The smallest range covering both.
    pub fn cover(self, other: TextRange) -> TextRange {
        TextRange::new(self.start.min(other.start), self.end.max(other.end))
    }

    pub fn as_range(self) -> Range<usize> {
        self.start as usize..self.end as usize
    }
}

impl fmt::Debug for TextRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

impl From<Range<u32>> for TextRange {
    fn from(r: Range<u32>) -> Self {
        Self::new(r.start, r.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containment_and_cover() {
        let r = TextRange::new(2, 6);
        assert!(r.contains(2) && r.contains(5) && !r.contains(6));
        assert!(r.contains_inclusive(6));
        assert!(r.contains_range(TextRange::new(3, 6)));
        assert!(!r.contains_range(TextRange::new(1, 3)));
        assert!(r.intersects(TextRange::new(5, 9)));
        assert!(!r.intersects(TextRange::new(6, 9)));
        assert_eq!(r.cover(TextRange::new(8, 9)), TextRange::new(2, 9));
        assert_eq!(TextRange::new(5, 1).len(), 0);
        assert_eq!(TextRange::from_usize(1..4).as_range(), 1..4);
    }
}

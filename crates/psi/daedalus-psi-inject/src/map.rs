//! Host ↔ injected offsets. The injected text is built from pieces of the
//! host: verbatim runs (byte for byte), escape sequences (`\n` in the host
//! is one byte in the injected text) and holes (interpolations such as
//! `${id}` or `{name}`, a placeholder in the injected text).

use daedalus_psi_core::TextRange;

/// How a piece of injected text came from the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    /// Copied byte for byte.
    Verbatim,
    /// A decoded escape sequence (`\n`, `\"`, `\u{e9}`, a line
    /// continuation that decodes to nothing).
    Escape,
    /// An interpolation, replaced by a placeholder.
    Hole,
}

/// One piece: its range in the injected text and in the host file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub injected: TextRange,
    pub host: TextRange,
    pub kind: SegmentKind,
}

/// The offset map of one injection: segments in order, covering the
/// injected text without gaps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OffsetMap {
    segments: Vec<Segment>,
}

impl OffsetMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// The injected text length so far.
    pub fn injected_len(&self) -> u32 {
        self.segments.last().map_or(0, |s| s.injected.end)
    }

    /// Append a piece: `injected_len` bytes of injected text from `host`.
    /// Adjacent verbatim pieces are merged.
    pub fn push(&mut self, host: TextRange, injected_len: u32, kind: SegmentKind) {
        let start = self.injected_len();
        if kind == SegmentKind::Verbatim
            && let Some(last) = self.segments.last_mut()
            && last.kind == SegmentKind::Verbatim
            && last.host.end == host.start
        {
            last.injected.end += injected_len;
            last.host.end = host.end;
            return;
        }
        self.segments.push(Segment {
            injected: TextRange::new(start, start + injected_len),
            host,
            kind,
        });
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Host offset of injected offset `inj`: exact inside verbatim runs,
    /// the start of an escape or hole inside one, the end of the last
    /// piece past the end.
    pub fn to_host(&self, inj: u32) -> u32 {
        for s in &self.segments {
            if inj < s.injected.end || (inj == s.injected.start && s.injected.is_empty()) {
                return match s.kind {
                    SegmentKind::Verbatim => s.host.start + (inj - s.injected.start),
                    _ => s.host.start,
                };
            }
        }
        self.segments.last().map_or(0, |s| s.host.end)
    }

    /// Injected offset of host offset `host`, if it lies inside a piece
    /// (or right at its end).
    pub fn to_injected(&self, host: u32) -> Option<u32> {
        for s in &self.segments {
            if s.host.contains(host) {
                return Some(match s.kind {
                    SegmentKind::Verbatim => s.injected.start + (host - s.host.start),
                    _ => s.injected.start,
                });
            }
        }
        self.segments
            .iter()
            .rev()
            .find(|s| s.host.end == host)
            .map(|s| s.injected.end)
    }

    /// The host range of an injected range.
    pub fn host_range(&self, r: TextRange) -> TextRange {
        let start = self.to_host(r.start);
        let end = if r.is_empty() {
            start
        } else {
            // The end of the piece holding the last byte.
            let last = r.end - 1;
            self.segments
                .iter()
                .find(|s| s.injected.contains(last))
                .map_or(start, |s| match s.kind {
                    SegmentKind::Verbatim => s.host.start + (r.end - s.injected.start),
                    _ => s.host.end,
                })
        };
        TextRange::new(start, end.max(start))
    }
}

/// How a host string literal escapes its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escapes {
    /// No escapes (raw strings, Go backquotes, HTML text).
    None,
    /// Only `\\` and the quote (PHP single quotes).
    QuoteOnly(u8),
    /// C-like: `\n`, `\t`, `\xHH`, `\u{…}`, `\uXXXX`, line continuations.
    Full,
}

/// Decode `host_text[range]` (a literal's content) into `out`, appending
/// segments to `map`. `holes` (sorted host ranges inside `range`) become
/// `placeholder`.
pub fn decode(
    host_text: &str,
    range: TextRange,
    escapes: Escapes,
    holes: &[TextRange],
    placeholder: &str,
    out: &mut String,
    map: &mut OffsetMap,
) {
    let bytes = host_text.as_bytes();
    let mut i = range.start as usize;
    let end = (range.end as usize).min(host_text.len());
    let mut holes = holes.iter().peekable();
    while i < end {
        if let Some(h) = holes.peek()
            && h.start as usize <= i
        {
            let h = *holes.next().unwrap();
            if (h.end as usize) > i {
                out.push_str(placeholder);
                map.push(
                    TextRange::new(i as u32, h.end),
                    placeholder.len() as u32,
                    SegmentKind::Hole,
                );
                i = h.end as usize;
            }
            continue;
        }
        let next_hole = holes.peek().map_or(end, |h| (h.start as usize).min(end));
        if bytes[i] == b'\\' && escapes != Escapes::None && i + 1 < end {
            let (consumed, decoded) = decode_one(&host_text[i..end], escapes);
            if let Some(d) = decoded {
                out.push_str(&d);
                map.push(
                    TextRange::new(i as u32, (i + consumed) as u32),
                    d.len() as u32,
                    SegmentKind::Escape,
                );
                i += consumed;
                continue;
            }
        }
        // A verbatim run up to the next backslash or hole.
        let mut j = i + 1;
        while j < next_hole && !(bytes[j] == b'\\' && escapes != Escapes::None) {
            j += 1;
        }
        // Never split a UTF-8 character.
        while j < end && !host_text.is_char_boundary(j) {
            j += 1;
        }
        out.push_str(&host_text[i..j]);
        map.push(
            TextRange::new(i as u32, j as u32),
            (j - i) as u32,
            SegmentKind::Verbatim,
        );
        i = j;
    }
}

/// One escape at the start of `s` (which starts with `\`): bytes consumed
/// and the decoded text, `None` to keep it verbatim.
fn decode_one(s: &str, escapes: Escapes) -> (usize, Option<String>) {
    let b = s.as_bytes();
    let c = b[1];
    if let Escapes::QuoteOnly(q) = escapes {
        return if c == b'\\' || c == q {
            (2, Some((c as char).to_string()))
        } else {
            (1, None)
        };
    }
    let simple = match c {
        b'n' => Some('\n'),
        b't' => Some('\t'),
        b'r' => Some('\r'),
        b'0' => Some('\0'),
        b'\\' | b'\'' | b'"' | b'`' | b'$' | b'{' | b'}' => Some(c as char),
        _ => None,
    };
    if let Some(ch) = simple {
        return (2, Some(ch.to_string()));
    }
    match c {
        b'\n' | b'\r' => {
            // Line continuation: nothing, and (Rust) the next indentation.
            let mut j = 2;
            if c == b'\r' && b.get(2) == Some(&b'\n') {
                j = 3;
            }
            (j, Some(String::new()))
        }
        b'x' if s.len() >= 4 => match u8::from_str_radix(&s[2..4], 16) {
            Ok(v) if v < 0x80 => (4, Some((v as char).to_string())),
            _ => (1, None),
        },
        b'u' if b.get(2) == Some(&b'{') => match s.find('}') {
            Some(close) => match u32::from_str_radix(&s[3..close], 16)
                .ok()
                .and_then(char::from_u32)
            {
                Some(ch) => (close + 1, Some(ch.to_string())),
                None => (1, None),
            },
            None => (1, None),
        },
        b'u' if s.len() >= 6 => match u32::from_str_radix(&s[2..6], 16)
            .ok()
            .and_then(char::from_u32)
        {
            Some(ch) => (6, Some(ch.to_string())),
            None => (1, None),
        },
        _ => (1, None),
    }
}

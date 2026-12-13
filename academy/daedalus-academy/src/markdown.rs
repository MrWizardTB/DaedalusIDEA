//! A small Markdown reader for theory pages: headings, paragraphs, bullet and
//! numbered lists, block quotes, fenced code and display math (`$$ … $$`),
//! with inline `code`, **bold**, *italic*, [links](url) and `$math$`.
//!
//! Math is kept as LaTeX source (shown monospaced): no formula renderer yet.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        text: Vec<Span>,
    },
    Paragraph(Vec<Span>),
    /// Items, each a paragraph; `ordered` lists count from 1.
    List {
        ordered: bool,
        items: Vec<Vec<Span>>,
    },
    Quote(Vec<Span>),
    /// A pipe table: header cells, then rows of cells.
    Table {
        header: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
    Code {
        lang: String,
        text: String,
    },
    /// `$$ … $$` as LaTeX source.
    Math(String),
    Rule,
    /// `![alt](src)` alone on a line: a figure (`src` is relative to the
    /// tutorial folder, e.g. `images/stack.svg`).
    Image {
        alt: String,
        src: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Span {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Math(String),
    Link { text: String, url: String },
}

/// Parse a theory page into blocks.
pub fn parse(src: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let mut lines = src.lines().peekable();
    let flush = |para: &mut Vec<&str>, out: &mut Vec<Block>| {
        if !para.is_empty() {
            out.push(Block::Paragraph(inline(&para.join(" "))));
            para.clear();
        }
    };
    while let Some(line) = lines.next() {
        let t = line.trim();
        if t.is_empty() {
            flush(&mut para, &mut out);
        } else if let Some((alt, src)) = image(t) {
            flush(&mut para, &mut out);
            out.push(Block::Image {
                alt: alt.to_owned(),
                src: src.to_owned(),
            });
        } else if let Some(fence) = t.strip_prefix("```").or_else(|| t.strip_prefix("~~~")) {
            flush(&mut para, &mut out);
            let marker = &t[..3];
            let mut text = Vec::new();
            for l in lines.by_ref() {
                if l.trim_start().starts_with(marker) {
                    break;
                }
                text.push(l);
            }
            out.push(Block::Code {
                lang: fence.trim().to_owned(),
                text: text.join("\n"),
            });
        } else if let Some(rest) = t.strip_prefix("$$") {
            flush(&mut para, &mut out);
            let rest = rest.trim();
            if let Some(one) = rest.strip_suffix("$$") {
                out.push(Block::Math(one.trim().to_owned()));
            } else {
                let mut text = vec![rest];
                for l in lines.by_ref() {
                    if let Some(end) = l.trim().strip_suffix("$$") {
                        text.push(end);
                        break;
                    }
                    text.push(l.trim());
                }
                out.push(Block::Math(text.join("\n").trim().to_owned()));
            }
        } else if let Some(level) = heading_level(t) {
            flush(&mut para, &mut out);
            out.push(Block::Heading {
                level,
                text: inline(t[level as usize..].trim()),
            });
        } else if t.starts_with('|') {
            flush(&mut para, &mut out);
            let mut rows = vec![cells(t)];
            while let Some(next) = lines
                .peek()
                .map(|l| l.trim())
                .filter(|l| l.starts_with('|'))
            {
                rows.push(cells(next));
                lines.next();
            }
            // `|---|:--:|` separates the header from the body.
            let header = if rows.len() > 1 && rows[1].iter().all(|c| is_rule_cell(c)) {
                let h = rows.remove(0);
                rows.remove(0);
                h
            } else {
                Vec::new()
            };
            let span = |r: Vec<String>| r.iter().map(|c| inline(c)).collect::<Vec<_>>();
            out.push(Block::Table {
                header: span(header),
                rows: rows.into_iter().map(span).collect(),
            });
        } else if t == "---" || t == "***" || t == "___" {
            flush(&mut para, &mut out);
            out.push(Block::Rule);
        } else if let Some(q) = t.strip_prefix('>') {
            flush(&mut para, &mut out);
            let mut text = vec![q.trim()];
            while let Some(next) = lines.peek().and_then(|l| l.trim().strip_prefix('>')) {
                text.push(next.trim());
                lines.next();
            }
            out.push(Block::Quote(inline(&text.join(" "))));
        } else if let Some((ordered, item)) = list_item(t) {
            flush(&mut para, &mut out);
            let mut items = vec![item.to_owned()];
            while let Some(next) = lines.peek() {
                let n = next.trim();
                match list_item(n) {
                    Some((o, it)) if o == ordered => {
                        items.push(it.to_owned());
                        lines.next();
                    }
                    // Continuation of the previous item.
                    None if !n.is_empty() && next.starts_with("  ") => {
                        if let Some(last) = items.last_mut() {
                            last.push(' ');
                            last.push_str(n);
                        }
                        lines.next();
                    }
                    _ => break,
                }
            }
            out.push(Block::List {
                ordered,
                items: items.iter().map(|i| inline(i)).collect(),
            });
        } else {
            para.push(t);
        }
    }
    flush(&mut para, &mut out);
    out
}

/// The cells of a `| a | b |` row (`\|` is a literal bar).
/// `![alt](src)` filling the whole line.
fn image(t: &str) -> Option<(&str, &str)> {
    let rest = t.strip_prefix("![")?.strip_suffix(')')?;
    let (alt, src) = rest.split_once("](")?;
    (!src.is_empty() && !src.contains(char::is_whitespace)).then_some((alt, src))
}

fn cells(row: &str) -> Vec<String> {
    let inner = row.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                out.last_mut().unwrap().push('|');
                chars.next();
            }
            '|' => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out.into_iter().map(|c| c.trim().to_owned()).collect()
}

fn is_rule_cell(c: &str) -> bool {
    !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':')) && c.contains('-')
}

fn heading_level(t: &str) -> Option<u8> {
    let n = t.bytes().take_while(|b| *b == b'#').count();
    ((1..=6).contains(&n) && t[n..].starts_with(' ')).then_some(n as u8)
}

fn list_item(t: &str) -> Option<(bool, &str)> {
    if let Some(rest) = t
        .strip_prefix("- ")
        .or_else(|| t.strip_prefix("* "))
        .or_else(|| t.strip_prefix("+ "))
    {
        return Some((false, rest));
    }
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0 && t[digits..].starts_with(". ")).then(|| (true, &t[digits + 2..]))
}

/// Inline spans of one paragraph.
pub fn inline(s: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut rest = s;
    let push_text = |text: &mut String, out: &mut Vec<Span>| {
        if !text.is_empty() {
            out.push(Span::Text(std::mem::take(text)));
        }
    };
    while let Some(c) = rest.chars().next() {
        let delimited = |open: &str, close: &str| -> Option<(String, usize)> {
            let body = rest.strip_prefix(open)?;
            let end = body.find(close)?;
            (end > 0).then(|| (body[..end].to_owned(), open.len() + end + close.len()))
        };
        let found = match c {
            '`' => delimited("`", "`").map(|(t, n)| (Span::Code(t), n)),
            '$' => delimited("$", "$").map(|(t, n)| (Span::Math(t), n)),
            '*' | '_' => {
                let two = if c == '*' { "**" } else { "__" };
                let one = if c == '*' { "*" } else { "_" };
                delimited(two, two)
                    .map(|(t, n)| (Span::Bold(t), n))
                    .or_else(|| delimited(one, one).map(|(t, n)| (Span::Italic(t), n)))
            }
            '[' => link(rest),
            _ => None,
        };
        match found {
            Some((span, used)) => {
                push_text(&mut text, &mut out);
                out.push(span);
                rest = &rest[used..];
            }
            None => {
                text.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    push_text(&mut text, &mut out);
    out
}

fn link(s: &str) -> Option<(Span, usize)> {
    let close = s.find("](")?;
    let end = s[close..].find(')')? + close;
    let text = s[1..close].to_owned();
    let url = s[close + 2..end].to_owned();
    (!text.is_empty() && !url.is_empty()).then_some((Span::Link { text, url }, end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks() {
        let md = "# Title\n\nSome *text* and `code`.\nMore.\n\n- one\n- two\n  continued\n\n1. a\n2. b\n\n> quoted\n\n```rust\nfn main() {}\n```\n\n$$\na^2 + b^2\n$$\n\n---\n";
        let b = parse(md);
        assert_eq!(
            b[0],
            Block::Heading {
                level: 1,
                text: vec![Span::Text("Title".into())]
            }
        );
        assert_eq!(
            b[1],
            Block::Paragraph(vec![
                Span::Text("Some ".into()),
                Span::Italic("text".into()),
                Span::Text(" and ".into()),
                Span::Code("code".into()),
                Span::Text(". More.".into()),
            ])
        );
        assert_eq!(
            b[2],
            Block::List {
                ordered: false,
                items: vec![
                    vec![Span::Text("one".into())],
                    vec![Span::Text("two continued".into())]
                ]
            }
        );
        assert!(matches!(&b[3], Block::List { ordered: true, items } if items.len() == 2));
        assert_eq!(b[4], Block::Quote(vec![Span::Text("quoted".into())]));
        assert_eq!(
            b[5],
            Block::Code {
                lang: "rust".into(),
                text: "fn main() {}".into()
            }
        );
        assert_eq!(b[6], Block::Math("a^2 + b^2".into()));
        assert_eq!(b[7], Block::Rule);
    }

    #[test]
    fn images() {
        let b = parse("Text\n![A stack](images/stack.svg)\n\nnot ![inline](x.svg) here");
        assert_eq!(
            b[1],
            Block::Image {
                alt: "A stack".into(),
                src: "images/stack.svg".into()
            }
        );
        assert!(matches!(&b[2], Block::Paragraph(_)));
    }

    #[test]
    fn tables() {
        let md = "| Op | Means |\n|----|:-----:|\n| `+` | add |\n| `a \\| b` | or |\n";
        let blocks = parse(md);
        let [Block::Table { header, rows }] = blocks.as_slice() else {
            panic!("{blocks:?}")
        };
        assert_eq!(header.len(), 2);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1][0], vec![Span::Code("a | b".into())]);
    }

    #[test]
    fn inline_spans() {
        assert_eq!(
            inline("**bold**, $x^2$, [docs](https://doc.rust-lang.org) and 2 * 3"),
            vec![
                Span::Bold("bold".into()),
                Span::Text(", ".into()),
                Span::Math("x^2".into()),
                Span::Text(", ".into()),
                Span::Link {
                    text: "docs".into(),
                    url: "https://doc.rust-lang.org".into()
                },
                Span::Text(" and 2 * 3".into()),
            ]
        );
        assert_eq!(inline("a ` b"), vec![Span::Text("a ` b".into())]);
        assert_eq!(
            parse("#notaheading"),
            vec![Block::Paragraph(vec![Span::Text("#notaheading".into())])]
        );
    }
}

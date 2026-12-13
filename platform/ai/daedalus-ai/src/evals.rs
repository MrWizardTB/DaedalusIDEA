//! A tiny eval harness: prompts from `ai/datasets-evals/*.jsonl`, sent to
//! the configured local model, scored by simple checks.
//!
//! One JSON object per line:
//!
//! ```json
//! {"id": "rust-01", "prompt": "…", "checks": [{"contains": "Vec"}, {"regex": "(?i)fn\\s+\\w+"}]}
//! ```
//!
//! Checks: `contains`, `icontains` (case-insensitive), `not_contains`,
//! `regex`. The pattern language is a small subset (no regex crate in the
//! approved dependencies): literals, `.`, `[a-z]`, `[^…]`, `\d \w \s`
//! (and `\D \W \S`), escaped punctuation, `* + ?`, `^ $`, top-level `|`
//! and a leading `(?i)`. No groups, no `{n,m}`.

use std::time::Instant;

use serde::Deserialize;

use crate::prompt::SYSTEM;
use crate::runtime::{Cancel, Client};
use crate::{Message, Role};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    Contains(String),
    Icontains(String),
    NotContains(String),
    Regex(String),
}

impl Check {
    pub fn passes(&self, answer: &str) -> Result<bool, String> {
        Ok(match self {
            Self::Contains(s) => answer.contains(s.as_str()),
            Self::Icontains(s) => answer.to_lowercase().contains(&s.to_lowercase()),
            Self::NotContains(s) => !answer.contains(s.as_str()),
            Self::Regex(p) => Pattern::new(p)?.is_match(answer),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EvalItem {
    pub id: String,
    #[serde(default)]
    pub lang: String,
    pub prompt: String,
    pub checks: Vec<Check>,
}

/// Items of a `.jsonl` file (blank lines and `//` comments skipped).
pub fn parse_jsonl(text: &str) -> Result<Vec<EvalItem>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        let item: EvalItem = serde_json::from_str(t).map_err(|e| format!("line {}: {e}", n + 1))?;
        if item.checks.is_empty() {
            return Err(format!("line {}: {} has no checks", n + 1, item.id));
        }
        for c in &item.checks {
            if let Check::Regex(p) = c {
                Pattern::new(p).map_err(|e| format!("line {}: {}: {e}", n + 1, item.id))?;
            }
        }
        out.push(item);
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalResult {
    pub id: String,
    pub passed: usize,
    pub total: usize,
    pub millis: u128,
    pub error: Option<String>,
}

impl EvalResult {
    pub fn ok(&self) -> bool {
        self.error.is_none() && self.passed == self.total
    }
}

/// Score one answer.
pub fn score(item: &EvalItem, answer: &str) -> (usize, usize) {
    let passed = item
        .checks
        .iter()
        .filter(|c| c.passes(answer).unwrap_or(false))
        .count();
    (passed, item.checks.len())
}

/// Ask the model each prompt and score the answers.
pub fn run(
    client: &Client<'_>,
    items: &[EvalItem],
    cancel: &Cancel,
    on_result: &mut dyn FnMut(&EvalResult),
) -> Vec<EvalResult> {
    let mut out = Vec::new();
    for item in items {
        if cancel.is_cancelled() {
            break;
        }
        let started = Instant::now();
        let messages = [
            Message {
                role: Role::System,
                content: SYSTEM.into(),
            },
            Message {
                role: Role::User,
                content: item.prompt.clone(),
            },
        ];
        let r = match client.chat(&messages, cancel, &mut |_| {}) {
            Ok(answer) => {
                let (passed, total) = score(item, &answer.text);
                EvalResult {
                    id: item.id.clone(),
                    passed,
                    total,
                    millis: started.elapsed().as_millis(),
                    error: None,
                }
            }
            Err(e) => EvalResult {
                id: item.id.clone(),
                passed: 0,
                total: item.checks.len(),
                millis: started.elapsed().as_millis(),
                error: Some(e.to_string()),
            },
        };
        on_result(&r);
        out.push(r);
    }
    out
}

/// The results as a plain-text table with a total line.
pub fn table(results: &[EvalResult]) -> String {
    let w = results.iter().map(|r| r.id.len()).max().unwrap_or(2).max(2);
    let mut s = format!("{:<w$}  {:>6}  {:>8}  {}\n", "id", "checks", "ms", "result");
    for r in results {
        let verdict = match &r.error {
            Some(e) => format!("ERROR {e}"),
            None if r.ok() => "pass".into(),
            None => "FAIL".into(),
        };
        s.push_str(&format!(
            "{:<w$}  {:>6}  {:>8}  {verdict}\n",
            r.id,
            format!("{}/{}", r.passed, r.total),
            r.millis
        ));
    }
    let ok = results.iter().filter(|r| r.ok()).count();
    s.push_str(&format!("\n{ok}/{} items passed\n", results.len()));
    s
}

// ---- the small pattern language ---------------------------------------------

#[derive(Clone, Debug)]
enum Atom {
    Char(char),
    Any,
    /// Negated?, ranges.
    Class(bool, Vec<(char, char)>),
}

#[derive(Clone, Debug)]
struct Piece {
    atom: Atom,
    min: usize,
    max: Option<usize>,
}

#[derive(Clone, Debug)]
struct Branch {
    start: bool,
    end: bool,
    pieces: Vec<Piece>,
}

/// A compiled pattern (see the module docs for the subset).
#[derive(Clone, Debug)]
pub struct Pattern {
    icase: bool,
    branches: Vec<Branch>,
}

const DIGIT: &[(char, char)] = &[('0', '9')];
const WORD: &[(char, char)] = &[('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')];
const SPACE: &[(char, char)] = &[
    (' ', ' '),
    ('\t', '\t'),
    ('\n', '\n'),
    ('\r', '\r'),
    ('\x0b', '\x0c'),
];

fn class_escape(c: char) -> Option<Atom> {
    Some(match c {
        'd' => Atom::Class(false, DIGIT.to_vec()),
        'D' => Atom::Class(true, DIGIT.to_vec()),
        'w' => Atom::Class(false, WORD.to_vec()),
        'W' => Atom::Class(true, WORD.to_vec()),
        's' => Atom::Class(false, SPACE.to_vec()),
        'S' => Atom::Class(true, SPACE.to_vec()),
        _ => return None,
    })
}

fn escaped(c: char) -> char {
    match c {
        'n' => '\n',
        't' => '\t',
        'r' => '\r',
        other => other,
    }
}

impl Pattern {
    pub fn new(src: &str) -> Result<Self, String> {
        let (icase, body) = match src.strip_prefix("(?i)") {
            Some(rest) => (true, rest),
            None => (false, src),
        };
        let chars: Vec<char> = body.chars().collect();
        let mut branches = Vec::new();
        let mut cur = Branch {
            start: false,
            end: false,
            pieces: Vec::new(),
        };
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            i += 1;
            let atom = match c {
                '|' => {
                    branches.push(std::mem::replace(
                        &mut cur,
                        Branch {
                            start: false,
                            end: false,
                            pieces: Vec::new(),
                        },
                    ));
                    continue;
                }
                '^' if cur.pieces.is_empty() && !cur.start => {
                    cur.start = true;
                    continue;
                }
                '$' if i == chars.len() || chars[i] == '|' => {
                    cur.end = true;
                    continue;
                }
                '(' | ')' | '{' | '}' => {
                    return Err(format!("{c:?} is not supported (no groups or counts)"));
                }
                '*' | '+' | '?' => return Err(format!("{c:?} has nothing to repeat")),
                '.' => Atom::Any,
                '\\' => {
                    let e = *chars.get(i).ok_or("trailing backslash")?;
                    i += 1;
                    class_escape(e).unwrap_or(Atom::Char(escaped(e)))
                }
                '[' => {
                    let neg = chars.get(i) == Some(&'^');
                    if neg {
                        i += 1;
                    }
                    let mut ranges = Vec::new();
                    let mut first = true;
                    loop {
                        let c = *chars.get(i).ok_or("unclosed [")?;
                        i += 1;
                        if c == ']' && !first {
                            break;
                        }
                        first = false;
                        let lo = if c == '\\' {
                            let e = *chars.get(i).ok_or("trailing backslash")?;
                            i += 1;
                            if let Some(Atom::Class(false, r)) = class_escape(e) {
                                ranges.extend(r);
                                continue;
                            }
                            escaped(e)
                        } else {
                            c
                        };
                        if chars.get(i) == Some(&'-') && chars.get(i + 1).is_some_and(|c| *c != ']')
                        {
                            let hi = chars[i + 1];
                            i += 2;
                            if hi < lo {
                                return Err(format!("bad range {lo}-{hi}"));
                            }
                            ranges.push((lo, hi));
                        } else {
                            ranges.push((lo, lo));
                        }
                    }
                    Atom::Class(neg, ranges)
                }
                other => Atom::Char(other),
            };
            let (min, max) = match chars.get(i) {
                Some('*') => (0, None),
                Some('+') => (1, None),
                Some('?') => (0, Some(1)),
                _ => (1, Some(1)),
            };
            if max != Some(1) || min == 0 {
                i += 1;
            }
            cur.pieces.push(Piece { atom, min, max });
        }
        branches.push(cur);
        Ok(Self { icase, branches })
    }

    pub fn is_match(&self, text: &str) -> bool {
        let text: Vec<char> = if self.icase {
            text.chars().flat_map(char::to_lowercase).collect()
        } else {
            text.chars().collect()
        };
        self.branches.iter().any(|b| {
            let mut starts: Box<dyn Iterator<Item = usize>> = if b.start {
                Box::new(std::iter::once(0))
            } else {
                Box::new(0..=text.len())
            };
            starts.any(|s| matches_at(&b.pieces, b.end, &text, s, self.icase))
        })
    }
}

fn atom_matches(a: &Atom, c: char, icase: bool) -> bool {
    let fold = |x: char| {
        if icase {
            x.to_lowercase().next().unwrap_or(x)
        } else {
            x
        }
    };
    match a {
        Atom::Any => c != '\n',
        Atom::Char(x) => fold(*x) == c,
        Atom::Class(neg, ranges) => {
            let hit = ranges.iter().any(|(lo, hi)| {
                (*lo..=*hi).contains(&c) || (icase && (fold(*lo)..=fold(*hi)).contains(&c))
            });
            hit != *neg
        }
    }
}

fn matches_at(pieces: &[Piece], end: bool, text: &[char], at: usize, icase: bool) -> bool {
    let Some((p, rest)) = pieces.split_first() else {
        return !end || at == text.len();
    };
    // Greedy: take as many as allowed, then give back.
    let mut n = 0;
    while p.max.is_none_or(|m| n < m)
        && at + n < text.len()
        && atom_matches(&p.atom, text[at + n], icase)
    {
        n += 1;
    }
    while n >= p.min {
        if matches_at(rest, end, text, at + n, icase) {
            return true;
        }
        if n == 0 {
            break;
        }
        n -= 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(p: &str, t: &str) -> bool {
        Pattern::new(p).unwrap().is_match(t)
    }

    #[test]
    fn pattern_subset() {
        assert!(m(r"fn\s+\w+", "pub fn solve(&self)"));
        assert!(!m(r"fn\s+\w+", "fnord"));
        assert!(m("(?i)hashmap", "use HashMap"));
        assert!(m("^def ", "def f():"));
        assert!(!m("^def ", " def f():"));
        assert!(m("O\\(n\\)|linear", "it is linear time"));
        assert!(m(r"O\(n log n\)", "O(n log n)"));
        assert!(m("[0-9]+ ms$", "took 12 ms"));
        assert!(!m("[0-9]+ ms$", "took 12 ms."));
        assert!(m("colou?r", "color"));
        assert!(m("a.*b", "a xx b"));
        assert!(m("[^a-z]x", "1x"));
        assert!(!m("[^a-z]x", "ax"));
        assert!(m(r"\d\.\d", "v1.2"));
        assert!(m("", "anything"));
        for bad in ["(a)", "a{2}", "*a", "[abc", "a\\"] {
            assert!(Pattern::new(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn checks_and_jsonl() {
        let text = "// sample\n{\"id\":\"a\",\"prompt\":\"p\",\"checks\":[{\"contains\":\"Vec\"},{\"not_contains\":\"unsafe\"},{\"regex\":\"(?i)push\"}]}\n\n";
        let items = parse_jsonl(text).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(score(&items[0], "let v: Vec<u8> = ...; v.PUSH(1)"), (3, 3));
        assert_eq!(score(&items[0], "unsafe { Vec }"), (1, 3));
        assert!(parse_jsonl("{\"id\":\"b\",\"prompt\":\"p\",\"checks\":[]}").is_err());
        assert!(
            parse_jsonl("{\"id\":\"b\",\"prompt\":\"p\",\"checks\":[{\"regex\":\"(x)\"}]}")
                .is_err()
        );
        assert!(
            parse_jsonl("{\"id\":\"b\",\"prompt\":\"p\",\"checks\":[{\"magic\":\"x\"}]}").is_err()
        );
    }

    #[test]
    fn table_counts_passes() {
        let r = |id: &str, passed, error: Option<&str>| EvalResult {
            id: id.into(),
            passed,
            total: 2,
            millis: 5,
            error: error.map(str::to_owned),
        };
        let t = table(&[r("a", 2, None), r("b", 1, None), r("c", 0, Some("x"))]);
        assert!(t.contains("1/3 items passed"), "{t}");
        assert!(t.contains("FAIL") && t.contains("ERROR x"));
    }

    #[test]
    fn the_shipped_dataset_parses() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../ai/datasets-evals");
        let mut n = 0;
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "jsonl") {
                let items = parse_jsonl(&std::fs::read_to_string(&p).unwrap())
                    .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                n += items.len();
            }
        }
        assert!((10..=40).contains(&n), "{n} items");
    }
}

//! The built-in library is complete and its examples are right: every
//! tutorial parses, every chapter it lists exists and parses, every quiz
//! has one right answer, and every example with an `output` block prints
//! exactly that (examples whose toolchain is not installed are skipped and
//! listed; SQL always runs, in-process).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::library::{self, Piece, Runner};

#[test]
fn every_tutorial_is_complete() {
    let tutorials = library::catalog().unwrap();
    assert!(!tutorials.is_empty());
    for t in &tutorials {
        assert!(
            library::CATEGORIES.contains(&t.category.as_str()),
            "{}: category {}",
            t.id,
            t.category
        );
        assert!(t.chapters.len() >= 8, "{}: too few chapters", t.id);
        let mut ids = BTreeSet::new();
        let mut examples = 0;
        for c in &t.chapters {
            assert!(ids.insert(&c.id), "{}: chapter {} twice", t.id, c.id);
            let src = library::chapter_source(&t.id, &c.id)
                .unwrap_or_else(|| panic!("{}: no chapters/{}.md", t.id, c.id));
            let pieces =
                library::parse_chapter(src).unwrap_or_else(|e| panic!("{}/{}: {e}", t.id, c.id));
            assert!(
                pieces.len() >= 3,
                "{}/{}: the page is nearly empty",
                t.id,
                c.id
            );
            for p in &pieces {
                if let Piece::Text(crate::markdown::Block::Image { src, .. }) = p {
                    let svg = library::asset(&t.id, src)
                        .unwrap_or_else(|| panic!("{}/{}: no figure {src}", t.id, c.id));
                    let svg = std::str::from_utf8(svg).unwrap();
                    assert!(
                        src.ends_with(".svg") && svg.contains("<svg") && svg.contains("viewBox"),
                        "{}/{}: {src} is not an SVG with a viewBox",
                        t.id,
                        c.id
                    );
                }
                if let Piece::Example(_, e) = p {
                    examples += 1;
                    assert!(
                        library::runner(&e.lang).is_some(),
                        "{}/{}: no runner for {}",
                        t.id,
                        c.id,
                        e.lang
                    );
                }
            }
        }
        assert!(examples >= t.chapters.len(), "{}: too few examples", t.id);
    }
}

fn installed(program: &str) -> bool {
    Command::new(program).arg("--version").output().is_ok()
}

/// Run one example in `dir`; `None` when its toolchain is missing.
fn run(lang: &str, code: &str, dir: &Path) -> Option<Result<String, String>> {
    match library::runner(lang)? {
        Runner::Sql => Some(library::run_sql(code)),
        Runner::Page => None,
        Runner::Process { file, steps } => {
            let _ = std::fs::remove_dir_all(dir);
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(file), code).unwrap();
            let exe = dir.join(library::exe_name());
            let mut out = String::new();
            for step in &steps {
                let words: Vec<String> = step
                    .iter()
                    .map(|w| {
                        w.replace("{file}", file)
                            .replace("{exe}", &exe.to_string_lossy())
                    })
                    .collect();
                if !words[0].contains(std::path::MAIN_SEPARATOR) && !installed(&words[0]) {
                    return None;
                }
                let o = Command::new(&words[0])
                    .args(&words[1..])
                    .current_dir(dir)
                    .env("GOCACHE", std::env::temp_dir().join("academy-go-cache"))
                    .output()
                    .unwrap();
                if !o.status.success() {
                    return Some(Err(format!(
                        "{}{}",
                        String::from_utf8_lossy(&o.stdout),
                        String::from_utf8_lossy(&o.stderr)
                    )));
                }
                out = String::from_utf8_lossy(&o.stdout).into_owned();
            }
            Some(Ok(out))
        }
    }
}

#[test]
fn examples_print_what_the_page_shows() {
    let only = std::env::var("ACADEMY_TUTORIAL").ok();
    let root = std::env::temp_dir().join(format!("academy-examples-{}", std::process::id()));
    let mut skipped = BTreeSet::new();
    let mut failures = Vec::new();
    let mut checked = 0;
    for t in library::catalog().unwrap() {
        if only.as_ref().is_some_and(|o| *o != t.id) {
            continue;
        }
        for c in &t.chapters {
            let src = library::chapter_source(&t.id, &c.id).unwrap();
            for p in library::parse_chapter(src).unwrap() {
                let Piece::Example(i, e) = p else { continue };
                let Some(expected) = &e.output else { continue };
                let dir = root.join(format!("{}-{}-{i}", t.id, c.id));
                match run(&e.lang, &e.code, &dir) {
                    None => {
                        skipped.insert(e.lang.clone());
                    }
                    Some(Ok(got)) if got.trim_end() == expected.trim_end() => checked += 1,
                    Some(Ok(got)) => failures.push(format!(
                        "{}/{} example {i}: printed\n{got}\nthe page says\n{expected}",
                        t.id, c.id
                    )),
                    Some(Err(err)) => {
                        failures.push(format!("{}/{} example {i} failed:\n{err}", t.id, c.id))
                    }
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    if !skipped.is_empty() {
        eprintln!("examples skipped (toolchain not installed): {skipped:?}");
    }
    eprintln!("{checked} examples checked");
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

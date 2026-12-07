//! Embed the built-in tutorials (`tutorials/<id>/…`) as one static table of
//! (tutorial folder, relative path, bytes), so the binary carries them and no
//! file is read until the library is opened.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("tutorials");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut out = String::from("pub static FILES: &[(&str, &str, &[u8])] = &[\n");
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
        let rel = f.strip_prefix(&root).unwrap();
        let mut parts = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned());
        let folder = parts.next().unwrap();
        let path: Vec<String> = parts.collect();
        if path.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "    ({folder:?}, {:?}, include_bytes!({:?})),",
            path.join("/"),
            f.display().to_string()
        );
    }
    out.push_str("];\n");
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("builtin_tutorials.rs");
    std::fs::write(dest, out).unwrap();
}

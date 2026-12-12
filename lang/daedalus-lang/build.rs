//! Compile-time edition identity.
//!
//! Reads `products/products.tsv` (the one table shared with the packaging
//! scripts) and writes `$OUT_DIR/edition_gen.rs` with:
//! - `EDITIONS`: every row, for listings and tests;
//! - the constants of the edition this build is for (`EDITION_ID`,
//!   `EDITION_SLUG`, `PRODUCT_NAME`, `APP_ID`, `ACCENT_HEX`, `ACCENT_RGB`,
//!   `DEFAULT_CONFIG_DIR`, `DEFAULT_DATA_DIR`, `DEFAULT_CACHE_DIR`,
//!   `LANGUAGES`, `TOOL_WINDOWS`), and its images `HERO_PNG` and
//!   `APP_ICON_PNG` from `products/<slug>/`.
//!
//! The edition is picked with one `edition-<slug>` Cargo feature. No feature
//! is the all-languages development build; two or more is a `compile_error!`.

use std::fmt::Write as _;
use std::path::PathBuf;

struct Row {
    id: u8,
    slug: String,
    product: String,
    app_id: String,
    accent: String,
    languages: Vec<String>,
    windows: Vec<String>,
    summary: String,
}

fn list(s: &str) -> Vec<String> {
    s.split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let table = manifest.join("../../products/products.tsv");
    println!("cargo:rerun-if-changed={}", table.display());
    // `any_grammar`: at least one tree-sitter grammar is compiled in. Tools
    // built on the platform without grammars (HUB, Agora) leave it unset, and
    // syntax.rs then skips the grammar plumbing it cannot use.
    println!("cargo::rustc-check-cfg=cfg(any_grammar)");
    if std::env::vars().any(|(k, _)| k.starts_with("CARGO_FEATURE_GRAMMAR_")) {
        println!("cargo::rustc-cfg=any_grammar");
    }
    // `any_extra_grammar`: one of the server-only grammars (EXTRA languages)
    // is compiled in, so `make_extra_config` has a reachable arm.
    println!("cargo::rustc-check-cfg=cfg(any_extra_grammar)");
    const EXTRA: [&str; 12] = [
        "CSHARP", "RUBY", "SWIFT", "DART", "SQL", "YAML", "LUA", "ZIG", "HASKELL", "ELIXIR",
        "OCAML", "CLOJURE",
    ];
    if EXTRA
        .iter()
        .any(|g| std::env::var_os(format!("CARGO_FEATURE_GRAMMAR_{g}")).is_some())
    {
        println!("cargo::rustc-cfg=any_extra_grammar");
    }
    let text =
        std::fs::read_to_string(&table).unwrap_or_else(|e| panic!("{}: {e}", table.display()));

    let mut rows = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert!(
            f.len() == 8,
            "editions.tsv line {}: want 8 tab-separated fields",
            n + 1
        );
        let accent = f[4].trim().to_string();
        assert!(
            accent.len() == 7
                && accent.starts_with('#')
                && u32::from_str_radix(&accent[1..], 16).is_ok(),
            "editions.tsv line {}: accent must be #RRGGBB",
            n + 1
        );
        rows.push(Row {
            id: f[0].trim().parse().expect("numeric id"),
            slug: f[1].trim().into(),
            product: f[2].trim().into(),
            app_id: f[3].trim().into(),
            accent,
            languages: list(f[5]),
            windows: list(f[6]),
            summary: f[7].trim().into(),
        });
    }

    // Enabled `edition-*` features, as slugs (`edition-cpp` -> `cpp`).
    let mut chosen: Vec<String> = std::env::vars()
        .filter_map(|(k, _)| {
            k.strip_prefix("CARGO_FEATURE_EDITION_")
                .map(|s| s.to_lowercase())
        })
        .collect();
    chosen.sort();

    // `cfg(edition_build)`: lets tests of all-languages behaviour skip.
    println!("cargo:rustc-check-cfg=cfg(edition_build)");
    if !chosen.is_empty() {
        println!("cargo:rustc-cfg=edition_build");
    }

    let mut out = String::new();
    out.push_str(
        "/// Every edition in `products/products.tsv`.\npub const EDITIONS: &[EditionInfo] = &[\n",
    );
    for r in &rows {
        let _ = writeln!(
            out,
            "    EditionInfo {{ id: {}, slug: {:?}, product: {:?}, app_id: {:?}, accent_hex: {:?}, languages: &{:?}, tool_windows: &{:?}, summary: {:?} }},",
            r.id, r.slug, r.product, r.app_id, r.accent, r.languages, r.windows, r.summary
        );
    }
    out.push_str("];\n\n");

    if chosen.len() > 1 {
        let _ = writeln!(
            out,
            "compile_error!(\"enable at most one edition feature; got: {}\");",
            chosen.join(", ")
        );
        // Keep the rest of the crate compiling so only this error shows.
        chosen.truncate(1);
    }
    let row = chosen.first().map(|slug| {
        rows.iter()
            .find(|r| &r.slug == slug)
            .unwrap_or_else(|| panic!("feature edition-{slug} has no row in editions.tsv"))
    });
    // SQLite compiled into an edition that hides the Database window: only
    // binary size, so warn (dev builds keep daedalus-app's default features).
    if let Some(r) = row {
        let db = std::env::var_os("CARGO_FEATURE_DATABASE").is_some();
        if db && !r.windows.iter().any(|w| w == "database") {
            println!(
                "cargo:warning=edition-{} has no Database window but SQLite is compiled in; build with --no-default-features",
                r.slug
            );
        }
    }
    let (id, slug, product, app_id, accent, dir, langs, windows) = match row {
        Some(r) => (
            r.id,
            r.slug.as_str(),
            r.product.as_str(),
            r.app_id.as_str(),
            r.accent.as_str(),
            format!("daedalus-{}", r.slug),
            format!("{:?}", r.languages),
            format!("{:?}", r.windows),
        ),
        // All-languages build (development only).
        None => (
            0,
            "",
            "Daedalus",
            "dev.daedalus.IDEA",
            "#E0A458",
            "daedalus".to_string(),
            "[]".to_string(),
            "[\"gradle\", \"maven\", \"cargo\", \"database\", \"website\", \"live-edit\", \"repl\", \"embedded\"]"
                .to_string(),
        ),
    };
    let _ = write!(
        out,
        "/// 0 = the all-languages build.\npub const EDITION_ID: u8 = {id};\n\
         /// Empty in the all-languages build.\npub const EDITION_SLUG: &str = {slug:?};\n\
         pub const PRODUCT_NAME: &str = {product:?};\n\
         /// Desktop app ID (Linux .desktop / Wayland app_id, macOS bundle id, Windows AUMID).\n\
         pub const APP_ID: &str = {app_id:?};\n\
         pub const ACCENT_HEX: &str = {accent:?};\n\
         pub const ACCENT_RGB: u32 = 0x{rgb};\n\
         /// Folder name under the OS config / data / cache directory.\n\
         pub const DEFAULT_CONFIG_DIR: &str = {dir:?};\n\
         pub const DEFAULT_DATA_DIR: &str = {dir:?};\n\
         pub const DEFAULT_CACHE_DIR: &str = {dir:?};\n\
         /// The folder name before the rename, moved on first start.\n\
         pub const LEGACY_DIR: &str = {legacy:?};\n\
         /// Language display names this edition offers; empty = all.\n\
         pub const LANGUAGES: &[&str] = &{langs};\n\
         /// Optional tool windows and capabilities of this edition.\n\
         pub const TOOL_WINDOWS: &[&str] = &{windows};\n",
        rgb = &accent[1..],
        legacy = if slug.is_empty() {
            "daedalusIDEA".to_owned()
        } else {
            format!("daedalusIDEA-{slug}")
        },
    );

    // The edition's images: products/<slug>/ (products/default/ for the
    // all-languages build). `include_bytes!` makes Cargo rebuild when they change.
    let assets =
        manifest
            .join("../../products")
            .join(if slug.is_empty() { "default" } else { slug });
    for (name, file) in [
        ("HERO_PNG", "hero.png"),
        ("APP_ICON_PNG", "icons/daedalus-256.png"),
    ] {
        let path = assets.join(file);
        assert!(path.is_file(), "missing {}", path.display());
        let _ = writeln!(
            out,
            "/// `products/<slug>/{file}` of this build's edition.\npub const {name}: &[u8] = include_bytes!({:?});",
            path.display().to_string()
        );
    }

    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("edition_gen.rs");
    std::fs::write(dest, out).unwrap();
}

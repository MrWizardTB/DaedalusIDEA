//! `products/products.tsv` is the one list of editions. Every crate that
//! passes the edition down (`daedalus-lang` → services → core → app) must
//! have exactly one `edition-<slug>` feature per row: a row without its
//! features cannot build, and a feature without a row is a dead edition.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn slugs() -> BTreeSet<String> {
    std::fs::read_to_string(root().join("products/products.tsv"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split('\t').nth(1).unwrap().trim().to_string())
        .collect()
}

fn edition_features(manifest: &str) -> BTreeSet<String> {
    let t: toml::Table = std::fs::read_to_string(root().join(manifest))
        .unwrap()
        .parse()
        .unwrap();
    t.get("features")
        .and_then(|f| f.as_table())
        .map(|f| {
            f.keys()
                .filter_map(|k| k.strip_prefix("edition-").map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn every_edition_crate_matches_products_tsv() {
    let want = slugs();
    assert!(want.len() >= 14, "products.tsv lost rows: {want:?}");
    for m in [
        "lang/daedalus-lang/Cargo.toml",
        "platform/daedalus-services/Cargo.toml",
        "platform/daedalus-core/Cargo.toml",
        "platform/daedalus-app/Cargo.toml",
    ] {
        let have = edition_features(m);
        let missing: Vec<_> = want.difference(&have).collect();
        let extra: Vec<_> = have.difference(&want).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{m}: edition features out of step with products/products.tsv\n  missing: {missing:?}\n  extra: {extra:?}"
        );
    }
}

/// Every product row has its folder (brand images, icons).
#[test]
fn every_product_has_its_folder() {
    for s in slugs() {
        assert!(
            root().join("products").join(&s).is_dir(),
            "products/{s}/ is missing (run scripts/make-icons.py --editions)"
        );
    }
}

/// Library crates must not switch grammars on for everyone: Cargo unifies
/// features, so a grammar in a normal dependency is linked into every
/// edition. Grammars belong to the edition chain (and to dev-dependencies
/// for tests).
#[test]
fn no_library_forces_grammars() {
    for m in [
        "lang/psi/daedalus-psi-core/Cargo.toml",
        "lang/psi/daedalus-psi-parser/Cargo.toml",
        "lang/psi/daedalus-psi-index/Cargo.toml",
        "lang/psi/daedalus-psi-resolve/Cargo.toml",
        "lang/psi/daedalus-psi-inject/Cargo.toml",
        "lang/psi/daedalus-psi-inspections/Cargo.toml",
        "lang/psi/daedalus-psi-refactor/Cargo.toml",
        "platform/daedalus-intentions/Cargo.toml",
        "platform/ai/daedalus-ai/Cargo.toml",
    ] {
        let t: toml::Table = std::fs::read_to_string(root().join(m))
            .unwrap()
            .parse()
            .unwrap();
        let Some(deps) = t.get("dependencies").and_then(|d| d.as_table()) else {
            continue;
        };
        for (name, d) in deps {
            let forced: Vec<_> = d
                .get("features")
                .and_then(|f| f.as_array())
                .into_iter()
                .flatten()
                .filter_map(|f| f.as_str())
                .filter(|f| f.starts_with("grammar-"))
                .collect();
            assert!(
                forced.is_empty(),
                "{m}: [dependencies] {name} turns on {forced:?} for every edition; move them to [dev-dependencies]"
            );
        }
    }
}

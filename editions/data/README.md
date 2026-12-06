# Daedalus Data

![Daedalus Data](brand/banner.png)

An IDE for SQL, SQLite & MySQL, JSON, YAML, built on the Daedalus platform: the same editor,
project tree, terminal, Git, debugger and settings as every edition, with
the languages, highlighting and tools of Data.

## Languages

- SQL
- JSON
- YAML
- TOML
- XML
- Markdown

Every language is served by **Daedalus Basic**, the built-in language server:
outline, completion with signatures, go to definition, hover with doc
comments, Find Usages, Rename Symbol (scope-aware), parameter info and
syntax errors. A server you installed yourself is used when it only reads
your files, or when you pick it in Settings › Language Servers.

## Build

```sh
scripts/cargo-safe build --release      # this edition is the default
scripts/check                           # format, lints, tests, licences, audit
```

Packaging: `scripts/package-linux`, `scripts/package-macos`,
`scripts/package-windows.ps1`. A tag `v<version>` builds every system on CI.

This edition was made with `DaedalusIDEs/scripts/make-edition` from
DaedalusDevOps. Edition data lives in `packaging/editions.tsv`.

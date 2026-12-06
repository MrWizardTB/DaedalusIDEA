# DaedalusIDEA

The shared platform of the Daedalus IDEs: one source tree that builds all
thirteen of them. Each IDE is an *edition*: the same native Rust (egui) IDE
with its own languages, tool windows, name, accent and icon, chosen at build
time by one Cargo feature, `edition-<slug>`, from
[packaging/editions.tsv](packaging/editions.tsv).

Downloads are not here: each IDE keeps its releases in its own repository,
built from this one by [build.yml](.github/workflows/build.yml).
See [mrwizardtb.github.io](https://mrwizardtb.github.io/) for every download.

| IDE (releases) | Slug | Languages |
|---|---|---|
| [Daedalus Web](https://github.com/MrWizardTB/DaedalusWeb) | `web` | HTML, CSS/SCSS/Less, JS/TS, React, Vue, Svelte |
| [Daedalus Java](https://github.com/MrWizardTB/DaedalusJava) | `java` | Java, Kotlin, Groovy |
| [Daedalus C#](https://github.com/MrWizardTB/DaedalusCSharp) | `cs` | C#, F#, Razor (.NET) |
| [Daedalus C/C++ & Assembly](https://github.com/MrWizardTB/DaedalusCpp) | `cpp` | C, C++20/23, Assembly (.s/.asm run via Run Current File) |
| [Daedalus Rust](https://github.com/MrWizardTB/DaedalusRust) | `rust` | Rust |
| [Daedalus Python](https://github.com/MrWizardTB/DaedalusPython) | `python` | Python |
| [Daedalus Scripting](https://github.com/MrWizardTB/DaedalusScripting) | `scripting` | Ruby, ERB, Lua, Luau, Fennel |
| [Daedalus Go](https://github.com/MrWizardTB/DaedalusGo) | `go` | Go |
| [Daedalus Mobile & Apple](https://github.com/MrWizardTB/DaedalusMobile) | `mobile` | Swift, Dart, Flutter |
| [Daedalus DevOps & Data](https://github.com/MrWizardTB/DaedalusDevOps) | `devops` | SQL, Shell, Dockerfile, YAML, Terraform |
| [Daedalus PHP](https://github.com/MrWizardTB/DaedalusPHP) | `php` | PHP 8, Laravel/Slim/Symfony, HTML/CSS/JS, MySQL & SQL |
| [Daedalus Data](https://github.com/MrWizardTB/DaedalusData) | `data` | SQL, SQLite & MySQL, JSON, YAML |
| [Daedalus Lite](https://github.com/MrWizardTB/DaedalusLite) | `lite` | Lightweight editor for every language, with website release tools |

## Build and run

```sh
cargo run -p daedalus-app -- <dir>      # all-languages development build
cargo run -p daedalus-app --no-default-features --features edition-web   # one IDE
scripts/check                           # fmt, clippy, tests, cargo deny, cargo audit
scripts/build-editions                  # release builds of every edition
```

Needs the shared plugins next to this checkout:
`../../AdditionalTools/DaedalusPlugins` (see [Cargo.toml](Cargo.toml)).

## Layout

- `crates/`: `daedalus-lang`, `-services`, `-core`, `-ui`, `-app`, shared by every edition.
- `editions/<slug>/`: each IDE's welcome image (`hero.png`), app icons and
  README; `editions/default/` for the all-languages build. `SOURCE` records
  where they came from.
- `packaging/editions.tsv`: the edition table (languages, tool windows, accent, app ID).
- `docs/v5-plan.md`, [docs/v5-platform-extraction.md](docs/v5-platform-extraction.md):
  the 5.0 plan and how the editions became one platform.

## Releasing an IDE

1. Tag the platform (`vX.Y.Z`); [ci.yml](.github/workflows/ci.yml) has checked every edition.
2. In each IDE's repository, set `PLATFORM` to that tag and push a tag
   `vX.Y.Z`: its release workflow builds the IDE from this repository and
   publishes the installers there. A tag with `-` makes a draft release.

`scripts/thin-edition` turned the former full edition repositories into these release repositories.

## Documentation

The full guide is in [docs/REFERENCE.md](docs/REFERENCE.md):

- [Layout](docs/REFERENCE.md#layout)
- [Build & run](docs/REFERENCE.md#build--run)
- [Settings](docs/REFERENCE.md#settings)
- [Templates](docs/REFERENCE.md#templates)
- [Run configurations](docs/REFERENCE.md#run-configurations)
- [Languages](docs/REFERENCE.md#languages)
- [Quality gates](docs/REFERENCE.md#quality-gates)
- [Code insight](docs/REFERENCE.md#code-insight)
- [Version control](docs/REFERENCE.md#version-control)
- [Re-run on save](docs/REFERENCE.md#re-run-on-save)
- [Bookmarks](docs/REFERENCE.md#bookmarks)
- [Tool windows](docs/REFERENCE.md#tool-windows)
- [Icons](docs/REFERENCE.md#icons)
- [Placeholders](docs/REFERENCE.md#placeholders)
- [Fonts](docs/REFERENCE.md#fonts)

Also see [Packaging](docs/Packaging.md) and the [brand guidelines](brand/README.md).

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Bundled fonts keep
their own SIL Open Font License. Brand assets and guidelines are in [brand/](brand/README.md).

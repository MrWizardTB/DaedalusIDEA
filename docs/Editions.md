# Editions

Ten isolated setups of the same IDE binary, made by `scripts/editions`. Architecture: [[Architecture]] · packaging: [[Packaging]].

| Edition | Build tool | Plugins on | Starter |
|---|---|---|---|
| java | Maven | git, Maven, Gradle, JVM + sampling profiler | Maven project, `App.java` |
| web | — | git, npm, profiler | Node HTTP server + `public/index.html` (2-space tabs) |
| python | — | git, uv, debugpy, profiler | `main.py` |
| rust | native (cargo) | git, cargo, gdb/lldb, profiler | Cargo project |
| go | — | git, go, gdb, profiler | Go module |
| cpp | — | git, gdb/lldb, profiler | C, C++, x86-64 assembly (`src/`) and C# (`csharp/`), one run config each; C# needs `dotnet` |
| kotlin | Gradle | git, Gradle, JVM profiler | `Main.kt` (needs `kotlinc`) |
| data | — | git, SQLite, uv, debugpy | Python + SQLite `main.py` |
| ultimate | Gradle | all | `main.py` |
| lite | — | none, no minimap, no auto-completion | `notes.txt` |

```
scripts/editions create all        # once (safe to repeat; --force resets config.toml)
scripts/editions run java          # opens the Java edition on its starter
scripts/editions run web ~/site    # …or on any folder
scripts/editions check             # proves no two editions share a directory
scripts/editions remove lite --yes
```

## Isolation
Each edition lives in `~/.local/share/daedalusIDEA-editions/<name>/` (mode 700; override with `DAEDALUS_EDITIONS_HOME`).
The launcher points every writable location there, and run configurations inherit it:
- IDE: settings + recent projects (`DAEDALUS_CONFIG_DIR`), language servers (`DAEDALUS_SERVERS_DIR`).
- System: `XDG_CACHE_HOME`, `XDG_DATA_HOME`, `XDG_STATE_HOME`, `TMPDIR` (Run Current File output, font/GPU caches).
- Tools: Gradle, Maven repo, npm cache + global prefix, pip, uv, Python user base, Go path/cache, `CARGO_HOME`.

Shared on purpose (read-only): the IDE binary and installed toolchains (JDK, rustup, node, python, go, compilers).
Not isolated: project folders you open yourself, and `~/.gitconfig`.
Linux/macOS only (bash).

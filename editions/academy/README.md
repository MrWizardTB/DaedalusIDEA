<p align="center">
  <img src="brand/icon-64.png" alt="" width="40" align="middle">&nbsp;
  <b>Daedalus Academy</b>: learn to program in the IDE itself.
</p>

Daedalus Academy is a Daedalus IDE that opens on a library of tutorials. Each
chapter explains one idea, shows short examples with the output they print,
and ends with a quick quiz. **Try it** opens an example in the editor and runs
it, so you can change it and run it again. Your place is kept: **Continue**
takes you back to the chapter you were reading.

## Tutorials

| Shelf | Tutorials |
|---|---|
| Programming | Python (24 chapters), Rust (24) |
| Web | HTML (15), CSS (14), JavaScript (19) |

More are on the way: SQL, C, Java and Go. HTML and CSS examples open in your
browser; JavaScript runs with Node.js, Python with `python3`, Rust with
`rustc`. If a toolchain is missing, the Run console says how to install it.

Everything works offline. The tutorials are original texts written for
Daedalus.

## The IDE

Underneath is the full Daedalus platform: the same editor, project tree,
terminal, Git, debugger and settings as every edition, with every language
Daedalus knows, served by **Daedalus Basic**, the built-in language server.
Help › Tutorial Library brings the library back at any time.

## Source and releases

The code is in [DaedalusIDEA](https://github.com/MrWizardTB/DaedalusIDEA)
(feature `edition-academy`, tutorials in `crates/daedalus-academy/tutorials/`,
assets in `editions/academy/`). This repo keeps the releases: `PLATFORM` names
the DaedalusIDEA tag a release builds, and pushing a tag `vX.Y.Z` publishes one
(a tag with `-` makes a draft prerelease).

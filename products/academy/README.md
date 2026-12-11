<p align="center">
  <img src="brand/icon-64.png" alt="" width="40" align="middle">&nbsp;
  <b>Daedalus Academy</b>: learn to program, one chapter at a time.
</p>

Daedalus Academy is a learning app for students and teachers. It opens on a
library of tutorials. Each chapter explains one idea, shows short examples with
the output they print, and ends with a quick quiz. **Try it** opens an example
in a simple editor and runs it, so you can change it and run it again. Your
place is kept: **Continue** takes you back to the chapter you were reading.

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

## Made for learning

Academy is the education edition of Daedalus. It keeps what a learner needs:
the tutorial library, a clear editor with code completion (**Daedalus Basic**,
the built-in language server), the Run console with input, and Problems. The
professional tools are left out: there is no Git, debugger, profiler,
terminal, build tools, plugins or project wizard. Help › Tutorial Library
brings the library back at any time.

To build your own projects, use one of the Daedalus IDEs.

## Source and releases

The code is in [DaedalusIDEA](https://github.com/MrWizardTB/DaedalusIDEA)
(feature `edition-academy`, tutorials in `academy/daedalus-academy/tutorials/`,
assets in `editions/academy/`). This repo keeps the releases: `PLATFORM` names
the DaedalusIDEA tag a release builds, and pushing a tag `vX.Y.Z` publishes one
(a tag with `-` makes a draft prerelease).

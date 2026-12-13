//! Icons. Most come from the Daedalus icon pack (`assets/icons`): the
//! `ui/` set is single-colour art in `currentColor`, rasterized white and
//! tinted at paint time; `pack/` holds the full-colour light/dark pairs
//! (code symbols, live view; table in `icons_pack.rs`, made by
//! `scripts/import-icon-pack.py`). Language logos are the Daedalus language
//! logo pack (`languages/<name>.svg` for light themes, `_dark` for dark;
//! table in `lang_logos.rs`, made by `scripts/import-language-logos.py`).
//! A few shapes the pack lacks (logo,
//! chevrons, window controls) are drawn with the painter. Rasterized
//! textures are cached per size.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use daedalus_core::project::NodeKind;
use egui::{Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    // ---- drawn with the painter
    /// The Labyrinth mark: the maze in the given colour, the centre in Gold.
    Logo,
    /// The Labyrinth mark in one colour (faded or list uses).
    LogoMono,
    Stop,
    ChevronRight,
    ChevronDown,
    More,
    Maximize,
    Minimize,
    // ---- icon pack, ui/
    Plus,
    AiAssistant,
    Archive,
    Bookmark,
    Branch,
    Build,
    Check,
    Close,
    CodeReview,
    Commit,
    Copy,
    Config,
    Database,
    Bug,
    Delete,
    Diff,
    File,
    Folder,
    FolderOpen,
    Gradle,
    Ignored,
    Image,
    Intellisense,
    JavaFile,
    KotlinFile,
    LiveShare,
    Lock,
    Markdown,
    Minus,
    Notifications,
    Package,
    Plugin,
    Print,
    Profiler,
    PullRequest,
    Refresh,
    Rename,
    Play,
    Script,
    Search,
    Settings,
    SourceRoot,
    Structure,
    Terminal,
    TestFile,
    TestFolder,
    Toml,
    Tracked,
    Problems,
}

macro_rules! svg {
    ($p:literal) => {
        include_bytes!(concat!("../assets/icons/", $p)).as_slice()
    };
}

impl Icon {
    /// The pack's SVG for this icon, or `None` for a painter-drawn one.
    fn svg(self) -> Option<&'static [u8]> {
        Some(match self {
            Icon::Logo
            | Icon::LogoMono
            | Icon::Stop
            | Icon::ChevronRight
            | Icon::ChevronDown
            | Icon::More
            | Icon::Maximize
            | Icon::Minimize => return None,
            Icon::Plus => svg!("ui/add.svg"),
            Icon::AiAssistant => svg!("ui/ai-assistant.svg"),
            Icon::Archive => svg!("ui/archive.svg"),
            Icon::Bookmark => svg!("ui/bookmark.svg"),
            Icon::Branch => svg!("ui/branch.svg"),
            Icon::Build => svg!("ui/build.svg"),
            Icon::Check => svg!("ui/check.svg"),
            Icon::Close => svg!("ui/close.svg"),
            Icon::CodeReview => svg!("ui/code-review.svg"),
            Icon::Commit => svg!("ui/commit.svg"),
            Icon::Copy => svg!("ui/copy.svg"),
            Icon::Config => svg!("ui/config.svg"),
            Icon::Database => svg!("ui/database.svg"),
            Icon::Bug => svg!("ui/debug.svg"),
            Icon::Delete => svg!("ui/delete.svg"),
            Icon::Diff => svg!("ui/diff.svg"),
            Icon::File => svg!("ui/file.svg"),
            Icon::Folder => svg!("ui/folder.svg"),
            Icon::FolderOpen => svg!("ui/folder-open.svg"),
            Icon::Gradle => svg!("ui/gradle.svg"),
            Icon::Ignored => svg!("ui/ignored.svg"),
            Icon::Image => svg!("ui/image.svg"),
            Icon::Intellisense => svg!("ui/intellisense.svg"),
            Icon::JavaFile => svg!("ui/java-file.svg"),
            Icon::KotlinFile => svg!("ui/kotlin-file.svg"),
            Icon::LiveShare => svg!("ui/live-share.svg"),
            Icon::Lock => svg!("ui/lock.svg"),
            Icon::Markdown => svg!("ui/markdown.svg"),
            Icon::Minus => svg!("ui/minus.svg"),
            Icon::Notifications => svg!("ui/notifications.svg"),
            Icon::Package => svg!("ui/package.svg"),
            Icon::Plugin => svg!("ui/plugin.svg"),
            Icon::Print => svg!("ui/print.svg"),
            Icon::Profiler => svg!("ui/profiler.svg"),
            Icon::PullRequest => svg!("ui/pull-request.svg"),
            Icon::Refresh => svg!("ui/refresh.svg"),
            Icon::Rename => svg!("ui/rename.svg"),
            Icon::Play => svg!("ui/run.svg"),
            Icon::Script => svg!("ui/script.svg"),
            Icon::Search => svg!("ui/search.svg"),
            Icon::Settings => svg!("ui/settings.svg"),
            Icon::SourceRoot => svg!("ui/source-root.svg"),
            Icon::Structure => svg!("ui/structure.svg"),
            Icon::Terminal => svg!("ui/terminal.svg"),
            Icon::TestFile => svg!("ui/test-file.svg"),
            Icon::TestFolder => svg!("ui/test-folder.svg"),
            Icon::Toml => svg!("ui/toml.svg"),
            Icon::Tracked => svg!("ui/tracked.svg"),
            Icon::Problems => svg!("ui/warning.svg"),
        })
    }
}

/// Full-colour pack icons as (light, dark) pairs, by pack name (`class`,
/// `live-edit`). Chosen by the theme at paint time.
fn themed_svg(name: &str) -> Option<(&'static [u8], &'static [u8])> {
    crate::icons_pack::pair(name)
}

/// A code symbol (Structure window, outline, completion).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Class,
    Method,
    Field,
    Enum,
    Interface,
    Variable,
}

impl Symbol {
    fn name(self) -> &'static str {
        match self {
            Symbol::Class => "class",
            Symbol::Method => "method",
            Symbol::Field => "field",
            Symbol::Enum => "enum",
            Symbol::Interface => "interface",
            Symbol::Variable => "variable",
        }
    }
}

/// Paint a full-colour themed icon (light or dark variant by the palette).
fn paint_themed(painter: &Painter, rect: Rect, name: &'static str) -> bool {
    let Some((light, dark)) = themed_svg(name) else {
        return false;
    };
    let bytes = if crate::theme::current().dark {
        dark
    } else {
        light
    };
    paint_svg(painter, rect, name, bytes, Color32::WHITE);
    true
}

/// Paint a code symbol icon centred in `rect`.
pub fn paint_symbol(painter: &Painter, rect: Rect, symbol: Symbol) {
    paint_themed(painter, rect, symbol.name());
}

/// What to show before a name in the project tree or on an editor tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileIcon {
    /// Monochrome pack icon, tinted.
    Ui(Icon),
    /// Full-colour language logo (a `lang_logos` name: `rust`, `csharp`).
    Lang(&'static str),
}

/// The logo for a language by its display name (`Language::display_name`):
/// `"C#"` is `csharp`, `"Shell Script"` is `shell`. Plain text and unknown
/// names have none (they show the generic file icon).
pub fn language_logo(display_name: &str) -> Option<&'static str> {
    let special = match display_name {
        "C++" => "cpp",
        "C#" => "csharp",
        "F#" => "fsharp",
        "Shell Script" | "Bash" | "Shell" => "shell",
        "SCSS" => "sass",
        "Dockerfile" => "docker",
        "Common Workflow Language" => "cwl",
        "reStructuredText" => "rst",
        "Vim script" => "vim",
        "Common Lisp" | "Emacs Lisp" => "lisp",
        "Objective-C" => "objectivec",
        "Protocol Buffers" => "proto",
        "Make" | "Makefile" => "makefile",
        "Pascal" => "delphi",
        "Visual Basic" | "VB.NET" => "vb",
        "Jupyter Notebook" => "jupyter",
        "Plain text" | "Plain Text" | "Text" => return None,
        _ => "",
    };
    if !special.is_empty() {
        return crate::lang_logos::name(special);
    }
    // Otherwise the logo is named after the language: lower case, letters
    // and digits only ("Robot Framework" → robotframework, "TTCN-3" → ttcn3).
    let key: String = display_name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    crate::lang_logos::name(&key)
}

/// The language logo for a file name, by whole name or extension: tool and
/// framework files first (`build.gradle`, `vite.config.ts`, `.jsx`), then
/// the built-in languages' extensions, then the server-only languages'
/// (`more_languages`). Pure lookups: no plugin catalog or settings are read.
pub fn language_of(file_name: &str) -> Option<&'static str> {
    let lower = file_name.to_ascii_lowercase();
    let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
    if ext == "lock" && lower != "bun.lock" {
        return None;
    }
    let name = by_whole_name(&lower).or_else(|| by_extension(ext));
    if let Some(name) = name {
        return crate::lang_logos::name(name);
    }
    let extra = daedalus_core::more_languages::by_file(file_name, ext)?;
    language_logo(daedalus_core::more_languages::EXTRA[extra].name)
}

/// Logos picked by extension where it says more than the language (`.jsx`
/// is React, `.gradle` is Gradle), or for files the IDE has no language for.
fn by_extension(ext: &str) -> Option<&'static str> {
    Some(match ext {
        // The built-in languages (`Language::detect`).
        "rs" => "rust",
        "kt" | "kts" => "kotlin",
        "java" => "java",
        "py" | "pyi" | "pyw" => "python",
        "ts" | "mts" | "cts" => "typescript",
        "js" | "mjs" | "cjs" => "javascript",
        "go" => "go",
        "c" | "h" => "c",
        "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "ipp" | "inl" => "cpp",
        "sh" | "bash" | "ksh" => "shell",
        "json" | "jsonc" | "json5" | "geojson" => "json",
        "toml" => "toml",
        "md" | "markdown" => "markdown",
        "html" | "htm" | "xhtml" | "shtml" => "html",
        "css" | "pcss" | "postcss" => "css",
        "less" => "less",
        "vue" => "vue",
        "svelte" => "svelte",
        // Tools, frameworks and languages without a server.
        "gradle" => "gradle",
        "ipynb" => "jupyter",
        "jsx" | "tsx" => "react",
        // Project files take their language's logo, like Rider's tree.
        "sln" | "slnx" | "csproj" => "csharp",
        "fsproj" => "fsharp",
        "vb" | "vbs" | "vbproj" => "vb",
        "props" | "targets" | "nuspec" | "resx" | "xml" | "xsd" | "xsl" | "xslt" | "fxml"
        | "xaml" | "axaml" | "plist" | "config" => "xml",
        "scss" | "sass" => "sass",
        "styl" => "stylus",
        "mdx" => "mdx",
        "fish" => "shell",
        "zsh" => "zsh",
        "ps1" | "psm1" | "psd1" => "powershell",
        "nu" => "nushell",
        "astro" => "astro",
        "moon" => "moonscript",
        "nix" => "nix",
        "proto" => "proto",
        "prisma" => "prisma",
        "sol" => "solidity",
        "wasm" | "wat" => "wasm",
        "wgsl" => "wgsl",
        "mmd" | "mermaid" => "mermaid",
        "typ" => "typst",
        "m" | "mm" => "objectivec",
        "re" | "rei" => "reason",
        "res" | "resi" => "rescript",
        "lisp" | "cl" => "lisp",
        "el" => "emacslisp",
        "scm" | "ss" => "scheme",
        "raku" | "rakumod" => "raku",
        "vhd" | "vhdl" => "vhdl",
        "pas" => "delphi",
        "dpr" | "dfm" => "delphi",
        "cob" | "cbl" => "cobol",
        "asm" | "s" | "nasm" => "assembly",
        "cu" | "cuh" => "cuda",
        "gd" => "gdscript",
        "idr" => "idris",
        "lean" => "lean",
        "mojo" => "mojo",
        "roc" => "roc",
        "tcl" => "tcl",
        "awk" => "awk",
        "bzl" | "bazel" => "bazel",
        "bf" => "brainfuck",
        "carbon" => "carbon",
        "chpl" => "chapel",
        "abap" => "abap",
        "bas" => "basic",
        "jq" => "jq",
        "qml" => "qml",
        "wren" => "wren",
        "cmake" => "cmake",
        "mk" => "makefile",
        "webmanifest" => "webmanifest",
        "coffee" => "coffeescript",
        "env" => "env",
        "ino" => "arduino",
        _ => return None,
    })
}

/// Logos picked by a well-known file name rather than its extension.
fn by_whole_name(lower: &str) -> Option<&'static str> {
    let stem = lower.split('.').next().unwrap_or("");
    Some(match lower {
        "dockerfile" | "containerfile" => "docker",
        "makefile" | "gnumakefile" => "makefile",
        "cmakelists.txt" => "cmake",
        ".editorconfig" => "editorconfig",
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".dockerignore" | ".npmignore"
        | ".ignore" => "git",
        "pnpm-lock.yaml" | "pnpm-workspace.yaml" => "pnpm",
        "bun.lockb" | "bun.lock" | "bunfig.toml" => "bun",
        "deno.json" | "deno.jsonc" => "deno",
        "build.bazel" | "workspace.bazel" | "module.bazel" => "bazel",
        "manifest.json" | "site.webmanifest" => "webmanifest",
        "openapi.yaml" | "openapi.yml" | "openapi.json" | "swagger.json" => "openapi",
        "package.json" => "nodejs",
        "pom.xml" => "maven",
        "platformio.ini" => "platformio",
        _ if lower == ".env" || lower.starts_with(".env.") => "env",
        _ if lower.starts_with(".prettierrc") || stem == "prettier" => "prettier",
        _ if lower.starts_with(".eslintrc") || stem == "eslint" => "eslint",
        _ if lower.starts_with("dockerfile.") || lower.ends_with(".dockerfile") => "docker",
        _ if lower.ends_with(".gradle.kts") => "gradle",
        "tailwind.config.js"
        | "tailwind.config.ts"
        | "tailwind.config.cjs"
        | "tailwind.config.mjs" => "tailwind",
        "vite.config.js" | "vite.config.ts" | "vite.config.mjs" | "vite.config.mts" => "vite",
        "next.config.js" | "next.config.ts" | "next.config.mjs" => "nextjs",
        "nuxt.config.js" | "nuxt.config.ts" => "nuxt",
        "angular.json" => "angular",
        _ => return None,
    })
}

/// The icon for a file (by name) when it has no language badge.
fn file_kind_icon(file_name: &str) -> Icon {
    let lower = file_name.to_ascii_lowercase();
    let ext = lower.rsplit_once('.').map_or("", |(_, e)| e);
    match (lower.as_str(), ext) {
        (".gitignore" | ".dockerignore" | ".ignore", _) => Icon::Ignored,
        (_, "toml") => Icon::Toml,
        (_, "lock") => Icon::Lock,
        (_, "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "ico" | "bmp") => Icon::Image,
        (_, "zip" | "tar" | "gz" | "tgz" | "xz" | "bz2" | "7z" | "jar" | "war") => Icon::Archive,
        (_, "db" | "sqlite" | "sqlite3") => Icon::Database,
        (_, "ini" | "cfg" | "conf" | "properties" | "env") => Icon::Config,
        (".env" | ".editorconfig", _) => Icon::Config,
        _ => Icon::File,
    }
}

/// The icon for a project-tree node.
pub fn for_node(name: &str, kind: NodeKind, expanded: bool) -> FileIcon {
    match kind {
        NodeKind::File => for_file(name),
        NodeKind::Group => FileIcon::Ui(Icon::Package),
        NodeKind::Root | NodeKind::Dir => FileIcon::Ui(match name {
            "src" if kind == NodeKind::Dir => Icon::SourceRoot,
            "test" | "tests" | "__tests__" | "spec" if kind == NodeKind::Dir => Icon::TestFolder,
            _ if expanded => Icon::FolderOpen,
            _ => Icon::Folder,
        }),
    }
}

/// The icon for a file name (editor tabs, file nodes).
pub fn for_file(name: &str) -> FileIcon {
    match language_of(name) {
        Some(lang) => FileIcon::Lang(lang),
        None => FileIcon::Ui(file_kind_icon(name)),
    }
}

/// Paint a file icon centred in `rect`. `tint` colours monochrome icons;
/// language badges keep their own colours.
pub fn paint_file(painter: &Painter, rect: Rect, icon: FileIcon, tint: Color32) {
    match icon {
        FileIcon::Ui(i) => paint(painter, rect, i, tint),
        FileIcon::Lang(name) => paint_language(painter, rect, name),
    }
}

/// Paint the language logo `name` (a `lang_logos` name) centred in `rect`,
/// in its light- or dark-theme colour. Unknown names paint nothing.
pub fn paint_language(painter: &Painter, rect: Rect, name: &'static str) {
    if let Some((light, dark)) = crate::lang_logos::pair(name) {
        let bytes = if crate::theme::current().dark {
            dark
        } else {
            light
        };
        paint_svg(painter, rect, name, bytes, Color32::WHITE);
    }
}

/// Paint `icon` centred in `rect` (drawn at the rect's smaller side).
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    if matches!(icon, Icon::Logo | Icon::LogoMono) {
        let centre = if icon == Icon::Logo { GOLD } else { color };
        paint_logo(painter, rect, color, centre);
        return;
    }
    if let Some(bytes) = icon.svg() {
        paint_svg(painter, rect, icon, bytes, color);
        return;
    }
    let size = rect.width().min(rect.height());
    let scale = size / 24.0;
    let c = Canvas {
        painter,
        origin: rect.center() - vec2(size, size) / 2.0,
        scale,
        stroke: Stroke::new((1.6 * scale).max(1.0), color),
        color,
    };
    match icon {
        Icon::Logo | Icon::LogoMono => {}
        Icon::Stop => c.filled(&[(7.0, 7.0), (17.0, 7.0), (17.0, 17.0), (7.0, 17.0)]),
        Icon::ChevronRight => c.line(&[(10.0, 7.0), (15.0, 12.0), (10.0, 17.0)]),
        Icon::ChevronDown => c.line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]),
        Icon::More => {
            for x in [6.0, 12.0, 18.0] {
                painter.circle_filled(c.p(x, 12.0), 1.4 * scale, color);
            }
        }
        Icon::Maximize => c.rect(5.0, 5.0, 14.0, 14.0, 1.0),
        Icon::Minimize => c.line(&[(5.0, 12.0), (19.0, 12.0)]),
        _ => {}
    }
}

// ---- the Labyrinth mark ------------------------------------------------------------

/// The brand's centre colour (media/brand/kit/BRAND.md).
pub const GOLD: Color32 = Color32::from_rgb(0xE8, 0xB0, 0x4B);

// The Labyrinth Tile's path and centre (media/brand/build.py, the same paths as
// web/site/src/lib/labyrinth.ts), in its 256 box, drawn white to be tinted.
// The tile itself is left out: in the app the mark sits on the UI's own
// surface. `*_SMALL` is the kit's cut for 32 px and smaller.
const MAZE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><path fill="white" d="M187 69 L187 187 L105 187 L105 105 L151 105 L151 151 L128 151 L119 151 L119 169 L169 169 L169 87 L87 87 L87 205 L205 205 L205 51 L51 51 L51 196 L51 205 L69 205 L69 69 Z"/></svg>"#;
const DOT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><path fill="white" d="M117 128 A11 11 0 1 0 139 128 A11 11 0 1 0 117 128 Z"/></svg>"#;
const MAZE_SMALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><path fill="white" d="M170 86 L170 170 L124 170 L110 170 L110 198 L198 198 L198 58 L58 58 L58 184 L58 198 L86 198 L86 86 Z"/></svg>"#;
const DOT_SMALL: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><path fill="white" d="M109 128 A19 19 0 1 0 147 128 A19 19 0 1 0 109 128 Z"/></svg>"#;

/// Whether a mark drawn `size` points wide needs the small cut (at most 32
/// physical pixels, BRAND.md).
fn logo_is_small(size: f32, pixels_per_point: f32) -> bool {
    size * pixels_per_point <= 32.0
}

/// The mark's path in `path` and its centre in `centre`, fitted to the rect's
/// smaller side (the 256 box maps onto it, so the clear space comes with it).
fn paint_logo(painter: &Painter, rect: Rect, path: Color32, centre: Color32) {
    let size = rect.width().min(rect.height());
    let (maze, dot) = if logo_is_small(size, painter.ctx().pixels_per_point()) {
        (MAZE_SMALL, DOT_SMALL)
    } else {
        (MAZE, DOT)
    };
    paint_svg(painter, rect, "logo-maze", maze, path);
    paint_svg(painter, rect, "logo-dot", dot, centre);
}

/// Small helper: allocate a square and paint an icon in it.
pub fn icon_rect(center: Pos2, size: f32) -> Rect {
    Rect::from_center_size(center, vec2(size, size))
}

// ---- SVG rasterization ----------------------------------------------------------

/// Rasterized textures by (SVG bytes address, pixel size). Every icon is a
/// distinct `'static` byte slice, so its address identifies it without
/// formatting a string key for each icon on every frame.
#[derive(Clone, Default)]
struct Cache(HashMap<(usize, u32), Option<TextureHandle>>);

fn paint_svg(
    painter: &Painter,
    rect: Rect,
    key: impl std::fmt::Debug,
    bytes: &'static [u8],
    tint: Color32,
) {
    let size = rect.width().min(rect.height());
    let ctx = painter.ctx();
    let px = (size * ctx.pixels_per_point()).round().clamp(1.0, 512.0) as u32;
    let key_name = || format!("{key:?}");
    let key = (bytes.as_ptr() as usize, px);
    let id = egui::Id::unique("daedalus_icon_cache");
    let cached = ctx.data(|d| d.get_temp::<Cache>(id).and_then(|c| c.0.get(&key).cloned()));
    let tex = match cached {
        Some(t) => t,
        None => {
            let tex = rasterize(bytes, px).map(|img| {
                ctx.load_texture(
                    format!("icon:{}@{px}", key_name()),
                    img,
                    egui::TextureOptions::LINEAR,
                )
            });
            ctx.data_mut(|d| {
                d.get_temp_mut_or_default::<Cache>(id)
                    .0
                    .insert(key, tex.clone())
            });
            tex
        }
    };
    if let Some(tex) = tex {
        let r = Rect::from_center_size(rect.center(), vec2(size, size));
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(tex.id(), r, uv, tint);
    }
}

/// Font database for the badges' text: only the bundled JetBrains Mono, so
/// rendering does not depend on what is installed.
fn fontdb() -> Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").to_vec());
        db.set_monospace_family("JetBrains Mono");
        Arc::new(db)
    })
    .clone()
}

/// Render an SVG into a `px`×`px` image. `currentColor` becomes white so
/// the texture can be tinted.
pub fn rasterize(bytes: &[u8], px: u32) -> Option<ColorImage> {
    let text = std::str::from_utf8(bytes)
        .ok()?
        .replace("currentColor", "#FFFFFF");
    let opt = resvg::usvg::Options {
        font_family: "JetBrains Mono".into(),
        fontdb: fontdb(),
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&text, &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let s = tree.size();
    let scale = px as f32 / s.width().max(s.height());
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(ColorImage::from_rgba_premultiplied(
        [px as usize, px as usize],
        pixmap.data(),
    ))
}

/// Render a figure (any aspect ratio) `width_px` wide; returns the image
/// and nothing for SVG that does not parse. Colours are kept as drawn.
pub fn rasterize_figure(bytes: &[u8], width_px: u32) -> Option<ColorImage> {
    let opt = resvg::usvg::Options {
        font_family: "JetBrains Mono".into(),
        fontdb: fontdb(),
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_data(bytes, &opt).ok()?;
    let s = tree.size();
    let scale = width_px as f32 / s.width();
    let height_px = (s.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width_px.max(1), height_px)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(ColorImage::from_rgba_premultiplied(
        [pixmap.width() as usize, pixmap.height() as usize],
        pixmap.data(),
    ))
}

/// A figure's natural size in points (its SVG width × height).
pub fn figure_size(bytes: &[u8]) -> Option<(f32, f32)> {
    let opt = resvg::usvg::Options {
        fontdb: fontdb(),
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_data(bytes, &opt).ok()?;
    Some((tree.size().width(), tree.size().height()))
}

// ---- painter-drawn shapes ---------------------------------------------------------

/// Maps the 24×24 SVG viewBox into `rect`.
struct Canvas<'a> {
    painter: &'a Painter,
    origin: Pos2,
    scale: f32,
    stroke: Stroke,
    color: Color32,
}

impl Canvas<'_> {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    fn line(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(Shape::line(pts, self.stroke));
    }

    fn filled(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.painter.add(egui::epaint::PathShape::convex_polygon(
            pts,
            self.color,
            Stroke::NONE,
        ));
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        let r = Rect::from_min_max(self.p(x, y), self.p(x + w, y + h));
        self.painter.rect_stroke(
            r,
            radius * self.scale,
            self.stroke,
            egui::StrokeKind::Middle,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pack icon parses and leaves visible pixels.
    #[test]
    fn every_pack_svg_renders() {
        let ui = [
            Icon::Plus,
            Icon::AiAssistant,
            Icon::Archive,
            Icon::Bookmark,
            Icon::Branch,
            Icon::Build,
            Icon::Check,
            Icon::Close,
            Icon::CodeReview,
            Icon::Commit,
            Icon::Copy,
            Icon::Config,
            Icon::Database,
            Icon::Bug,
            Icon::Delete,
            Icon::Diff,
            Icon::File,
            Icon::Folder,
            Icon::FolderOpen,
            Icon::Gradle,
            Icon::Ignored,
            Icon::Image,
            Icon::Intellisense,
            Icon::JavaFile,
            Icon::KotlinFile,
            Icon::LiveShare,
            Icon::Lock,
            Icon::Markdown,
            Icon::Minus,
            Icon::Notifications,
            Icon::Package,
            Icon::Plugin,
            Icon::Print,
            Icon::Profiler,
            Icon::PullRequest,
            Icon::Refresh,
            Icon::Rename,
            Icon::Play,
            Icon::Script,
            Icon::Search,
            Icon::Settings,
            Icon::SourceRoot,
            Icon::Structure,
            Icon::Terminal,
            Icon::TestFile,
            Icon::TestFolder,
            Icon::Toml,
            Icon::Tracked,
            Icon::Problems,
        ];
        for icon in ui {
            let img = rasterize(icon.svg().unwrap(), 24).unwrap();
            assert!(img.pixels.iter().any(|p| p.a() > 0), "{icon:?} is blank");
        }
    }

    /// Every themed pack pair and every language logo renders in both
    /// variants, in colour (not the white `currentColor` of the ui set).
    #[test]
    fn themed_icons_and_language_logos_render() {
        for &name in crate::icons_pack::NAMES {
            let (light, dark) = themed_svg(name).unwrap();
            for bytes in [light, dark] {
                let img = rasterize(bytes, 16).unwrap();
                assert!(img.pixels.iter().any(|p| p.a() > 0), "{name} is blank");
            }
        }
        for &(name, _) in crate::lang_logos::NAMES {
            let (light, dark) = crate::lang_logos::pair(name).unwrap();
            for bytes in [light, dark] {
                let img = rasterize(bytes, 24).unwrap();
                assert!(
                    img.pixels.iter().any(|p| p.a() > 200),
                    "{name} logo is blank"
                );
            }
        }
    }

    /// Display names of the languages the v6 editions add (agent B's
    /// `Language` variants). Matched by name, so this compiles on today's
    /// enum; each must have a logo once it exists.
    const EXPECTED_V6: &[&str] = &[
        "Zig",
        "Lua",
        "Luau",
        "Fennel",
        "Haskell",
        "Elixir",
        "OCaml",
        "Clojure",
        "C#",
        "Ruby",
        "Swift",
        "Dart",
        "SQL",
        "YAML",
        "Assembly",
        "Erlang",
        "Scala",
        "F#",
        "Groovy",
        "XML",
        "Dockerfile",
        "Terraform",
        "Kotlin",
        "Arduino",
        "MySQL",
        "PostgreSQL",
        "SQLite",
        "Common Lisp",
        "Scheme",
        "Racket",
        "Elm",
        "Gleam",
        "PureScript",
        "Standard ML",
    ];

    /// Every language the IDE knows (built-in, server-only and the v6 ones)
    /// has a logo; only plain text falls back to the generic file icon.
    #[test]
    fn every_language_has_a_logo() {
        use daedalus_core::language::Language;
        let mut missing = Vec::new();
        for lang in Language::every() {
            let name = lang.display_name();
            if lang == Language::PlainText {
                assert_eq!(language_logo(name), None, "plain text has no logo");
                continue;
            }
            if language_logo(name).is_none() {
                missing.push(name);
            }
            // A new file in it gets the logo too (tabs, tree, New File).
            let file = format!("new.{}", lang.primary_extension());
            if language_of(&file).is_none() {
                missing.push(name);
            }
        }
        missing.extend(EXPECTED_V6.iter().filter(|n| language_logo(n).is_none()));
        assert!(missing.is_empty(), "no logo for {missing:?}");
        assert_eq!(for_file("notes.txt"), FileIcon::Ui(Icon::File));
        assert_eq!(for_file("LICENSE"), FileIcon::Ui(Icon::File));
    }

    /// Shared plugins' tiles and dev tools' badges name logos that exist.
    #[test]
    fn plugin_and_tool_badges_have_logos() {
        for id in ["dotnet", "docker", "make", "haskell", "prolog", "octave"] {
            assert!(
                crate::plugin_glyphs::glyph(id).is_some(),
                "{id} has no logo"
            );
        }
        let tools = daedalus_core::dev_tools::TOOLS
            .iter()
            .map(|t| (t.id, t.badge));
        let extras = daedalus_core::more_languages::EXTRA
            .iter()
            .map(|l| (l.name, l.badge));
        for (id, badge) in tools.chain(extras) {
            assert!(
                badge.is_empty() || crate::lang_logos::pair(badge).is_some(),
                "{id} badge {badge} has no logo"
            );
        }
    }

    #[test]
    fn file_icons_by_name() {
        assert_eq!(for_file("main.rs"), FileIcon::Lang("rust"));
        assert_eq!(for_file("build.gradle.kts"), FileIcon::Lang("gradle"));
        assert_eq!(for_file("build.gradle"), FileIcon::Lang("gradle"));
        assert_eq!(for_file("App.kt"), FileIcon::Lang("kotlin"));
        assert_eq!(for_file("Program.cs"), FileIcon::Lang("csharp"));
        assert_eq!(for_file("ConsoleApp2.csproj"), FileIcon::Lang("csharp"));
        assert_eq!(for_file(".editorconfig"), FileIcon::Lang("editorconfig"));
        assert_eq!(for_file("Cargo.toml"), FileIcon::Lang("toml"));
        assert_eq!(for_file("Cargo.lock"), FileIcon::Ui(Icon::Lock));
        assert_eq!(for_file(".gitignore"), FileIcon::Lang("git"));
        assert_eq!(for_file("init.lua"), FileIcon::Lang("lua"));
        assert_eq!(for_file("mod.luau"), FileIcon::Lang("luau"));
        assert_eq!(for_file("main.fnl"), FileIcon::Lang("fennel"));
        assert_eq!(for_file("query.sql"), FileIcon::Lang("sql"));
        assert_eq!(for_file("boot.asm"), FileIcon::Lang("assembly"));
        assert_eq!(for_file("App.tsx"), FileIcon::Lang("react"));
        assert_eq!(for_file("Dockerfile"), FileIcon::Lang("docker"));
        assert_eq!(for_file("compose.yaml"), FileIcon::Lang("yaml"));
        assert_eq!(for_file("pom.xml"), FileIcon::Lang("maven"));
        assert_eq!(for_file("layout.xml"), FileIcon::Lang("xml"));
        assert_eq!(for_file("setup.cfg"), FileIcon::Ui(Icon::Config));
        assert_eq!(
            for_node("src", NodeKind::Dir, false),
            FileIcon::Ui(Icon::SourceRoot)
        );
        assert_eq!(
            for_node("docs", NodeKind::Dir, true),
            FileIcon::Ui(Icon::FolderOpen)
        );
    }

    /// The Labyrinth mark: both cuts render, the centre sits inside the
    /// maze's open middle, and the small cut is chosen at 32 px and below.
    #[test]
    fn logo_renders_both_cuts() {
        for (maze, dot) in [(MAZE, DOT), (MAZE_SMALL, DOT_SMALL)] {
            let m = rasterize(maze, 256).expect("maze renders");
            let d = rasterize(dot, 256).expect("dot renders");
            let at = |img: &ColorImage, x: usize, y: usize| img.pixels[y * 256 + x].a();
            assert!(m.pixels.iter().any(|p| p.a() > 0));
            assert_eq!(at(&d, 128, 128), 255, "centre is filled");
            assert_eq!(at(&m, 128, 128), 0, "maze leaves the centre open");
            assert_eq!(at(&m, 8, 8), 0, "no tile: the mark sits on the UI");
        }
        assert!(logo_is_small(16.0, 2.0));
        assert!(logo_is_small(22.0, 1.0));
        assert!(!logo_is_small(22.0, 2.0));
        assert!(!logo_is_small(44.0, 1.0));
    }
}

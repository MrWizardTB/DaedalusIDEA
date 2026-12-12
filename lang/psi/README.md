# PSI: Program Structure Interface

A JetBrains-style structural model of source files, in four core crates
plus three feature crates (inject, inspections, refactor). They sit
beside `daedalus-lang`: none of them depends on core, services, the UI or egui
(`daedalus-core/tests/architecture.rs` checks this). Core re-exports them as
`daedalus_core::{psi, psi_parser, psi_index, psi_resolve}`.

```
daedalus-psi-resolve ─► daedalus-psi-index ─► daedalus-psi-parser ─► daedalus-psi-core
        └──────────────────────┴───────────────────┴──► daedalus-lang (grammars, Language)
```

All offsets are **byte** offsets (`TextRange { start: u32, end: u32 }`). Editors
count chars (ropey), so convert at the edge: `PsiDocument::char_to_byte` /
`byte_to_char`, or `Rope::byte_to_char`.

## daedalus-psi-core: the data model (no dependencies)

- `PsiFile`: language name, `version`, the text (`Arc<str>`), an arena of
  elements. Plain owned data: `Send + Sync`, cheap to clone, safe to cache.
- `PsiElement(u32)`: an id into one file's arena, in document pre-order
  (descendants of `e` are the ids `e+1 .. subtree end`). `PsiElement::ROOT` is
  the file.
- Per element: `kind(e) -> PsiKind`, `raw_kind(e)` (the grammar's kind, e.g.
  `"function_item"`), `range(e)`, `text_of(e)`, `name(e)` / `name_range(e)`
  (declarations, impls, calls (the callee) and identifiers), `parent`,
  `children`, `first_child`, `next_sibling`.
- `PsiKind`: File, Module, Function, Method, Class, Struct, Enum, Interface
  (trait / interface / protocol), Impl, Field, Variable, Parameter, Import,
  Block, Call, Identifier, StringLiteral, Comment, Error, Other. Helpers:
  `is_type`, `is_callable`, `is_declaration`, `is_container`, `is_scope`,
  `is_structural`, `as_str` / `parse` (stable names), `label`.
- Queries: `element_at(offset)` (deepest element), `identifier_at(offset)`
  (also `foo|`), `covering_element(range)`, `ancestors`, `ancestors_and_self`,
  `descendants`, `named_descendants`, `is_within`, `errors` / `has_errors`,
  `container_of`, `scope_of`, `symbols()` (named types, callables, modules,
  fields and non-local variables, with `container` and `depth`),
  `line_of` / `line_col` / `line_start`, `dump()` (debug tree).
- Bindings: `is_binding(ident)` marks identifiers that introduce a name
  (parameters, `let`, assignments, `for` variables, …); `binding_scope(ident)`
  is where the name is visible (innermost scope; the function in Python).
- `PsiScope`: `at(file, offset)`, `parent`, `chain`, `bindings`,
  `declarations`, `lookup(name, offset)`. `owner_scope(file, e)`.
- `PsiVisitor` + `WalkControl` (`Continue`, `SkipChildren`, `Stop`):
  `file.accept(&mut v)` / `accept_from(e, &mut v)`.
- `select::extend_selection(file, range)`, `select::SelectionStack`
  (extend / shrink with memory) on any PSI, lexical included.
- `lexical::build(language, text, version, LexicalSyntax)`: the fallback PSI
  for languages without a grammar (bracket blocks, words, strings, comments,
  keyword-line declarations such as `def` / `class` / `function` spanning their
  indented body). Heuristic.
- `PsiBuilder` (`open` / `open_raw` / `close` / `leaf` / `set_name` /
  `mark_binding` / `finish`) builds files; parsers and tests use it.

## daedalus-psi-parser: text → PSI

- `parse(Language, &str) -> PsiFile`: one shot.
- `PsiDocument`: an edited file. `new(lang, text)`, `edit(byte_range, text)`
  (incremental: `InputEdit` + old-tree reuse; returns changed ranges),
  `sync(&Rope, &[ByteEdit])` to follow an editor `TextBuffer`, `set_text`,
  `psi() -> Arc<PsiFile>` (built lazily, cached per `version`), `tree()` (raw
  tree-sitter tree, e.g. for injections), `is_parsed()`,
  `extend_selection(char_range)` (the editor's Ctrl+W, `daedalus_lang::expand`).
- `psi_from_tree(lang, text, &Tree, version)`: PSI from an existing tree (an
  editor tab's `Syntax::tree()`), no re-parse.
- `has_grammar(lang)`, `lexical_psi(lang, text, version)`, `classify(node)`.
- Grammars come from `daedalus_lang::syntax::ts_language`, behind the edition
  gate. Syntax errors are `PsiKind::Error` elements; the rest stays usable.
- Cost (release, 10k-line Rust file): a one-char edit re-parses in about 2 ms;
  building the PSI of the whole file takes about 25 ms, so call `psi()` off the
  per-keystroke path or only when needed.

## daedalus-psi-index: stubs

- `Stub { name, kind, range, name_range, line, container }`, `FileStubs {
  language, stamp, stubs }`, `FileStamp { mtime_ns, len, hash }`
  (`content_hash` is FNV-1a 64, stable across builds), `stubs_of(&PsiFile)`.
- `StubIndex`: `refresh(root, rel_paths, cancel) -> RefreshStats` (re-parses
  only files whose mtime/len changed and whose hash differs; drops files not
  listed), `update_file(root, rel)`, `index_text(path, lang, text, mtime)`,
  `set_file`, `remove_file`, `get`, `files`, `find(name, kind)`,
  `query(q, limit)` / `query_where(q, limit, kind_filter)` (fuzzy: exact >
  prefix > camel/snake humps > substring > subsequence; `fuzzy::score`).
- Persistence: `StubIndex::load(path)` / `save(path)`, or `StubStore` (`open`,
  `open_in_memory`, `load`, `save`, `save_file`, `remove_file`). A schema
  version change empties the store. The app keeps one store per project at
  `<edition cache>/psi/<hash of root>.db` (`daedalus_core::psi_search`).

## daedalus-psi-resolve: names

- `goto_definition(file, offset, Option<&StubIndex>, Option<&Path>) ->
  Vec<Definition>`: parameters and locals by scope walk (shadowing and
  `let x = x + 1` handled), then the file's declarations (`self.m()` / `a.m`
  look for methods and fields), then other indexed files by name
  (`Definition::Indexed { heuristic: true }`).
- `resolve_local(file, ident)`, `find_usages(file, target) -> Vec<Usage>`,
  `find_usages_across(name, root, index, skip) -> Vec<CrossUsage>` (by
  spelling, skipping same-named locals; heuristic).
- Hierarchy: `containers(file, e)`, `members(file, container)`,
  `structure(file) -> Vec<HierarchyNode>` (methods of `impl T` under `T`).
- `resolve_cross_language(file, host, offset, index, root)`: a table named in
  SQL injected into a string resolves to the `CREATE TABLE` of the project's
  `.sql` files (heuristic); other cross-language links are STUB(v6).

## Limits (v6.0)

- Resolution is by scope and name; no types, imports or inheritance, so
  `x.method()` finds every same-named method or field.
- Bindings inside complex patterns follow `daedalus_lang::ls_nav` rules (the
  same as the built-in server's rename).
- Injections are separate PSI files (`daedalus-psi-inject`), not subtrees of
  the host's arena.

## daedalus-psi-inject: injected languages

- `find_injections(file, host)`: SQL in string literals (heuristic keyword
  pair, or a `language=sql` comment on the line before), `<script>` /
  `<style>` of HTML, Vue and Svelte (`syntax::block_language`), HTML text of
  PHP. `Injection { language, host_range, text, map: OffsetMap, reason }`:
  escapes decoded, interpolations (`${x}`, `{x}`, `$x`) become `?`;
  `OffsetMap::{to_host, to_injected, host_range}`.
- `parse_injection` (nested `PsiFile`), `highlights` (host byte ranges, behind
  the edition gate), `sql::{looks_like_sql, table_refs, created_tables}`.

## daedalus-psi-inspections

- `trait Inspection { id, title, severity, check(&PsiFile, &str) }`, `run`,
  `fixes_at`; 7 built-ins (unused variable / parameter, unreachable code, empty
  block / catch, duplicate import, shadowed variable, SQL concatenation), quick
  fixes as byte edits. Core runs them on a worker per tab version
  (`psi_state`) and merges them into Problems with source `Daedalus`.

## daedalus-psi-refactor

- `rename`, `extract_variable`, `extract_function` → `RefactorPlan { changes:
  Vec<FileChange { path, edits, text }>, notes, heuristic, select }`;
  `move_symbol` (Rust, Python, JS/TS: a top-level item to an existing file,
  imports fixed by module path and name, heuristic). Core `refactor_state`
  previews and applies them.

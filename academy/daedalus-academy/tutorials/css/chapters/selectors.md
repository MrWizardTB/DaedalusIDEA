# Selectors

Selectors choose which elements a rule styles.

## Basic selectors

| Selector | Selects |
|---|---|
| `p` | Every `<p>` element |
| `.warning` | Every element with `class="warning"` |
| `#header` | The element with `id="header"` |
| `*` | Every element |
| `h1, h2` | Every `<h1>` **and** every `<h2>` |

```html run
<style>
  p { color: #333; }
  .warning { color: darkred; font-weight: bold; }
  #intro { font-size: 20px; }
  h2, h3 { color: teal; }
</style>
<p id="intro">The introduction.</p>
<p>A normal paragraph.</p>
<p class="warning">Careful: hot surface.</p>
<h2>A heading</h2>
<h3>A smaller heading</h3>
```

An element can have several classes: `class="card featured"` matches both `.card` and `.featured`, and `.card.featured` matches only elements that have both.

## Combinators

| Selector | Selects |
|---|---|
| `nav a` | `<a>` anywhere inside `<nav>` (descendant) |
| `ul > li` | `<li>` that are direct children of `<ul>` |
| `h2 + p` | The `<p>` immediately after an `<h2>` |
| `h2 ~ p` | Every `<p>` after an `<h2>`, with the same parent |

```html run
<style>
  nav a { color: white; background: #345; padding: 4px 8px; text-decoration: none; }
  h2 + p { font-style: italic; }
</style>
<nav><a href="#">Home</a> <a href="#">Blog</a></nav>
<h2>Title</h2>
<p>The first paragraph after the heading is italic.</p>
<p>This one is not.</p>
```

## Attribute selectors

```html run
<style>
  input[type="email"] { border: 2px solid steelblue; }
  a[href^="https"]::after { content: " 🔒"; }
  a[href$=".pdf"] { color: crimson; }
</style>
<p><input type="email" placeholder="email"> <input type="text" placeholder="text"></p>
<p><a href="https://example.com">Secure link</a> · <a href="report.pdf">Report (PDF)</a></p>
```

## Pseudo-classes

Pseudo-classes select elements in a certain **state** or **position**:

```html run
<style>
  a:hover { color: orange; }
  button:focus-visible { outline: 3px solid orange; }
  li:first-child { font-weight: bold; }
  li:nth-child(even) { background: #eef; }
  input:invalid { border-color: red; }
  p:not(.plain) { color: navy; }
</style>
<p><a href="#">Hover over me</a> <button>Tab to me</button></p>
<ul><li>One</li><li>Two</li><li>Three</li><li>Four</li></ul>
<input type="email" value="not an email">
<p>Navy paragraph.</p>
<p class="plain">Plain paragraph.</p>
```

## Pseudo-elements

Pseudo-elements style a **part** of an element, written with `::`:

```html run
<style>
  p::first-letter { font-size: 2em; color: #b7410e; }
  .tag::before { content: "#"; color: gray; }
  ::selection { background: gold; }
</style>
<p>Once upon a time, in a land of stylesheets...</p>
<p><span class="tag">css</span> <span class="tag">tutorial</span></p>
```

```quiz
? Which selector matches `<p class="note">`?
- #note
* .note
- p#note

? What does `ul > li` select?
* `<li>` elements that are direct children of a `<ul>`
- Every `<li>` after a `<ul>`
- `<ul>` elements inside an `<li>`

? Which selector matches a link the mouse is over?
- a:focus
* a:hover
- a::over
```

# Responsive Design

A *responsive* page adapts to every screen, from a phone to a wide monitor. Three tools do most of the work: the viewport meta tag, flexible layouts, and media queries.

## 1. The viewport meta tag

Without it, phones pretend to be a desktop-sized screen and shrink the page. Every page should include:

```html
<meta name="viewport" content="width=device-width, initial-scale=1">
```

## 2. Flexible sizes

Use percentages, `fr`, `rem` and `max-width` instead of fixed pixel widths, and keep images inside their containers:

```css
img { max-width: 100%; height: auto; }
.container { width: min(100% - 2rem, 1100px); margin-inline: auto; }
```

## 3. Media queries

A media query applies rules only when a condition is true, such as a minimum viewport width:

```html run
<style>
  .cols { display: grid; gap: 12px; grid-template-columns: 1fr; }
  .cols div { background: #ddd6fe; padding: 20px; border-radius: 8px; }
  .size::after { content: "narrow layout: one column"; }

  @media (min-width: 600px) {
    .cols { grid-template-columns: 1fr 1fr; }
    .size::after { content: "medium layout: two columns"; }
  }
  @media (min-width: 900px) {
    .cols { grid-template-columns: repeat(4, 1fr); }
    .size::after { content: "wide layout: four columns"; }
  }
</style>
<p class="size"></p>
<div class="cols"><div>A</div><div>B</div><div>C</div><div>D</div></div>
```

Resize the browser window and watch the layout change.

## Mobile first

Write the base styles for small screens, then add `min-width` queries for bigger ones. Small screens get the simplest CSS, and each breakpoint only *adds* layout.

## Other useful media features

| Query | True when |
|---|---|
| `(orientation: landscape)` | The viewport is wider than tall |
| `(prefers-color-scheme: dark)` | The user chose a dark theme |
| `(prefers-reduced-motion: reduce)` | The user asked for less animation |
| `(hover: hover)` | The main pointer can hover (a mouse, not a finger) |
| `print` | The page is being printed |

```html run
<style>
  body { background: #ffffff; color: #111827; }
  @media (prefers-color-scheme: dark) {
    body { background: #111827; color: #f9fafb; }
  }
  @media print {
    .no-print { display: none; }
  }
</style>
<p>This page follows your system's light or dark theme.</p>
<p class="no-print">This line is hidden when you print the page.</p>
```

## Container queries

A container query styles a component by the size of **its container**, not the whole window, so the same card works in a sidebar and in the main column:

```html run
<style>
  .wrap { container-type: inline-size; border: 1px dashed #999; margin-bottom: 10px; }
  .card { display: grid; gap: 8px; padding: 10px; background: #ecfeff; }
  @container (min-width: 400px) {
    .card { grid-template-columns: 120px 1fr; }
  }
</style>
<div class="wrap" style="width: 300px;"><div class="card"><strong>Image</strong><span>Narrow container: stacked</span></div></div>
<div class="wrap" style="width: 520px;"><div class="card"><strong>Image</strong><span>Wide container: side by side</span></div></div>
```

```quiz
? Which tag stops phones from shrinking the page?
* <meta name="viewport" content="width=device-width, initial-scale=1">
- <meta name="mobile" content="yes">
- <link rel="responsive">

? What does "mobile first" mean?
* Base styles for small screens, then `min-width` queries add to them
- Building only for phones
- Testing on a phone before a computer

? Which query matches users who prefer a dark theme?
- (theme: dark)
* (prefers-color-scheme: dark)
- (dark-mode: on)
```

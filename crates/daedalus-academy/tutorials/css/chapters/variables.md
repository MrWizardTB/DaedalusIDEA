# Custom Properties

*Custom properties*, often called CSS variables, store a value once and reuse it everywhere. Their names start with two dashes, and `var()` reads them.

```html run
<style>
  :root {
    --brand: #d9a441;
    --text: #1f2937;
    --radius: 10px;
    --space: 1rem;
  }
  .card { border: 2px solid var(--brand); border-radius: var(--radius);
          padding: var(--space); color: var(--text); margin-bottom: var(--space); }
  .button { background: var(--brand); border: none; padding: calc(var(--space) / 2) var(--space);
            border-radius: var(--radius); }
</style>
<div class="card">A card using the shared variables.</div>
<button class="button">Same brand colour</button>
```

Defining them on `:root` (the `<html>` element) makes them available to the whole page. Change `--brand` once and every use follows.

## Fallbacks

`var(--name, fallback)` uses the fallback when the variable is not set:

```css
color: var(--accent, steelblue);
```

## They cascade and inherit

Custom properties follow the cascade like any property, so a section of the page can override them:

```html run
<style>
  :root { --accent: #2563eb; }
  .danger { --accent: #dc2626; }
  .tag { color: white; background: var(--accent); padding: 2px 10px; border-radius: 999px; }
</style>
<p><span class="tag">default</span></p>
<div class="danger"><p><span class="tag">inside .danger</span></p></div>
```

## Theming

A theme is just a different set of values:

```html run
<style>
  :root { --bg: #ffffff; --fg: #111827; --muted: #6b7280; }
  .dark { --bg: #0f172a; --fg: #f1f5f9; --muted: #94a3b8; }
  .panel { background: var(--bg); color: var(--fg); padding: 1rem; border-radius: 8px; margin: 6px 0; }
  .panel small { color: var(--muted); }
</style>
<div class="panel">Light panel <small>muted text</small></div>
<div class="panel dark">Dark panel <small>muted text</small></div>
```

## Changing them from JavaScript

```html run
<style>
  :root { --hue: 200; }
  .swatch { width: 200px; height: 60px; border-radius: 8px; background: hsl(var(--hue) 70% 50%); }
</style>
<div class="swatch"></div>
<input type="range" min="0" max="360" value="200"
       oninput="document.documentElement.style.setProperty('--hue', this.value)">
```

```quiz
? How must a custom property's name start?
- $
* --
- @

? How do you read a custom property?
* var(--name)
- get(--name)
- $name

? Can a custom property be overridden inside one section of the page?
* Yes, custom properties cascade and inherit
- No, they are global constants
```

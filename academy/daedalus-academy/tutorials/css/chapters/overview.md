# CSS Overview

**CSS** (Cascading Style Sheets) controls how HTML looks: colours, fonts, spacing, layout and animation. HTML says *what* the content is; CSS says *how it is presented*.

```html run
<style>
  h1 { color: #b7410e; font-family: Georgia, serif; }
  p  { color: #444; font-size: 18px; line-height: 1.6; }
</style>
<h1>Styled with CSS</h1>
<p>The same HTML, dressed up by two short rules.</p>
```

## Anatomy of a rule

```css
selector {
  property: value;
  another-property: value;
}
```

- The **selector** picks which elements the rule applies to (`h1`, `p`).
- Each **declaration** sets a **property** to a **value**, and ends with `;`.

## Three ways to add CSS

| Way | Example | Use it for |
|---|---|---|
| External stylesheet | `<link rel="stylesheet" href="site.css">` | Real sites: one file styles every page |
| `<style>` element | `<style> p { color: red; } </style>` | Single pages and examples |
| Inline `style` attribute | `<p style="color: red">` | Quick tests; avoid in real code |

```html run
<style>
  .note { background: #fffbe6; border-left: 4px solid #d9a441; padding: 8px 12px; }
</style>
<p class="note">A rule in a &lt;style&gt; element, applied through a class.</p>
<p style="font-style: italic;">An inline style on just this paragraph.</p>
```

## Comments

```css
/* Comments look like this, and can span lines. */
```

> Every CSS example in this tutorial opens as a page in your browser. Edit the CSS, save, and reload the browser to see the change.

```quiz
? What does CSS control?
- The structure of a page
* The presentation of a page
- What happens on a click

? In `p { color: red; }`, what is `color`?
- A selector
* A property
- A value

? Which way of adding CSS is best for a whole website?
* An external stylesheet linked from every page
- Inline style attributes
- A <style> element in every page
```

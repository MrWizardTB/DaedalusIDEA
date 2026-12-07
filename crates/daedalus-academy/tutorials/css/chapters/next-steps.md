# Where to Go Next

You can now style text, colour and space, build layouts with Flexbox and Grid, make them responsive, theme them with custom properties, and bring them to life with transitions. Here is a small landing page that combines all of it:

```html run
<style>
  :root { --brand: #d9a441; --ink: #1c1917; --paper: #fafaf9; --radius: 14px; }
  *, *::before, *::after { box-sizing: border-box; }
  body { margin: 0; font-family: system-ui, sans-serif; color: var(--ink); background: var(--paper); }
  header { display: flex; align-items: center; justify-content: space-between; padding: 1rem 2rem; }
  header strong { color: var(--brand); font-size: 1.3rem; }
  .hero { text-align: center; padding: 3rem 1rem; }
  .hero h1 { font-size: clamp(2rem, 6vw, 3.5rem); margin: 0 0 1rem; }
  .cta { background: var(--brand); border: none; padding: 0.8rem 1.6rem; border-radius: 999px;
         font-size: 1rem; cursor: pointer; transition: transform 0.2s; }
  .cta:hover { transform: translateY(-2px); }
  .features { display: grid; gap: 1rem; padding: 2rem; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); }
  .features div { background: white; padding: 1.5rem; border-radius: var(--radius);
                  box-shadow: 0 4px 16px rgb(0 0 0 / 0.08); }
</style>
<header><strong>Daedalus</strong><nav>Docs · Blog</nav></header>
<section class="hero">
  <h1>Build things you love</h1>
  <button class="cta">Get started</button>
</section>
<section class="features">
  <div><h3>Fast</h3><p>Starts in a blink.</p></div>
  <div><h3>Light</h3><p>Uses little memory.</p></div>
  <div><h3>Offline</h3><p>Works anywhere.</p></div>
</section>
```

## Practice ideas

- Restyle the HTML tutorial's bakery page with a brand colour and a Grid layout.
- Build a responsive photo gallery that goes from one to four columns.
- Make a dark-mode toggle with custom properties and a little JavaScript.

## Topics to explore

| Topic | What it gives you |
|---|---|
| CSS nesting | Writing child rules inside parent rules |
| `:has()` | Styling a parent based on its children |
| Cascade layers (`@layer`) | Organising large stylesheets |
| Logical properties | `margin-inline`, `padding-block`: layouts that work in any writing direction |
| Scroll snap | Carousels without JavaScript |

## Next tutorial

**JavaScript** makes pages interactive: reacting to clicks, fetching data, and changing the page.

```quiz
? Which layout tool would you use for a gallery that changes its number of columns?
* Grid with repeat(auto-fit, minmax(...))
- Floats
- A table

? Which selector styles a parent based on what it contains?
* :has()
- :parent()
- :contains()
```

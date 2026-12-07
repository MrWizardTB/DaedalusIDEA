# Grid

**CSS Grid** lays out items in two dimensions, rows **and** columns. Flexbox is best for a line of items; Grid is best for whole page layouts and galleries.

```html run
<style>
  .grid { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 10px; }
  .grid div { background: #6366f1; color: white; padding: 20px; border-radius: 6px; }
</style>
<div class="grid">
  <div>1</div><div>2</div><div>3</div>
  <div>4</div><div>5</div><div>6</div>
</div>
```

## Defining tracks

| Value | Means |
|---|---|
| `200px 1fr` | A fixed 200px column, then one taking the rest |
| `1fr 2fr` | The second column is twice as wide as the first |
| `repeat(4, 1fr)` | Four equal columns |
| `minmax(150px, 1fr)` | At least 150px, at most a share of the free space |
| `auto` | As big as the content |

`fr` means a *fraction* of the free space.

## A responsive gallery without media queries

```html run
<style>
  .gallery { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 12px; }
  .gallery div { aspect-ratio: 4 / 3; border-radius: 8px;
                 background: linear-gradient(135deg, #f59e0b, #ef4444); }
</style>
<div class="gallery">
  <div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div>
</div>
```

Resize the window: the number of columns changes by itself.

## Placing items

Items can span several tracks, using the numbered grid lines:

```html run
<style>
  .board { display: grid; grid-template-columns: repeat(4, 1fr); grid-auto-rows: 70px; gap: 8px; }
  .board div { background: #e2e8f0; padding: 8px; }
  .big { grid-column: 1 / 3; grid-row: 1 / 3; background: #fbbf24 !important; }
  .wide { grid-column: span 2; background: #a7f3d0 !important; }
</style>
<div class="board">
  <div class="big">Spans 2×2</div>
  <div>b</div><div>c</div><div>d</div><div>e</div>
  <div class="wide">Spans two columns</div>
  <div>f</div><div>g</div>
</div>
```

## Named areas

`grid-template-areas` draws the layout as text:

```html run
<style>
  .page {
    display: grid;
    grid-template-columns: 180px 1fr;
    grid-template-rows: auto 1fr auto;
    grid-template-areas:
      "header header"
      "side   main"
      "footer footer";
    gap: 8px;
    min-height: 300px;
  }
  .page > * { padding: 12px; color: white; }
  header { grid-area: header; background: #0f172a; }
  aside  { grid-area: side;   background: #475569; }
  main   { grid-area: main;   background: #0284c7; }
  footer { grid-area: footer; background: #334155; }
</style>
<div class="page">
  <header>Header</header>
  <aside>Sidebar</aside>
  <main>Main content</main>
  <footer>Footer</footer>
</div>
```

## Aligning in a grid

`justify-items` and `align-items` align items inside their cells; `place-items: center` does both.

```quiz
? What does `1fr` mean?
* One fraction of the free space
- One pixel
- One font size

? How do you create four equal columns?
- grid-columns: 4;
* grid-template-columns: repeat(4, 1fr);
- columns: 1fr * 4;

? When is Grid usually a better choice than Flexbox?
* For two-dimensional layouts with rows and columns
- For a single row of buttons
- Never; they do the same thing
```

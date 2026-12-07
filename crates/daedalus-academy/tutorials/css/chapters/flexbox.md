# Flexbox

**Flexbox** lays out items in one direction, a row or a column, and distributes space between them. Set `display: flex` on a container, and its children become *flex items*.

```html run
<style>
  .row { display: flex; gap: 10px; background: #f1f5f9; padding: 10px; }
  .row div { background: #3b82f6; color: white; padding: 12px; border-radius: 6px; }
</style>
<div class="row">
  <div>One</div>
  <div>Two</div>
  <div>Three</div>
</div>
```

## The main and cross axes

`flex-direction` sets the **main axis**: `row` (the default) or `column`. The **cross axis** is perpendicular to it.

| Property (on the container) | Aligns along | Common values |
|---|---|---|
| `justify-content` | Main axis | `flex-start`, `center`, `flex-end`, `space-between`, `space-around`, `space-evenly` |
| `align-items` | Cross axis | `stretch`, `flex-start`, `center`, `flex-end`, `baseline` |
| `flex-wrap` | — | `nowrap`, `wrap` |
| `gap` | — | Space between items |

```html run
<style>
  .box { display: flex; height: 90px; background: #f1f5f9; margin-bottom: 8px; padding: 6px; }
  .box span { background: #10b981; color: white; padding: 6px 10px; }
</style>
<div class="box" style="justify-content: space-between; align-items: center;">
  <span>A</span><span>B</span><span>C</span>
</div>
<div class="box" style="justify-content: center; align-items: flex-end;">
  <span>A</span><span>B</span><span>C</span>
</div>
<div class="box" style="justify-content: space-evenly; align-items: stretch;">
  <span>A</span><span>B</span><span>C</span>
</div>
```

## Perfect centring

```html run
<style>
  .center { display: flex; justify-content: center; align-items: center;
            height: 200px; background: #fef3c7; }
</style>
<div class="center"><strong>Centred both ways</strong></div>
```

## Growing and shrinking

On the items, `flex: <grow> <shrink> <basis>` says how they share space. `flex: 1` means "take an equal share of the free space":

```html run
<style>
  .layout { display: flex; gap: 8px; }
  .layout > * { padding: 12px; color: white; }
  .side { flex: 0 0 150px; background: #64748b; }
  .main { flex: 1; background: #0ea5e9; }
  .wide { flex: 2; background: #8b5cf6; }
</style>
<div class="layout">
  <div class="side">150px fixed</div>
  <div class="main">flex: 1</div>
  <div class="wide">flex: 2 (twice as wide)</div>
</div>
```

## A navigation bar

```html run
<style>
  nav { display: flex; align-items: center; gap: 16px; background: #0f172a; padding: 10px 16px; }
  nav a { color: #e2e8f0; text-decoration: none; }
  nav .logo { font-weight: bold; color: #fbbf24; }
  nav .push { margin-left: auto; }
</style>
<nav>
  <a class="logo" href="#">Daedalus</a>
  <a href="#">Docs</a>
  <a href="#">Blog</a>
  <a class="push" href="#">Sign in</a>
</nav>
```

`margin-left: auto` on one item pushes it, and everything after it, to the far end.

## Wrapping cards

```html run
<style>
  .cards { display: flex; flex-wrap: wrap; gap: 12px; }
  .cards div { flex: 1 1 160px; background: #fce7f3; padding: 16px; border-radius: 8px; }
</style>
<div class="cards">
  <div>Card 1</div><div>Card 2</div><div>Card 3</div>
  <div>Card 4</div><div>Card 5</div>
</div>
```

Resize the window: cards wrap onto new rows and stretch to fill them.

```quiz
? Which property aligns flex items along the main axis?
* justify-content
- align-items
- align-content

? How do you centre one item both horizontally and vertically?
* display: flex; justify-content: center; align-items: center;
- text-align: center; vertical-align: middle;
- margin: center;

? What does `flex: 1` on every item do?
* The items share the free space equally
- Each item is 1px wide
- Only the first item grows
```

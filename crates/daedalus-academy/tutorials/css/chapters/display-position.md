# Display and Position

## display

The `display` property decides how a box takes part in layout.

| Value | Behaviour |
|---|---|
| `block` | Starts on a new line and takes the full width (`div`, `p`, `h1`) |
| `inline` | Flows within text; width and height are ignored (`span`, `a`) |
| `inline-block` | Flows within text, but accepts width, height and vertical padding |
| `none` | Removed from the page entirely |
| `flex`, `grid` | Lays out its **children** (next chapters) |

```html run
<style>
  span { background: #fde68a; padding: 4px; }
  .ib { display: inline-block; width: 120px; height: 50px; background: #bfdbfe; }
  .blk { display: block; background: #bbf7d0; margin-top: 8px; }
</style>
<p>Inline <span>spans</span> flow with <span>the text</span>.</p>
<p>Inline-block: <span class="ib">sized box</span> <span class="ib">another</span></p>
<span class="blk">A span made block</span>
```

`visibility: hidden` hides an element but keeps its space; `display: none` removes the space too.

## position

| Value | Positioned relative to | Leaves a gap? |
|---|---|---|
| `static` | Normal flow (the default) | — |
| `relative` | Its own normal position | Yes |
| `absolute` | The nearest positioned ancestor | No |
| `fixed` | The viewport (stays on screen while scrolling) | No |
| `sticky` | Normal flow, until it reaches an edge while scrolling | Yes |

Positioned elements are moved with `top`, `right`, `bottom` and `left`.

```html run
<style>
  .parent { position: relative; height: 150px; background: #eef2ff; }
  .badge { position: absolute; top: 10px; right: 10px; background: crimson; color: white;
           padding: 2px 8px; border-radius: 999px; }
  .nudged { position: relative; left: 30px; background: #fef3c7; }
</style>
<div class="parent">
  A relative parent
  <span class="badge">NEW</span>
  <p class="nudged">Moved 30px right, its original space kept.</p>
</div>
```

The badge sits in the corner of its `relative` parent. This *relative parent, absolute child* pattern is very common.

## Sticky headers

```html run
<style>
  header { position: sticky; top: 0; background: #1e293b; color: white; padding: 10px; }
  .long { height: 1500px; background: linear-gradient(#fff, #cbd5e1); }
</style>
<header>I stick to the top while you scroll</header>
<div class="long">Scroll down...</div>
```

## z-index

Positioned elements can overlap. `z-index` sets which one is on top: higher numbers are in front.

```html run
<style>
  .card { position: absolute; width: 120px; height: 80px; padding: 6px; color: white; }
  .one { background: #ef4444; top: 20px; left: 20px; z-index: 2; }
  .two { background: #3b82f6; top: 50px; left: 70px; z-index: 1; }
  .stage { position: relative; height: 160px; }
</style>
<div class="stage">
  <div class="card one">z-index 2 (front)</div>
  <div class="card two">z-index 1</div>
</div>
```

```quiz
? Which display value accepts a width but still flows within text?
- inline
* inline-block
- block

? An `absolute` element is positioned relative to...
* its nearest positioned ancestor
- the previous sibling
- always the page

? Which value keeps an element in view while the page scrolls past it, but only after it reaches an edge?
- fixed
* sticky
- absolute
```

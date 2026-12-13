# The Box Model

Every element is a rectangular box made of four layers, from the inside out:

1. **content**: the text or image;
2. **padding**: space inside the border;
3. **border**: a line around the padding;
4. **margin**: space outside the border, between this box and its neighbours.

```html run
<style>
  .box {
    width: 200px;
    padding: 20px;
    border: 5px solid #b7410e;
    margin: 30px;
    background: #fde;
  }
</style>
<div class="box">Content area</div>
```

Open the browser's developer tools (F12), select the box, and look at the box-model diagram in the *Computed* panel.

## box-sizing

By default, `width` sets only the **content** width, so the box above is really 200 + 2×20 + 2×5 = 250px wide. `box-sizing: border-box` makes `width` include padding and border, which is far easier to work with:

```html run
<style>
  .a, .b { width: 200px; padding: 20px; border: 5px solid; margin-bottom: 8px; }
  .a { box-sizing: content-box; background: #fee; }
  .b { box-sizing: border-box; background: #efe; }
</style>
<div class="a">content-box: 250px wide</div>
<div class="b">border-box: 200px wide</div>
```

Most projects start with this rule:

```css
*, *::before, *::after { box-sizing: border-box; }
```

## Shorthand values

`margin` and `padding` take one to four values, going clockwise from the top:

| Written | Means |
|---|---|
| `margin: 10px;` | All four sides |
| `margin: 10px 20px;` | Top and bottom 10px, left and right 20px |
| `margin: 10px 20px 30px;` | Top 10, sides 20, bottom 30 |
| `margin: 10px 20px 30px 40px;` | Top, right, bottom, left |

Each side also has its own property: `margin-top`, `padding-left` and so on.

## Centring a block

A block with a width and `margin: 0 auto` is centred horizontally:

```html run
<style>
  .center { width: 60%; margin: 0 auto; background: #eef; padding: 1rem; text-align: center; }
</style>
<div class="center">Centred block</div>
```

## Margin collapsing

When two vertical margins meet, they *collapse* into the larger of the two instead of adding up:

```html run
<style>
  .one { margin-bottom: 30px; background: #fdd; }
  .two { margin-top: 20px; background: #ddf; }
</style>
<p class="one">Margin below: 30px</p>
<p class="two">Margin above: 20px. The gap is 30px, not 50px.</p>
```

## Overflow

When content is too big for its box, `overflow` decides what happens:

```html run
<style>
  .small { width: 200px; height: 60px; border: 1px solid #999; margin-bottom: 10px; }
</style>
<div class="small" style="overflow: visible;">visible: this text is longer than the box can hold, so it spills out below.</div>
<br>
<div class="small" style="overflow: hidden;">hidden: this text is longer than the box can hold, so the rest is cut off.</div>
<div class="small" style="overflow: auto;">auto: this text is longer than the box can hold, so a scroll bar appears when needed.</div>
```

```quiz
? Which layer is between the content and the border?
* padding
- margin
- outline

? With `box-sizing: border-box`, what does `width` include?
* Content, padding and border
- Only the content
- Content, padding, border and margin

? What does `margin: 0 auto` do to a block with a set width?
* Centres it horizontally
- Removes all its margins
- Centres it vertically
```

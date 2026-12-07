# Transitions and Animations

## Transitions

A transition animates a property **between two states**, for example on hover:

```html run
<style>
  .btn {
    background: #2563eb; color: white; border: none; padding: 12px 24px; border-radius: 8px;
    transition: background-color 0.3s ease, transform 0.2s ease;
  }
  .btn:hover { background: #1d4ed8; transform: translateY(-3px) scale(1.05); }
</style>
<button class="btn">Hover me</button>
```

`transition: property duration timing-function delay`. Timing functions include `ease`, `linear`, `ease-in`, `ease-out` and `cubic-bezier(...)`.

## Transforms

`transform` moves, rotates, scales and skews an element without affecting the layout around it:

```html run
<style>
  .t { display: inline-block; width: 70px; height: 70px; margin: 20px; background: #f59e0b; }
</style>
<div class="t" style="transform: rotate(20deg);"></div>
<div class="t" style="transform: scale(0.6);"></div>
<div class="t" style="transform: translateX(20px);"></div>
<div class="t" style="transform: skewX(15deg);"></div>
```

Transforms and `opacity` are cheap to animate; animating `width`, `top` or `margin` makes the browser recompute layout and can stutter.

## Keyframe animations

`@keyframes` defines the steps of an animation, and `animation` applies it:

```html run
<style>
  @keyframes pulse {
    0%   { transform: scale(1);   opacity: 1; }
    50%  { transform: scale(1.2); opacity: 0.6; }
    100% { transform: scale(1);   opacity: 1; }
  }
  @keyframes spin { to { transform: rotate(360deg); } }
  .dot { width: 40px; height: 40px; border-radius: 50%; background: #ef4444;
         animation: pulse 1.2s ease-in-out infinite; }
  .spinner { width: 40px; height: 40px; border: 4px solid #e5e7eb; border-top-color: #3b82f6;
             border-radius: 50%; animation: spin 0.8s linear infinite; margin-top: 20px; }
</style>
<div class="dot"></div>
<div class="spinner"></div>
```

| Property | Example |
|---|---|
| `animation-name` | `pulse` |
| `animation-duration` | `1.2s` |
| `animation-iteration-count` | `3`, `infinite` |
| `animation-direction` | `alternate` |
| `animation-fill-mode` | `forwards` (keep the last frame) |
| `animation-delay` | `0.5s` |

## A loading bar

```html run
<style>
  @keyframes fill { from { width: 0; } to { width: 100%; } }
  .track { width: 300px; height: 10px; background: #e5e7eb; border-radius: 999px; overflow: hidden; }
  .bar { height: 100%; background: linear-gradient(90deg, #22c55e, #16a34a);
         animation: fill 3s ease-out forwards; }
</style>
<div class="track"><div class="bar"></div></div>
```

## Respect reduced motion

Some people get dizzy from motion. Turn big animations off when they ask:

```css
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after { animation: none !important; transition: none !important; }
}
```

```quiz
? What does a transition need to run?
* A change of a property's value, for example on :hover
- A @keyframes rule
- JavaScript

? Which properties are cheapest to animate?
* transform and opacity
- width and height
- margin and padding

? What does `animation-iteration-count: infinite` do?
* Repeats the animation forever
- Runs it once very slowly
- Disables it
```

# Images

The `<img>` element embeds an image. It is an empty element with two essential attributes:

- `src`: where the image is (a file path or URL);
- `alt`: a text alternative, read by screen readers and shown if the image cannot load.

```html run
<img src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' height='120'%3E%3Crect width='200' height='120' fill='%2387ceeb'/%3E%3Ccircle cx='150' cy='35' r='20' fill='%23ffd700'/%3E%3Cpath d='M0 120 L70 50 L130 120 Z' fill='%23228b22'/%3E%3C/svg%3E"
     alt="A green mountain under a yellow sun"
     width="200" height="120">
```

This example uses a *data URL*, which embeds a small SVG picture in the page itself. On a real site you would write `src="images/mountain.png"`.

## Writing good alt text

- Describe what matters about the image in context: `alt="Bar chart: sales doubled in 2025"`.
- For purely decorative images, use an empty value: `alt=""`, so screen readers skip them.
- Do not start with "Image of"; screen readers already say it is an image.

## Size

Set `width` and `height` (in pixels) to the image's real size. The browser then reserves the space before the image loads, so the page does not jump around. Scale images with CSS.

## Image formats

| Format | Best for |
|---|---|
| JPEG | Photographs |
| PNG | Screenshots, images with transparency |
| SVG | Logos, icons, diagrams (vector: sharp at any size) |
| WebP, AVIF | Modern formats: smaller files for photos and graphics |
| GIF | Simple animations (WebP and video are usually better) |

## Figures and captions

`<figure>` groups an image with its caption, `<figcaption>`:

```html run
<figure>
  <img src="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='100'%3E%3Crect width='160' height='100' rx='12' fill='%23b7410e'/%3E%3Ctext x='80' y='60' font-size='28' text-anchor='middle' fill='white'%3ERust%3C/text%3E%3C/svg%3E"
       alt="An orange tile with the word Rust" width="160" height="100">
  <figcaption>Figure 1: a tile drawn in SVG.</figcaption>
</figure>
```

## Lazy loading

Images far down a page can wait until the reader scrolls near them:

```html
<img src="photo.jpg" alt="..." width="800" height="600" loading="lazy">
```

## Inline SVG

SVG can also be written directly into HTML, and styled with CSS:

```html run
<svg width="220" height="60" role="img" aria-label="Three coloured circles">
  <circle cx="30" cy="30" r="25" fill="tomato"/>
  <circle cx="110" cy="30" r="25" fill="gold"/>
  <circle cx="190" cy="30" r="25" fill="seagreen"/>
</svg>
```

```quiz
? Which attribute gives a text alternative for an image?
- title
* alt
- desc

? What alt text should a purely decorative image have?
- "decoration"
* An empty value: alt=""
- No alt attribute at all

? Which format stays sharp at any size?
- JPEG
- PNG
* SVG
```

# The Head: Meta, Styles and Scripts

The `<head>` holds information about the page that is not shown directly: the title, the character set, how to scale on phones, styles and scripts.

```html run
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="description" content="A short summary for search results.">
  <title>Head Demo</title>
  <style>
    body { font-family: Georgia, serif; background: #fdf6e3; color: #333; margin: 2rem; }
    h1 { color: #b58900; }
  </style>
</head>
<body>
  <h1>Styled by the head</h1>
  <p>The CSS in the head's &lt;style&gt; element styles this page.</p>
</body>
</html>
```

## Important meta tags

| Tag | Purpose |
|---|---|
| `<meta charset="utf-8">` | Text encoding: put it first in the head |
| `<meta name="viewport" ...>` | Makes pages fit phone screens; always include it |
| `<meta name="description" ...>` | The summary search engines may show |
| `<meta name="theme-color" content="#d9a441">` | Colour for the browser's toolbar on some phones |

## Linking stylesheets and icons

```html
<link rel="stylesheet" href="styles.css">
<link rel="icon" href="favicon.svg" type="image/svg+xml">
```

An external stylesheet is shared by every page of a site and cached by the browser.

## Scripts

`<script>` runs JavaScript. External scripts are loaded with `src`; `defer` waits until the HTML is read, so the script can safely use the page's elements:

```html
<script src="app.js" defer></script>
```

```html run
<p id="greeting">Waiting for JavaScript...</p>
<script>
  document.getElementById("greeting").textContent =
    "JavaScript changed this text at " + new Date().toLocaleTimeString();
</script>
```

## Social previews

Open Graph tags control the card shown when a link to your page is shared:

```html
<meta property="og:title" content="Daedalus Academy">
<meta property="og:description" content="Learn to program, one chapter at a time.">
<meta property="og:image" content="https://example.com/preview.png">
```

```quiz
? Which meta tag makes a page fit a phone screen?
- charset
* viewport
- description

? What does `defer` on a script do?
* Runs it after the HTML has been read
- Never runs it
- Runs it before anything else

? How do you include an external stylesheet?
- <style src="styles.css">
* <link rel="stylesheet" href="styles.css">
- <css>styles.css</css>
```

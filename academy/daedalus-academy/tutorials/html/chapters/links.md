# Links

Links are what make the web a web. The `<a>` (anchor) element links to another page, a place on the same page, a file, an email address or a phone number.

```html run
<p>Visit the <a href="https://developer.mozilla.org/">MDN Web Docs</a> to learn more.</p>
```

The `href` attribute holds the destination; the content of the element is what the user clicks.

## Absolute and relative URLs

| Kind | Example | Points to |
|---|---|---|
| Absolute | `https://example.com/about.html` | A full address on any site |
| Relative | `about.html` | A file in the same folder |
| Relative | `pages/contact.html` | A file in a subfolder |
| Relative | `../index.html` | A file in the parent folder |
| Root-relative | `/images/logo.png` | From the root of the current site |

Use relative links between pages of your own site, so it keeps working when you move it.

## Opening in a new tab

```html run
<a href="https://www.wikipedia.org/" target="_blank" rel="noopener">Wikipedia (new tab)</a>
```

`rel="noopener"` stops the new page from controlling the one that opened it. Open new tabs sparingly: users can always choose to do it themselves.

## Links within a page

Give an element an `id`, then link to it with `#id`:

```html run
<nav>
  <a href="#chapter1">Chapter 1</a> |
  <a href="#chapter2">Chapter 2</a>
</nav>
<h2 id="chapter1">Chapter 1</h2>
<p style="height: 600px;">A long chapter...</p>
<h2 id="chapter2">Chapter 2</h2>
<p>You jumped here. <a href="#">Back to top</a></p>
```

## Email, phone and downloads

```html run
<p><a href="mailto:hello@example.com?subject=Question">Send us an email</a></p>
<p><a href="tel:+15551234567">Call +1 555 123 4567</a></p>
<p><a href="data:text/plain,Hello%20from%20a%20file" download="hello.txt">Download a text file</a></p>
```

## Good link text

Link text should say where the link goes. "Read the [installation guide]" is far better than "click [here]", for every reader and especially for screen-reader users, who often list all the links on a page.

```quiz
? Which attribute holds a link's destination?
- src
* href
- link

? How do you link to the element with `id="faq"` on the same page?
- href="faq"
* href="#faq"
- href="@faq"

? What does `target="_blank"` do?
* Opens the link in a new tab or window
- Makes the link invisible
- Downloads the page
```

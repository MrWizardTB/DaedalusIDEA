# Audio, Video and Embeds

HTML can play audio and video without plug-ins, and embed other pages.

## Video

```html
<video src="clip.mp4" controls width="640" height="360" poster="cover.jpg">
  Your browser cannot play this video.
</video>
```

| Attribute | Effect |
|---|---|
| `controls` | Show play, pause, volume and the timeline |
| `autoplay` | Start playing at once (browsers allow it only when `muted`) |
| `muted` | Start without sound |
| `loop` | Start again at the end |
| `poster` | An image shown before playback |
| `preload` | `none`, `metadata` or `auto` |

Offer several formats with `<source>`; the browser plays the first one it supports. `<track>` adds subtitles:

```html
<video controls width="640">
  <source src="clip.webm" type="video/webm">
  <source src="clip.mp4" type="video/mp4">
  <track src="subtitles-en.vtt" kind="subtitles" srclang="en" label="English">
</video>
```

## Audio

```html
<audio controls>
  <source src="song.ogg" type="audio/ogg">
  <source src="song.mp3" type="audio/mpeg">
</audio>
```

## A playable example

This page generates a short beep with JavaScript and plays it in an `<audio>` element, so it works offline:

```html run
<p>Press play to hear a 440 Hz tone.</p>
<audio id="beep" controls></audio>
<script>
  const rate = 8000, seconds = 1, n = rate * seconds;
  const data = new Uint8Array(44 + n);
  const view = new DataView(data.buffer);
  const text = (o, s) => [...s].forEach((c, i) => view.setUint8(o + i, c.charCodeAt(0)));
  text(0, "RIFF"); view.setUint32(4, 36 + n, true); text(8, "WAVEfmt ");
  view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true);
  view.setUint32(24, rate, true); view.setUint32(28, rate, true);
  view.setUint16(32, 1, true); view.setUint16(34, 8, true); text(36, "data"); view.setUint32(40, n, true);
  for (let i = 0; i < n; i++) data[44 + i] = 128 + 60 * Math.sin(2 * Math.PI * 440 * i / rate);
  document.getElementById("beep").src = URL.createObjectURL(new Blob([data], { type: "audio/wav" }));
</script>
```

## Embedding other pages

`<iframe>` shows another page inside yours, such as a map or a video player:

```html run
<iframe srcdoc="<h3 style='font-family:sans-serif'>I am a page inside a page</h3>"
        width="400" height="120" title="An embedded page"></iframe>
```

Give every iframe a `title` describing it. Many sites refuse to be embedded, and embedded pages can track users, so embed only what you trust.

```quiz
? Which attribute shows the video's play and pause buttons?
* controls
- buttons
- player

? Why list several `<source>` elements?
* So the browser can pick a format it supports
- To play them one after another
- To show several videos side by side

? Which element embeds another web page?
- <embed-page>
* <iframe>
- <frame>
```

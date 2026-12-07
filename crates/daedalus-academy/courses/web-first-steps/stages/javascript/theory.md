# Behaviour with JavaScript

JavaScript makes the page react. Keeping the **data** separate from the
page makes it easy to test: these functions take a list and return a
**new** list instead of changing the old one.

```js
const more = [...items, "new"];          // copy + one more
const flipped = items.map((x, i) => i === 0 ? x.toUpperCase() : x);
const short = items.filter((x) => x.length < 4);
```

`export` makes a function usable from other files (`import { addBook }
from "./app.js"`).

**Your task:** write the three functions in `app.js`.

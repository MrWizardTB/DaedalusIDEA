/** A new list with `title` added as a pending book (the input is not changed). */
export function addBook(books, title) {
  return [...books, { title, done: false }];
}

/** A new list where the book at `index` has its `done` flag flipped. */
export function toggle(books, index) {
  return books.map((book, i) => (i === index ? { ...book, done: !book.done } : book));
}

/** How many books are not done yet. */
export function remaining(books) {
  return books.filter((book) => !book.done).length;
}

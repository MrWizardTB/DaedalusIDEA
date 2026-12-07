/** A new list with `title` added as a pending book (the input is not changed). */
export function addBook(books, title) {
  // TODO: return a new array: the old books plus { title, done: false }
  return books;
}

/** A new list where the book at `index` has its `done` flag flipped. */
export function toggle(books, index) {
  // TODO: map over books and flip done only at index
  return books;
}

/** How many books are not done yet. */
export function remaining(books) {
  // TODO: filter the pending books and return how many there are
  return 0;
}

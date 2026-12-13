# Indexes and Views

## Indexes

Without an index, finding rows by a column means reading the whole table. An **index** is a sorted structure (usually a B-tree) that lets the database jump straight to matching rows, like the index at the back of a book.

![An index maps sorted values to rows](images/index.svg)

```sql run
CREATE TABLE users (id INTEGER PRIMARY KEY, email TEXT, country TEXT);
CREATE INDEX idx_users_email ON users (email);

EXPLAIN QUERY PLAN SELECT * FROM users WHERE email = 'ada@example.com';
EXPLAIN QUERY PLAN SELECT * FROM users WHERE country = 'UK';
```

The plan's `detail` column shows `SEARCH users USING INDEX idx_users_email (email=?)` for the first query and `SCAN users` for the second.

`EXPLAIN QUERY PLAN` shows how SQLite will run a query. `SEARCH … USING INDEX` is fast, while `SCAN users` reads every row. PostgreSQL and MySQL have `EXPLAIN` too.

## When to add an index

- Columns you filter or join on often (`WHERE email = ?`, `ON o.customer_id = c.id`).
- Primary keys and `UNIQUE` columns are indexed automatically.
- Indexes are not free: they use disk space and slow down every insert, update and delete a little. Do not index everything.

An index on several columns, `(country, city)`, helps queries that filter on `country`, or on `country` and `city`, but not on `city` alone.

## Views

A **view** is a saved query that you can use like a table. It stores no data; it runs its query each time:

```sql run
CREATE TABLE orders (id INTEGER PRIMARY KEY, customer TEXT, amount REAL, status TEXT);
INSERT INTO orders (customer, amount, status) VALUES
  ('Ada', 49.5, 'paid'), ('Ada', 189.0, 'paid'), ('Alan', 19.9, 'refunded'),
  ('Grace', 1299.0, 'paid'), ('Grace', 120.0, 'pending');

CREATE VIEW customer_totals AS
SELECT customer, count(*) AS orders, sum(amount) AS total
FROM orders
WHERE status = 'paid'
GROUP BY customer;

SELECT * FROM customer_totals WHERE total > 100 ORDER BY total DESC;
```

```output
customer | orders | total
---------+--------+------
Grace    | 1      | 1299
Ada      | 2      | 238.5
```

Views give complicated queries a name, hide details from users of the database, and can limit which columns people see.

```quiz
? What does an index speed up?
* Finding rows by the indexed columns
- Inserting rows
- Every query equally

? What does a view store?
- A copy of the rows
* A query, which runs each time the view is used
- An index

? What does `SCAN users` in a query plan mean?
- The index is used
* Every row of the table is read
- The query failed
```

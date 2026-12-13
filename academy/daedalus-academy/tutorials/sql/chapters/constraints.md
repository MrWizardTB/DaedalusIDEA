# Keys and Constraints

Constraints are rules the database enforces on every insert and update. They keep bad data out, whatever program writes to the table.

## Primary keys

A **primary key** identifies each row. It must be unique and not `NULL`:

```sql run
CREATE TABLE users (
  id    INTEGER PRIMARY KEY,
  email TEXT NOT NULL UNIQUE,
  age   INTEGER CHECK (age >= 0)
);

INSERT INTO users (email, age) VALUES ('ada@example.com', 36);
INSERT INTO users (email, age) VALUES ('alan@example.com', 41);
SELECT * FROM users;
```

```output
id | email            | age
---+------------------+----
1  | ada@example.com  | 36
2  | alan@example.com | 41
```

## Constraints reject bad rows

Each of these inserts breaks a rule, so the database refuses it. `INSERT OR IGNORE` skips rows that break a constraint, which lets this example show that only the valid row got in:

```sql run
CREATE TABLE users (
  id    INTEGER PRIMARY KEY,
  email TEXT NOT NULL UNIQUE,
  age   INTEGER CHECK (age >= 0)
);
INSERT INTO users (email, age) VALUES ('ada@example.com', 36);

INSERT OR IGNORE INTO users (email, age) VALUES ('ada@example.com', 20);  -- UNIQUE
INSERT OR IGNORE INTO users (email, age) VALUES (NULL, 20);               -- NOT NULL
INSERT OR IGNORE INTO users (email, age) VALUES ('kid@example.com', -1);  -- CHECK
INSERT OR IGNORE INTO users (email, age) VALUES ('grace@example.com', 85);

SELECT email, age FROM users;
```

```output
email             | age
------------------+----
ada@example.com   | 36
grace@example.com | 85
```

A plain `INSERT` would stop with an error such as `UNIQUE constraint failed: users.email`.

## Foreign keys

A **foreign key** says that a column must match a primary key in another table. It stops orders from pointing at customers that do not exist:

![orders.customer_id must match a customers.id](images/foreign-key.svg)

```sql run
PRAGMA foreign_keys = ON;   -- SQLite needs this; other databases always enforce FKs

CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE orders (
  id          INTEGER PRIMARY KEY,
  customer_id INTEGER NOT NULL REFERENCES customers(id) ON DELETE CASCADE,
  item        TEXT
);

INSERT INTO customers VALUES (1, 'Ada'), (2, 'Alan');
INSERT INTO orders (customer_id, item) VALUES (1, 'keyboard'), (1, 'mouse'), (2, 'monitor');

DELETE FROM customers WHERE id = 1;   -- CASCADE removes Ada's orders too
SELECT * FROM orders;
```

```output
id | customer_id | item
---+-------------+--------
3  | 2           | monitor
```

Inserting an order for customer 99 here would fail with `FOREIGN KEY constraint failed`: there is no such customer. (Foreign-key errors are not skipped by `OR IGNORE`.)

`ON DELETE CASCADE` deletes the dependent rows; the default (`RESTRICT`/`NO ACTION`) refuses to delete a customer who still has orders.

## Choosing keys

- Use a meaningless number (`INTEGER PRIMARY KEY`, `SERIAL`, `IDENTITY`) or a UUID as the primary key. Emails and names change; ids should not.
- Put `UNIQUE` on natural identifiers such as email addresses.
- Add `NOT NULL` wherever a value is required. It catches bugs early.

```quiz
? What two rules does a primary key enforce?
* Values are unique and not NULL
- Values are sorted and unique
- Values are numbers and positive

? What does a foreign key prevent?
- Duplicate rows
* Rows that point at a non-existent row in another table
- NULL values in every column

? What does ON DELETE CASCADE do when a customer is deleted?
- Refuses the delete
* Deletes that customer's orders too
- Sets the orders' customer_id to 0
```

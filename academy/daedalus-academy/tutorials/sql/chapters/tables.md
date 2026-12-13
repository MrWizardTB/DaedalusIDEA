# Creating Tables

`CREATE TABLE` defines a table: its name, its columns and each column's type.

```sql run
CREATE TABLE students (
  id     INTEGER PRIMARY KEY,
  name   TEXT NOT NULL,
  email  TEXT UNIQUE,
  year   INTEGER DEFAULT 1
);

INSERT INTO students (name, email) VALUES ('Ada', 'ada@uni.edu');
SELECT * FROM students;
```

```output
id | name | email       | year
---+------+-------------+-----
1  | Ada  | ada@uni.edu | 1
```

- `INTEGER PRIMARY KEY` makes `id` the row's unique identifier. SQLite fills it in automatically.
- `NOT NULL` means the column must have a value.
- `UNIQUE` means no two rows may have the same value.
- `DEFAULT 1` is used when an insert leaves the column out.

## Types

| SQLite type | Holds | Common in other databases |
|---|---|---|
| `INTEGER` | whole numbers | `INT`, `BIGINT`, `SERIAL` |
| `REAL` | decimals | `FLOAT`, `DOUBLE`, `NUMERIC(10,2)` |
| `TEXT` | strings | `VARCHAR(100)`, `TEXT` |
| `BLOB` | raw bytes | `BYTEA`, `BLOB` |

SQLite is flexible about types; PostgreSQL and MySQL are strict and will refuse, for example, text in an `INT` column. Write your tables as if the database were strict.

## Changing a table

`ALTER TABLE` adds or renames columns, and `DROP TABLE` deletes a table and all its rows:

```sql run
CREATE TABLE products (name TEXT, price REAL);
INSERT INTO products VALUES ('tea', 2.5);

ALTER TABLE products ADD COLUMN stock INTEGER DEFAULT 0;
ALTER TABLE products RENAME COLUMN name TO title;

SELECT * FROM products;
```

```output
title | price | stock
------+-------+------
tea   | 2.5   | 0
```

```sql run
CREATE TABLE temp_data (x INTEGER);
DROP TABLE IF EXISTS temp_data;
DROP TABLE IF EXISTS never_existed;   -- IF EXISTS: no error
SELECT count(*) AS tables_left FROM sqlite_schema WHERE type = 'table';
```

```output
tables_left
-----------
0
```

`DROP TABLE` cannot be undone outside a transaction, so be careful with it on real data.

```quiz
? What does NOT NULL on a column mean?
- The column is optional
* Every row must have a value in that column
- The column cannot be 0

? A column has DEFAULT 1. What value does a row get if the INSERT leaves it out?
* 1
- NULL
- 0

? Which statement adds a column to an existing table?
- UPDATE TABLE
* ALTER TABLE … ADD COLUMN
- INSERT COLUMN
```

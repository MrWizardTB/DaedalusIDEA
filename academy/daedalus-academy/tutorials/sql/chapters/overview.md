# SQL Overview

SQL (Structured Query Language, often said "sequel") is the language for working with **relational databases**. A relational database stores data in **tables**: rows of records, each with the same named columns.

![A table: columns describe the data, rows hold it](images/table.svg)

Almost every application stores data this way. PostgreSQL, MySQL, SQLite, SQL Server and Oracle all speak SQL, with small differences between them.

## You say what, not how

SQL is *declarative*: you describe the result you want, and the database works out how to get it.

```sql run
CREATE TABLE books (title TEXT, author TEXT, year INTEGER);
INSERT INTO books VALUES
  ('Dune', 'Frank Herbert', 1965),
  ('Neuromancer', 'William Gibson', 1984),
  ('Foundation', 'Isaac Asimov', 1951);

SELECT title, year FROM books WHERE year < 1970 ORDER BY year;
```

```output
title      | year
-----------+-----
Foundation | 1951
Dune       | 1965
```

That one `SELECT` says: *from the books table, keep the rows before 1970, show the title and year, oldest first*. You never write a loop.

## SQLite in this tutorial

The examples run on **SQLite**, a complete SQL database in one small library. Each **Try it** starts with a fresh, empty database in memory, so every example creates the tables it needs. Almost everything here works the same in PostgreSQL and MySQL; differences are pointed out where they matter.

## The parts of SQL

| Part | Statements | Does |
|---|---|---|
| define | `CREATE`, `ALTER`, `DROP` | tables and their structure |
| change | `INSERT`, `UPDATE`, `DELETE` | the rows |
| query | `SELECT` | reads data |
| control | `BEGIN`, `COMMIT`, `ROLLBACK` | transactions |

Keywords are not case-sensitive (`select` works), but writing them in capitals makes queries easier to read. Statements end with `;`.

```quiz
? How does a relational database store data?
- As one long text file
* In tables of rows and columns
- As a tree of objects

? What does "declarative" mean for SQL?
* You describe the result, and the database decides how to compute it
- You must declare every variable first
- Queries run in the order you declare them

? Which statement reads data?
- INSERT
* SELECT
- CREATE
```

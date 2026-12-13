# Inserting Rows

`INSERT INTO` adds rows. Name the columns, then give the values in the same order:

```sql run
CREATE TABLE pets (id INTEGER PRIMARY KEY, name TEXT, species TEXT, age INTEGER);

INSERT INTO pets (name, species, age) VALUES ('Rex', 'dog', 3);
INSERT INTO pets (name, species, age) VALUES ('Tom', 'cat', 5);

SELECT * FROM pets;
```

```output
id | name | species | age
---+------+---------+----
1  | Rex  | dog     | 3
2  | Tom  | cat     | 5
```

Always list the columns. `INSERT INTO pets VALUES (...)` also works, but breaks as soon as someone adds a column to the table.

## Several rows at once

```sql run
CREATE TABLE cities (name TEXT, country TEXT, population INTEGER);

INSERT INTO cities (name, country, population) VALUES
  ('Tokyo', 'Japan', 37400000),
  ('Lagos', 'Nigeria', 15400000),
  ('Lima', 'Peru', 10900000);

SELECT count(*) AS cities FROM cities;
```

```output
cities
------
3
```

## Text and quotes

Text goes in **single quotes**. To put a single quote inside text, write two:

```sql run
CREATE TABLE quotes (author TEXT, line TEXT);
INSERT INTO quotes VALUES ('Grace Hopper', 'It''s easier to ask forgiveness than permission.');
SELECT author, line FROM quotes;
```

```output
author       | line
-------------+------------------------------------------------
Grace Hopper | It's easier to ask forgiveness than permission.
```

Double quotes are for *names* (columns, tables) that contain spaces or keywords, such as `"order"`. Never build SQL by pasting user input into a string: use your language's *parameters* (`?` placeholders) so the database treats the input as data. That is how SQL injection attacks are prevented.

## Inserting from a query

`INSERT … SELECT` copies rows from another query:

```sql run
CREATE TABLE orders (item TEXT, qty INTEGER);
INSERT INTO orders VALUES ('tea', 2), ('jam', 0), ('bread', 1);

CREATE TABLE to_ship (item TEXT, qty INTEGER);
INSERT INTO to_ship (item, qty)
SELECT item, qty FROM orders WHERE qty > 0;

SELECT * FROM to_ship;
```

```output
item  | qty
------+----
tea   | 2
bread | 1
```

```quiz
? How do you write the text It's in SQL?
- "It's"
* 'It''s'
- 'It\'s'

? Why should an INSERT list its columns?
* It keeps working when columns are added or reordered
- It is faster
- SQL requires it

? How should an app pass user input into a query?
- By concatenating it into the SQL string
* As parameters (placeholders), so it is treated as data
- In double quotes
```

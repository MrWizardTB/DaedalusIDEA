# SELECT

`SELECT` reads rows from a table. List the columns you want after `SELECT`, and the table after `FROM`.

All the examples in the next chapters use this small table of employees:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT * FROM employees;
```

```output
id | name    | dept        | salary | hired
---+---------+-------------+--------+-----------
1  | Ada     | Engineering | 9500   | 2019-03-01
2  | Alan    | Engineering | 8700   | 2021-07-15
3  | Grace   | Research    | 9900   | 2016-01-10
4  | Linus   | Engineering | 7800   | 2023-02-20
5  | Barbara | Sales       | 6100   | 2020-11-05
6  | Ken     | Sales       | 5800   | 2022-06-30
```

`*` means "every column". In real code, name the columns you need: the query stays correct if the table changes, and the database sends less data.

## Choosing columns

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, dept FROM employees;
```

```output
name    | dept
--------+------------
Ada     | Engineering
Alan    | Engineering
Grace   | Research
Linus   | Engineering
Barbara | Sales
Ken     | Sales
```

## Calculated columns and aliases

A column can be an expression, and `AS` gives it a name:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT name, salary, salary * 12 AS yearly, salary * 1.05 AS after_raise
FROM employees;
```

```output
name    | salary | yearly | after_raise
--------+--------+--------+------------
Ada     | 9500   | 114000 | 9975
Alan    | 8700   | 104400 | 9135
Grace   | 9900   | 118800 | 10395
Linus   | 7800   | 93600  | 8190
Barbara | 6100   | 73200  | 6405
Ken     | 5800   | 69600  | 6090
```

## DISTINCT

`DISTINCT` removes duplicate rows from the result:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT DISTINCT dept FROM employees;
```

```output
dept
-----------
Engineering
Research
Sales
```

## The order of a query

A full `SELECT` can have these parts, always written in this order:

```sql
SELECT   columns
FROM     table
WHERE    row filter
GROUP BY grouping
HAVING   group filter
ORDER BY sorting
LIMIT    how many
```

The database does not run them in that order, though:

![The order a SELECT is evaluated in](images/select-order.svg)

That is why a column alias from `SELECT` cannot be used in `WHERE`: when `WHERE` runs, the alias does not exist yet.

```quiz
? What does SELECT * return?
- The first column
* Every column
- The number of rows

? What does DISTINCT do?
- Sorts the rows
* Removes duplicate rows from the result
- Shows only unique columns

? Why can't WHERE use an alias defined in SELECT?
* WHERE is evaluated before SELECT, so the alias does not exist yet
- Aliases only work with numbers
- WHERE can only use the first column
```

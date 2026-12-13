# GROUP BY and HAVING

`GROUP BY` splits the rows into groups that share a value, then computes aggregates for each group.

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT dept, count(*) AS people, sum(salary) AS payroll
FROM employees
GROUP BY dept;
```

```output
dept        | people | payroll
------------+--------+--------
Engineering | 3      | 26000
Research    | 1      | 9900
Sales       | 2      | 11900
```

![GROUP BY collects rows into groups, one result row per group](images/group-by.svg)

Every column in `SELECT` must either be in `GROUP BY` or inside an aggregate function.

## Grouping by an expression

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT strftime('%Y', hired) AS year, count(*) AS hires
FROM employees
GROUP BY year
ORDER BY year;
```

```output
year | hires
-----+------
2016 | 1
2019 | 1
2020 | 1
2021 | 1
2022 | 1
2023 | 1
```

## HAVING filters groups

`WHERE` filters rows before grouping. `HAVING` filters the groups afterwards, so it can use aggregates:

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

SELECT dept, round(avg(salary)) AS avg_salary
FROM employees
GROUP BY dept
HAVING count(*) >= 2
ORDER BY avg_salary DESC;
```

```output
dept        | avg_salary
------------+-----------
Engineering | 8667
Sales       | 5950
```

## WHERE and HAVING together

```sql run
CREATE TABLE employees (id INTEGER PRIMARY KEY, name TEXT, dept TEXT, salary INTEGER, hired TEXT);
INSERT INTO employees (name, dept, salary, hired) VALUES
  ('Ada', 'Engineering', 9500, '2019-03-01'),
  ('Alan', 'Engineering', 8700, '2021-07-15'),
  ('Grace', 'Research', 9900, '2016-01-10'),
  ('Linus', 'Engineering', 7800, '2023-02-20'),
  ('Barbara', 'Sales', 6100, '2020-11-05'),
  ('Ken', 'Sales', 5800, '2022-06-30');

-- departments with more than one person hired since 2020
SELECT dept, count(*) AS recent_hires
FROM employees
WHERE hired >= '2020-01-01'
GROUP BY dept
HAVING count(*) > 1;
```

```output
dept        | recent_hires
------------+-------------
Engineering | 2
Sales       | 2
```

```quiz
? What does GROUP BY dept produce?
* One result row per department
- One row per employee, sorted by dept
- Only the first department

? Which clause can filter on count(*)?
- WHERE
* HAVING
- ORDER BY only

? What is wrong with `SELECT dept, name, count(*) FROM employees GROUP BY dept`?
* name is neither grouped nor aggregated
- count(*) needs a column name
- GROUP BY must come before FROM
```

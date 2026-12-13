# UNION, INTERSECT, EXCEPT

Set operations combine the results of two queries that return the same number of columns with compatible types.

```sql run
CREATE TABLE course_a (student TEXT);
CREATE TABLE course_b (student TEXT);
INSERT INTO course_a VALUES ('Ada'), ('Alan'), ('Grace');
INSERT INTO course_b VALUES ('Grace'), ('Linus'), ('Ada');

SELECT student FROM course_a
UNION
SELECT student FROM course_b
ORDER BY student;
```

```output
student
-------
Ada
Alan
Grace
Linus
```

![UNION, INTERSECT and EXCEPT of two result sets](images/set-ops.svg)

## UNION and UNION ALL

`UNION` removes duplicates; `UNION ALL` keeps every row and is faster, because there is nothing to compare:

```sql run
CREATE TABLE course_a (student TEXT);
CREATE TABLE course_b (student TEXT);
INSERT INTO course_a VALUES ('Ada'), ('Alan'), ('Grace');
INSERT INTO course_b VALUES ('Grace'), ('Linus'), ('Ada');

SELECT count(*) AS union_rows FROM (SELECT student FROM course_a UNION SELECT student FROM course_b);
SELECT count(*) AS union_all_rows FROM (SELECT student FROM course_a UNION ALL SELECT student FROM course_b);
```

```output
union_rows
----------
4
union_all_rows
--------------
6
```

## INTERSECT and EXCEPT

`INTERSECT` keeps rows that appear in both results; `EXCEPT` keeps rows from the first that are not in the second (Oracle calls it `MINUS`):

```sql run
CREATE TABLE course_a (student TEXT);
CREATE TABLE course_b (student TEXT);
INSERT INTO course_a VALUES ('Ada'), ('Alan'), ('Grace');
INSERT INTO course_b VALUES ('Grace'), ('Linus'), ('Ada');

SELECT student AS in_both FROM course_a INTERSECT SELECT student FROM course_b ORDER BY 1;
SELECT student AS only_a FROM course_a EXCEPT SELECT student FROM course_b;
```

```output
in_both
-------
Ada
Grace
only_a
------
Alan
```

## Combining different tables

The column names come from the first query. A constant column can say where each row came from:

```sql run
CREATE TABLE staff (name TEXT, email TEXT);
CREATE TABLE suppliers (company TEXT, contact_email TEXT);
INSERT INTO staff VALUES ('Ada', 'ada@shop.test');
INSERT INTO suppliers VALUES ('TeaCo', 'sales@teaco.test');

SELECT name, email, 'staff' AS kind FROM staff
UNION ALL
SELECT company, contact_email, 'supplier' FROM suppliers;
```

```output
name  | email            | kind
------+------------------+---------
Ada   | ada@shop.test    | staff
TeaCo | sales@teaco.test | supplier
```

```quiz
? What is the difference between UNION and UNION ALL?
* UNION removes duplicate rows; UNION ALL keeps them
- UNION ALL removes duplicates
- UNION only works on two tables

? Which operation returns rows found in both queries?
- UNION
* INTERSECT
- EXCEPT

? Where do the column names of a UNION come from?
* The first query
- The last query
- They must be given with AS in both
```

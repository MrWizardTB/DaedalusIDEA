# NULL

`NULL` means *no value*: unknown, missing or not applicable. It is not zero and not an empty string, and it behaves differently from every other value.

```sql run
CREATE TABLE contacts (name TEXT, phone TEXT, age INTEGER);
INSERT INTO contacts VALUES
  ('Ada', '555-0101', 36),
  ('Alan', NULL, 41),
  ('Grace', '', NULL);

SELECT name, phone, age FROM contacts;
```

```output
name  | phone    | age
------+----------+-----
Ada   | 555-0101 | 36
Alan  | NULL     | 41
Grace |          | NULL
```

Grace's phone is an empty string, which *is* a value. Alan's phone is `NULL`: nobody knows it.

## Comparisons with NULL are unknown

Any comparison with `NULL` (even `NULL = NULL`) is neither true nor false but *unknown*, and `WHERE` only keeps rows where the condition is true. Use `IS NULL` and `IS NOT NULL` instead:

```sql run
CREATE TABLE contacts (name TEXT, phone TEXT);
INSERT INTO contacts VALUES ('Ada', '555-0101'), ('Alan', NULL), ('Grace', '');

SELECT count(*) AS with_equals FROM contacts WHERE phone = NULL;
SELECT name AS no_phone FROM contacts WHERE phone IS NULL;
SELECT name AS has_phone FROM contacts WHERE phone IS NOT NULL;
```

```output
with_equals
-----------
0
no_phone
--------
Alan
has_phone
---------
Ada
Grace
```

## NULL spreads through expressions

Arithmetic or text joined with `NULL` gives `NULL`:

```sql run
SELECT 5 + NULL AS sum, 'a' || NULL AS joined, NULL > 1 AS compare;
```

```output
sum  | joined | compare
-----+--------+--------
NULL | NULL   | NULL
```

## COALESCE

`COALESCE(a, b, …)` returns the first argument that is not `NULL`. It is the usual way to supply a default:

```sql run
CREATE TABLE contacts (name TEXT, phone TEXT, nickname TEXT);
INSERT INTO contacts VALUES ('Ada', '555-0101', NULL), ('Alan', NULL, 'Turing');

SELECT name,
       COALESCE(phone, 'unknown') AS phone,
       COALESCE(nickname, name) AS called
FROM contacts;
```

```output
name | phone    | called
-----+----------+-------
Ada  | 555-0101 | Ada
Alan | unknown  | Turing
```

## NULL and aggregates

Aggregate functions skip `NULL`s: `count(column)` counts only rows with a value, while `count(*)` counts all rows. `avg` divides by the number of non-NULL values. The next chapter covers aggregates.

```quiz
? What is the result of `NULL = NULL`?
- true
- false
* NULL (unknown)

? How do you find rows where phone has no value?
- WHERE phone = NULL
* WHERE phone IS NULL
- WHERE phone = ''

? What does COALESCE(NULL, NULL, 'x') return?
* 'x'
- NULL
- An error
```

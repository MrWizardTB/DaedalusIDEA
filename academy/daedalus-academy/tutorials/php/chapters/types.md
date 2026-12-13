# Types and Operators

PHP has these basic types: `int`, `float`, `string`, `bool`, `array`, `object`, `null`, and a few special ones.

```php run
<?php
var_dump(10, 3.5, "text", true, null);
echo gettype(1.0), " ", get_debug_type(42), "\n";
```

```output
int(10)
float(3.5)
string(4) "text"
bool(true)
NULL
double int
```

## Arithmetic

```php run
<?php
echo 17 + 5, " ", 17 - 5, " ", 17 * 5, "\n";
echo 17 / 5, "\n";          // / always gives a float when it does not divide evenly
echo intdiv(17, 5), "\n";   // integer division
echo 17 % 5, "\n";
echo 2 ** 10, "\n";         // power
```

```output
22 12 85
3.4
3
2
1024
```

## Comparison: == vs ===

`==` compares after converting types; `===` also requires the **same type**. Use `===` unless you have a reason not to:

```php run
<?php
var_dump(1 == "1");      // true: "1" is converted
var_dump(1 === "1");     // false: int vs string
var_dump(0 == "");       // false in PHP 8
var_dump(null == false); // true
var_dump(null === false);
```

```output
bool(true)
bool(false)
bool(false)
bool(true)
bool(false)
```

![== converts first; === needs the same type and value](images/equality.svg)

## The spaceship and null operators

```php run
<?php
echo 3 <=> 5, " ", 5 <=> 5, " ", 7 <=> 5, "\n";   // -1, 0, 1

$user = ['name' => 'Ada'];
echo $user['nickname'] ?? 'no nickname', "\n";     // ?? : default when missing or null

$config = null;
$config ??= ['debug' => false];                    // assign if null
var_dump($config['debug']);
```

```output
-1 0 1
no nickname
bool(false)
```

## Type conversion

```php run
<?php
var_dump((int) "42abc");
var_dump((float) "3.14");
var_dump((bool) "0");    // "0" and "" are false; other strings are true
var_dump((string) 99);
var_dump(intval("0x1A", 16));
```

```output
int(42)
float(3.14)
bool(false)
string(2) "99"
int(26)
```

Values that count as `false`: `false`, `0`, `0.0`, `""`, `"0"`, `[]` and `null`. Everything else is `true`.

```quiz
? What does 1 === "1" give?
- true
* false
- An error

? What does `$a ?? 'x'` return when $a is null?
* 'x'
- null
- An error

? What is 7 / 2 in PHP?
- 3
* 3.5
- 4
```

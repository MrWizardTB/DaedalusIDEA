# Functions

```php run
<?php
declare(strict_types=1);

function area(float $width, float $height = 1.0): float
{
    return $width * $height;
}

echo area(3, 4), "\n";
echo area(5), "\n";
echo area(height: 2, width: 10), "\n";   // named arguments
```

```output
12
5
20
```

Parameter and return **types** are optional in PHP but strongly recommended. With `strict_types`, passing the wrong type is an error instead of a silent conversion.

## Nullable and union types

```php run
<?php
declare(strict_types=1);

function findUser(int $id): ?string        // ?string: a string or null
{
    return $id === 1 ? "Ada" : null;
}

function describe(int|float|string $value): string
{
    return get_debug_type($value) . ": " . $value;
}

echo findUser(1) ?? "nobody", "\n";
echo findUser(2) ?? "nobody", "\n";
echo describe(42), " / ", describe(2.5), " / ", describe("hi"), "\n";
```

```output
Ada
nobody
int: 42 / float: 2.5 / string: hi
```

## Variadics and spreading

```php run
<?php
function total(int ...$prices): int
{
    return array_sum($prices);
}

echo total(), " ", total(1, 2, 3), "\n";
$cart = [10, 20, 30];
echo total(...$cart), "\n";
```

```output
0 6
60
```

## By value and by reference

Arguments are passed by value. Put `&` before a parameter to let the function change the caller's variable:

```php run
<?php
function addOne(array $list): array { $list[] = 1; return $list; }
function addTwo(array &$list): void { $list[] = 2; }

$a = [];
addOne($a);
addTwo($a);
print_r($a);
```

```output
Array
(
    [0] => 2
)
```

## Closures and arrow functions

Anonymous functions can be stored and passed around. `function () use ($x)` captures variables explicitly; arrow functions `fn() =>` capture automatically, by value:

```php run
<?php
$rate = 0.2;
$withTax = function (float $price) use ($rate): float {
    return $price * (1 + $rate);
};
$double = fn($n) => $n * 2;

echo $withTax(10), " ", $double(21), "\n";

function makeCounter(): callable
{
    $count = 0;
    return function () use (&$count) {
        return ++$count;
    };
}
$next = makeCounter();
$next();
$next();
echo $next(), "\n";
```

```output
12 42
3
```

## Static variables

A `static` variable inside a function keeps its value between calls:

```php run
<?php
function nextId(): int
{
    static $id = 100;
    return $id++;
}
echo nextId(), " ", nextId(), " ", nextId(), "\n";
```

```output
100 101 102
```

```quiz
? What does `?string` mean as a type?
* A string or null
- An optional parameter
- Any type

? What does `use (&$count)` do in a closure?
- Copies $count
* Captures $count by reference, so changes stay
- Declares $count as global

? How do arrow functions capture outer variables?
* Automatically, by value
- By reference
- They cannot use outer variables
```

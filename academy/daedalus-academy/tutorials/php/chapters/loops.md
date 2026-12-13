# Loops

## for, while, do-while

```php run
<?php
for ($i = 1; $i <= 5; $i++) {
    echo $i * $i, " ";
}
echo "\n";

$n = 1;
while ($n < 100) {
    $n *= 3;
}
echo $n, "\n";

$k = 10;
do {
    echo "runs once\n";
} while ($k < 5);
```

```output
1 4 9 16 25 
243
runs once
```

## foreach

`foreach` is the loop you will use most. It walks arrays, with or without keys:

```php run
<?php
$fruits = ["apple", "pear", "plum"];
foreach ($fruits as $fruit) {
    echo $fruit, "\n";
}

$prices = ["tea" => 2.5, "coffee" => 3.0];
foreach ($prices as $item => $price) {
    printf("%s costs %.2f\n", $item, $price);
}
```

```output
apple
pear
plum
tea costs 2.50
coffee costs 3.00
```

## Changing elements

`foreach` works on a copy of each value. Add `&` to change the array itself, and `unset` the reference afterwards:

```php run
<?php
$scores = [70, 80, 90];
foreach ($scores as &$s) {
    $s += 5;
}
unset($s);   // break the reference
print_r($scores);
```

```output
Array
(
    [0] => 75
    [1] => 85
    [2] => 95
)
```

## break and continue

```php run
<?php
foreach (range(1, 10) as $i) {
    if ($i % 2 === 0) continue;
    if ($i > 7) break;
    echo $i, " ";
}
echo "\n";
```

```output
1 3 5 7 
```

`range(1, 10)` creates an array of the numbers 1 to 10. `break 2` leaves two nested loops at once.

```quiz
? Which loop is made for walking an array?
- for
* foreach
- do-while

? How do you change array elements inside foreach?
* Loop by reference with &$value
- Assign to $value normally
- It is not possible

? What does range(1, 3) return?
- "1-3"
* [1, 2, 3]
- 3
```

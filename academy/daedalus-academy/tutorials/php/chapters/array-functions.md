# Array Functions

PHP has well over a hundred array functions. These are the ones you will use every week.

## Adding, removing, slicing

```php run
<?php
$queue = ["b", "c"];
array_unshift($queue, "a");   // add at the front
array_push($queue, "d");      // add at the end
$first = array_shift($queue); // remove from the front
$last = array_pop($queue);    // remove from the end
echo "$first $last ", implode(",", $queue), "\n";
echo implode(",", array_slice([10, 20, 30, 40], 1, 2)), "\n";
echo implode(",", array_merge([1, 2], [3])), "\n";
```

```output
a d b,c
20,30
1,2,3
```

## Sorting

```php run
<?php
$nums = [5, 3, 9, 1];
sort($nums);                   // values, ascending (keys reset)
echo implode(",", $nums), "\n";
rsort($nums);
echo implode(",", $nums), "\n";

$ages = ["Grace" => 85, "Zoe" => 20, "Ada" => 36, "Alan" => 41];
asort($ages);                  // by value, keeps keys
echo implode(",", array_keys($ages)), "\n";
ksort($ages);                  // by key
echo implode(",", array_keys($ages)), "\n";

$words = ["pear", "fig", "banana"];
usort($words, fn($a, $b) => strlen($a) <=> strlen($b));   // your own rule
echo implode(",", $words), "\n";
```

```output
1,3,5,9
9,5,3,1
Zoe,Ada,Alan,Grace
Ada,Alan,Grace,Zoe
fig,pear,banana
```

Sorting functions change the array in place and return `true`.

## map, filter, reduce

```php run
<?php
$nums = [1, 2, 3, 4, 5, 6];
$squares = array_map(fn($n) => $n * $n, $nums);
$evens = array_filter($nums, fn($n) => $n % 2 === 0);
$sum = array_reduce($nums, fn($carry, $n) => $carry + $n, 0);

echo implode(",", $squares), "\n";
echo implode(",", $evens), "\n";
print_r(array_values($evens));   // array_filter keeps the original keys
echo $sum, "\n";
```

```output
1,4,9,16,25,36
2,4,6
Array
(
    [0] => 2
    [1] => 4
    [2] => 6
)
21
```

![array_map, array_filter and array_reduce](images/map-filter-reduce.svg)

## Keys, values, columns

```php run
<?php
$products = [
    ["id" => 1, "name" => "tea", "price" => 2.5],
    ["id" => 2, "name" => "jam", "price" => 4.0],
    ["id" => 3, "name" => "honey", "price" => 6.0],
];
echo implode(",", array_column($products, "name")), "\n";
$byId = array_column($products, "name", "id");
echo $byId[3], "\n";
echo array_sum(array_column($products, "price")), "\n";
print_r(array_count_values(["a", "b", "a", "c", "a"]));
echo implode(",", array_unique([3, 1, 3, 2, 1])), "\n";
```

```output
tea,jam,honey
honey
12.5
Array
(
    [a] => 3
    [b] => 1
    [c] => 1
)
3,1,2
```

```quiz
? Which function keeps the keys when sorting by value?
- sort
* asort
- ksort

? Why might you call array_values() after array_filter()?
* array_filter keeps the original keys, which leaves gaps
- array_filter returns a string
- To sort the result

? What does array_column($rows, "name") return?
- The first row
* An array of the "name" values from every row
- The number of rows
```

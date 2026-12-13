# Arrays

A PHP array is an **ordered map**: every value has a key. With automatic integer keys it works like a list; with string keys it works like a dictionary.

```php run
<?php
$colors = ["red", "green", "blue"];      // keys 0, 1, 2
$colors[] = "yellow";                    // append
echo $colors[1], " ", count($colors), "\n";

$person = [
    "name" => "Ada",
    "born" => 1815,
];
$person["field"] = "mathematics";
echo $person["name"], " (", $person["born"], ")\n";
print_r($person);
```

```output
green 4
Ada (1815)
Array
(
    [name] => Ada
    [born] => 1815
    [field] => mathematics
)
```

![One array type: a list uses 0, 1, 2… keys; a map uses names](images/arrays.svg)

## Checking keys

```php run
<?php
$stock = ["tea" => 4, "jam" => 0, "honey" => null];
var_dump(isset($stock["jam"]));          // true: exists and not null
var_dump(isset($stock["honey"]));        // false: null counts as not set
var_dump(array_key_exists("honey", $stock));
var_dump(in_array(4, $stock, true));     // search values (strict)
```

```output
bool(true)
bool(false)
bool(true)
bool(true)
```

## Nested arrays

```php run
<?php
$users = [
    ["name" => "Ada", "langs" => ["Analytical Engine"]],
    ["name" => "Grace", "langs" => ["COBOL", "FLOW-MATIC"]],
];
echo $users[1]["langs"][0], "\n";
foreach ($users as $u) {
    echo $u["name"], ": ", count($u["langs"]), " language(s)\n";
}
```

```output
COBOL
Ada: 1 language(s)
Grace: 2 language(s)
```

## Destructuring

```php run
<?php
[$a, $b] = [1, 2];
[$a, $b] = [$b, $a];               // swap
echo "$a $b\n";

["name" => $name, "born" => $year] = ["name" => "Alan", "born" => 1912];
echo "$name was born in $year\n";

$more = [...[1, 2], ...[3, 4]];    // spread
echo implode(",", $more), "\n";
```

```output
2 1
Alan was born in 1912
1,2,3,4
```

## Arrays are copied

Assigning an array copies it (PHP copies lazily, only when one side changes). Objects, in contrast, are shared:

```php run
<?php
$a = [1, 2, 3];
$b = $a;
$b[] = 4;
echo count($a), " ", count($b), "\n";
```

```output
3 4
```

```quiz
? What does `$list[] = "x";` do?
* Appends "x" with the next integer key
- Replaces the whole array
- Inserts at the front

? Why can isset() return false for a key that exists?
- isset only works on lists
* isset returns false when the value is null
- isset is case-insensitive

? `$b = $a; $b[] = 4;` — does $a change?
- Yes
* No, arrays are copied on assignment
- Only if $a was a list
```

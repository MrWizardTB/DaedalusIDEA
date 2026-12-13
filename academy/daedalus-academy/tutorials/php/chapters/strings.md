# Strings

```php run
<?php
$s = "Labyrinth";
echo strlen($s), "\n";
echo strtoupper($s), " ", strtolower($s), "\n";
echo substr($s, 0, 4), "\n";
echo strpos($s, "rinth"), "\n";
echo str_replace("y", "i", $s), "\n";
echo ucfirst("maze"), " ", strrev("maze"), "\n";
echo str_contains($s, "byr") ? "contains byr\n" : "no\n";
echo str_starts_with($s, "Lab") ? "starts with Lab\n" : "no\n";
```

```output
9
LABYRINTH labyrinth
Laby
4
Labirinth
Maze ezam
contains byr
starts with Lab
```

## Joining and interpolation

`.` joins strings. Inside double quotes, use braces for anything more than a simple variable:

```php run
<?php
$first = "Ada";
$user = ['city' => 'London'];
echo $first . " " . "Lovelace" . "\n";
echo "Lives in {$user['city']}\n";

$items = 3;
$label = "item";
echo "You have {$items} {$label}s\n";
```

```output
Ada Lovelace
Lives in London
You have 3 items
```

## Formatting

```php run
<?php
printf("%-8s|%6.2f\n", "tea", 2.5);
$line = sprintf("%05d", 42);
echo $line, "\n";
echo number_format(1234567.891, 2), "\n";
echo str_pad("7", 3, "0", STR_PAD_LEFT), "\n";
```

```output
tea     |  2.50
00042
1,234,567.89
007
```

## Splitting and joining

```php run
<?php
$csv = "red,green,blue";
$parts = explode(",", $csv);
echo count($parts), " parts, second: ", $parts[1], "\n";
echo implode(" | ", $parts), "\n";
echo trim("   padded   "), "!\n";
print_r(str_split("abcdef", 2));
```

```output
3 parts, second: green
red | green | blue
padded!
Array
(
    [0] => ab
    [1] => cd
    [2] => ef
)
```

## Multibyte text

`strlen` counts **bytes**. For text with accents, emoji or non-Latin scripts, use the `mb_` functions, which count characters:

```php run
<?php
$word = "héllo";
echo strlen($word), " bytes, ", mb_strlen($word), " characters\n";
echo mb_strtoupper($word), "\n";
echo mb_substr("日本語テキスト", 0, 3), "\n";
```

```output
6 bytes, 5 characters
HÉLLO
日本語
```

## Heredoc

Heredoc writes multi-line strings with interpolation; nowdoc (with quotes around the label) does not interpolate:

```php run
<?php
$name = "Grace";
$html = <<<HTML
    <p>Hello, $name!</p>
    <p>Welcome back.</p>
    HTML;
echo $html, "\n";
```

```output
<p>Hello, Grace!</p>
<p>Welcome back.</p>
```

```quiz
? Which operator joins two strings in PHP?
- +
* .
- &

? Why use mb_strlen instead of strlen for "héllo"?
* strlen counts bytes, mb_strlen counts characters
- mb_strlen is faster
- strlen does not work on strings with h

? What does explode(",", "a,b,c") return?
- "a b c"
* An array ["a", "b", "c"]
- 3
```

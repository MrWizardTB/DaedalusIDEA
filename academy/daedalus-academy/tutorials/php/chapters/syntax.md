# Syntax and Variables

```php run
<?php
// a line comment
# also a line comment
/* a block
   comment */

$name = "Ada";         // variables start with $
$age = 36;
$height = 1.65;
$isMember = true;

echo $name, " is ", $age, "\n";
print "print works too\n";
echo "In a double-quoted string: $name is $age\n";
echo 'In single quotes: $name stays as written\n', "\n";
```

```output
Ada is 36
print works too
In a double-quoted string: Ada is 36
In single quotes: $name stays as written\n
```

- Statements end with `;`.
- Variable names start with `$` and are case-sensitive: `$age` and `$Age` differ.
- Double-quoted strings replace variables inside them; single-quoted strings do not, and do not handle `\n` either.

## Dynamic typing

A variable takes the type of the value you put in it, and can hold a different type later. `var_dump` shows the type and value, which is very useful while debugging:

```php run
<?php
$x = 42;
var_dump($x);
$x = "forty-two";
var_dump($x);
$x = [1, 2, 3];
var_dump(count($x));
$x = null;
var_dump($x);
```

```output
int(42)
string(9) "forty-two"
int(3)
NULL
```

## Constants

```php run
<?php
const TAX_RATE = 0.2;
define('SITE_NAME', 'Daedalus Shop');

echo SITE_NAME, ": tax is ", TAX_RATE * 100, "%\n";
echo "PHP version major: ", PHP_MAJOR_VERSION >= 8 ? "8 or newer" : "older", "\n";
```

```output
Daedalus Shop: tax is 20%
PHP version major: 8 or newer
```

Constants have no `$` and cannot be changed. `PHP_EOL` (the platform's newline), `PHP_INT_MAX` and `PHP_VERSION` are built in.

## Mixing PHP and HTML

In a web page, PHP can be dropped into HTML. `<?= … ?>` is short for `<?php echo … ?>`:

```php
<ul>
<?php foreach ($items as $item): ?>
    <li><?= htmlspecialchars($item) ?></li>
<?php endforeach; ?>
</ul>
```

The colon-and-`endforeach` form reads better inside templates than braces.

```quiz
? What does `echo "Hi $name";` print when $name is "Ada"?
* Hi Ada
- Hi $name
- An error

? What does `echo 'Hi $name';` print?
- Hi Ada
* Hi $name
- Nothing

? Which function shows a value together with its type?
- echo
- print
* var_dump
```

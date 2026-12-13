# Files and JSON

## Reading and writing whole files

```php run
<?php
$file = sys_get_temp_dir() . "/academy-notes.txt";

file_put_contents($file, "first line\nsecond line\n");
file_put_contents($file, "third line\n", FILE_APPEND);

echo file_get_contents($file);
$lines = file($file, FILE_IGNORE_NEW_LINES);
echo count($lines), " lines, last: ", end($lines), "\n";

unlink($file);
var_dump(file_exists($file));
```

```output
first line
second line
third line
3 lines, last: third line
bool(false)
```

## Line by line

For large files, read one line at a time with a file handle:

```php run
<?php
$file = sys_get_temp_dir() . "/academy-data.csv";
file_put_contents($file, "name,qty\ntea,4\njam,2\nhoney,7\n");

$handle = fopen($file, "r");
$header = fgetcsv($handle);
$total = 0;
while (($row = fgetcsv($handle)) !== false) {
    $item = array_combine($header, $row);
    $total += (int) $item["qty"];
}
fclose($handle);
unlink($file);
echo "total quantity: $total\n";
```

```output
total quantity: 13
```

## JSON

`json_encode` turns arrays and objects into JSON; `json_decode` turns JSON back into PHP values. Pass `true` to get associative arrays instead of objects:

```php run
<?php
$order = [
    "id" => 1042,
    "items" => [["name" => "tea", "qty" => 2], ["name" => "jam", "qty" => 1]],
    "paid" => true,
];
echo json_encode($order), "\n";
echo json_encode(["path" => "a/b", "text" => "héllo"], JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE), "\n";

$data = json_decode('{"user":{"name":"Grace","langs":["COBOL"]}}', true);
echo $data["user"]["name"], " knows ", $data["user"]["langs"][0], "\n";
```

```output
{"id":1042,"items":[{"name":"tea","qty":2},{"name":"jam","qty":1}],"paid":true}
{"path":"a/b","text":"héllo"}
Grace knows COBOL
```

## Pretty JSON and objects

```php run
<?php
class Book implements JsonSerializable
{
    public function __construct(private string $title, private int $year) {}

    public function jsonSerialize(): array
    {
        return ["title" => $this->title, "year" => $this->year];
    }
}

echo json_encode([new Book("Dune", 1965)], JSON_PRETTY_PRINT), "\n";
```

```output
[
    {
        "title": "Dune",
        "year": 1965
    }
]
```

## Paths and safety

Build paths with `__DIR__` (the folder of the current file) rather than relative paths, which depend on where PHP was started. Never open a file whose name comes straight from user input: a name like `../../etc/passwd` can escape your folder. Check it with `basename()` or against a list of allowed files.

```quiz
? Which function writes a whole string to a file in one call?
* file_put_contents
- fwrite_all
- write_file

? What does json_decode($json, true) return for a JSON object?
- A stdClass object
* An associative array
- A string

? Why build paths with __DIR__?
* Relative paths depend on the folder PHP was started from
- __DIR__ is faster
- It encrypts the path
```

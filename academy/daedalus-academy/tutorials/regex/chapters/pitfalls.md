# Pitfalls and Performance

## Catastrophic backtracking

When a match fails, the engine backtracks and tries other ways to split the text between quantifiers. Nested quantifiers like `(a+)+` can create an exponential number of ways, and a short input can take minutes:

```python run
import re
import time

bad = re.compile(r"^(a+)+$")
good = re.compile(r"^a+$")
for n in [16, 18, 20]:
    text = "a" * n + "!"
    t0 = time.perf_counter(); bad.match(text); slow = time.perf_counter() - t0
    t0 = time.perf_counter(); good.match(text); fast = time.perf_counter() - t0
    print(n, "nested is slower" if slow > fast * 10 else "similar")
```

```output
16 nested is slower
18 nested is slower
20 nested is slower
```

Each extra character roughly doubles the time of the nested pattern. On a web server, this is a denial-of-service bug (*ReDoS*).

![Nested quantifiers try every way to split the text](images/backtracking.svg)

Avoid it by:

- never nesting quantifiers over the same characters (`(a+)+`, `(\w*)*`, `(.*,)*`);
- making alternatives mutually exclusive (`(a|a)*` is as bad);
- using specific classes (`[^"]*`) instead of `.*` where possible;
- setting time limits on untrusted input, or using an engine without backtracking (Go's `regexp`, Rust's `regex`).

## Matching too much

`.*` is greedy and crosses everything except newlines:

```python run
import re

s = 'name="Ada" role="admin"'
print(re.findall(r'"(.*)"', s))
print(re.findall(r'"([^"]*)"', s))
```

```output
['Ada" role="admin']
['Ada', 'admin']
```

## Do not parse HTML or JSON with regex

Nested structures (HTML elements, JSON objects, balanced brackets) cannot be described by a regular expression in general. Use a parser (`html.parser`, `json`), and keep regex for flat text: lines, tokens, simple fields.

```python run
import json
import re

data = '{"user": {"name": "Ada", "tags": ["x", "y"]}, "name": "outer"}'
print(re.findall(r'"name": "([^"]*)"', data))   # which name is which?
print(json.loads(data)["user"]["name"])          # unambiguous
```

```output
['Ada', 'outer']
Ada
```

## Readability

- Use named groups and `re.VERBOSE` for anything longer than one line.
- Write tests with matching **and** non-matching examples.
- If a regex needs a paragraph to explain, a few lines of ordinary code may be better.

```quiz
? What makes ^(a+)+$ dangerous?
* Nested quantifiers cause exponential backtracking on failure
- It matches too little
- The $ anchor is slow

? Why is "([^"]*)" safer than "(.*)"?
* It cannot run past the closing quote
- It is shorter
- It ignores case

? What should you use to read JSON?
* A JSON parser
- A regex with lookahead
- re.split
```

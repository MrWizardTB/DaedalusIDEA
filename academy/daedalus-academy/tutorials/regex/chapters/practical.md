# Practical Patterns

Real-world patterns balance precision against readability. A pattern that accepts every valid input and rejects every invalid one is often enormous; a good pattern catches the mistakes that actually happen.

## Parsing a log

```python run
import re
from collections import Counter

log = """\
192.168.1.10 - - [13/Dec/2026:09:14:02] "GET /index.html HTTP/1.1" 200 5120
10.0.0.7 - - [13/Dec/2026:09:14:05] "POST /api/login HTTP/1.1" 401 88
192.168.1.10 - - [13/Dec/2026:09:15:41] "GET /missing HTTP/1.1" 404 312
10.0.0.7 - - [13/Dec/2026:09:16:00] "POST /api/login HTTP/1.1" 200 140"""

LINE = re.compile(r'(?P<ip>\S+) .*?\[(?P<time>[^\]]+)\] "(?P<method>\w+) (?P<path>\S+) [^"]*" (?P<status>\d{3}) (?P<size>\d+)')
rows = [m.groupdict() for m in LINE.finditer(log)]
print(Counter(r["status"] for r in rows))
print([r["path"] for r in rows if r["status"].startswith("4")])
print(sum(int(r["size"]) for r in rows), "bytes")
```

```output
Counter({'200': 2, '401': 1, '404': 1})
['/api/login', '/missing']
5660 bytes
```

## Dates and times

```python run
import re

ISO = re.compile(r"\b(\d{4})-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])\b")
for s in ["2026-12-13", "2026-13-01", "2026-02-30", "on 1999-01-05!"]:
    m = ISO.search(s)
    print(f"{s:15}", m.group() if m else "no")
```

```output
2026-12-13      2026-12-13
2026-13-01      no
2026-02-30      2026-02-30
on 1999-01-05!  1999-01-05
```

`2026-02-30` passes: the regex checks the *shape*, not the calendar. Check real validity in code (`datetime.date.fromisoformat`), and use the regex only to find candidates.

## Email addresses

The full email standard is too complex for a sensible regex. A practical check:

```python run
import re

EMAIL = re.compile(r"^[\w.+-]+@[\w-]+(?:\.[\w-]+)+$")
for s in ["ada@example.com", "a.b+tag@mail.co.uk", "no-at-sign.com", "two@@example.com", "x@localhost"]:
    print(f"{s:22}", "ok" if EMAIL.match(s) else "rejected")
```

```output
ada@example.com        ok
a.b+tag@mail.co.uk     ok
no-at-sign.com         rejected
two@@example.com       rejected
x@localhost            rejected
```

The only real test of an email address is sending a message to it.

## Cleaning text

```python run
import re

messy = "  Hello,,   world!!  This   is\ta   test...  "
clean = re.sub(r"\s+", " ", messy).strip()
clean = re.sub(r"([,!.])\1+", r"\1", clean)
print(repr(clean))

slug = re.sub(r"[^a-z0-9]+", "-", "Regex: A Practical Guide (2026)!".lower()).strip("-")
print(slug)
```

```output
'Hello, world! This is a test.'
regex-a-practical-guide-2026
```

![A log line split into named groups](images/log.svg)

```quiz
? Why does the date pattern accept 2026-02-30?
* A regex checks the shape of text, not calendar rules
- The pattern has a bug in the month part
- February has 30 days in 2026

? What is the most reliable way to check an email address?
- A complete regex from the standard
* Send a message to it
- Check that it contains @

? What does [^a-z0-9]+ match in the slug example?
* Runs of characters that are not lowercase letters or digits
- Only spaces
- Every letter
```

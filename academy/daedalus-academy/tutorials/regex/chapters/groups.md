# Groups and Captures

Parentheses group part of a pattern **and capture** the text it matched, so you can extract pieces:

```python run
import re

m = re.search(r"(\d{4})-(\d{2})-(\d{2})", "Released on 2026-12-13.")
print(m.group(0))          # the whole match
print(m.group(1), m.group(2), m.group(3))
print(m.groups())
print(m.start(), m.end())
```

```output
2026-12-13
2026 12 13
('2026', '12', '13')
12 22
```

![Each pair of parentheses captures one part of the match](images/groups.svg)

Groups are numbered by their opening parenthesis, from left to right.

## Named groups

`(?P<name>...)` gives a group a name, which keeps longer patterns readable:

```python run
import re

line = "2026-12-13 09:14:02 ERROR disk full on /dev/sda1"
pattern = r"(?P<date>\S+) (?P<time>\S+) (?P<level>[A-Z]+) (?P<msg>.*)"
m = re.match(pattern, line)
print(m["level"], "|", m["msg"])
print(m.groupdict())
```

```output
ERROR | disk full on /dev/sda1
{'date': '2026-12-13', 'time': '09:14:02', 'level': 'ERROR', 'msg': 'disk full on /dev/sda1'}
```

JavaScript, Java and .NET write named groups as `(?<name>...)`; Python uses `(?P<name>...)`.

## findall with groups

With groups, `findall` returns the groups instead of the whole match: one string for one group, a tuple for several.

```python run
import re

text = "alice=31, bob=27, carol=45"
print(re.findall(r"(\w+)=(\d+)", text))
print(dict(re.findall(r"(\w+)=(\d+)", text)))
print(re.findall(r"\w+=(\d+)", text))
```

```output
[('alice', '31'), ('bob', '27'), ('carol', '45')]
{'alice': '31', 'bob': '27', 'carol': '45'}
['31', '27', '45']
```

## Non-capturing groups

When you need parentheses only for grouping, use `(?:...)`. It keeps the group numbers simple:

```python run
import re

print(re.findall(r"(?:Mr|Ms|Dr)\.? (\w+)", "Dr. Lee met Ms Park and Mr. Diaz"))
```

```output
['Lee', 'Park', 'Diaz']
```

```quiz
? What does m.group(0) return?
* The whole match
- The first group
- The number of groups

? How do you name a group in Python?
* (?P<name>...)
- (name:...)
- {name}...

? Why use (?:...) instead of (...)?
* To group without capturing
- To make the group optional
- To make it lazy
```

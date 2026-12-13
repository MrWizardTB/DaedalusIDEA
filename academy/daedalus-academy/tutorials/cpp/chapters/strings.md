# std::string

`std::string` is a growable, owning string. It manages its own memory, knows its length and copies like a normal value.

```cpp run
#include <iostream>
#include <string>

int main() {
    std::string s = "Labyrinth";
    std::cout << s.size() << ' ' << s[0] << ' ' << s.back() << '\n';
    std::cout << s.substr(0, 4) << '\n';
    std::cout << s.find("rinth") << '\n';

    s += " Tile";
    s.replace(0, 9, "Maze");
    std::cout << s << '\n';

    std::string copy = s;   // a real copy
    copy[0] = 'm';
    std::cout << s << " / " << copy << '\n';
}
```

```output
9 L h
Laby
4
Maze Tile
Maze Tile / maze Tile
```

## Comparing

`==`, `<` and the other operators compare the text (unlike C, where `==` compares addresses):

```cpp run
#include <iostream>
#include <string>

int main() {
    std::string a = "apple", b = "apricot";
    std::cout << std::boolalpha;
    std::cout << (a == "apple") << ' ' << (a < b) << '\n';
    std::cout << a.starts_with("app") << ' ' << b.ends_with("cot") << '\n';
}
```

```output
true true
true true
```

`starts_with` and `ends_with` arrived in C++20.

## Not found

`find` returns `std::string::npos` when the text is not there:

```cpp run
#include <iostream>
#include <string>

int main() {
    std::string path = "src/main.cpp";
    if (auto dot = path.rfind('.'); dot != std::string::npos) {
        std::cout << "extension: " << path.substr(dot + 1) << '\n';
    }
    if (path.find("test") == std::string::npos) {
        std::cout << "not a test file\n";
    }
}
```

```output
extension: cpp
not a test file
```

## Numbers and strings

```cpp run
#include <iostream>
#include <string>

int main() {
    int n = std::stoi("42");
    double d = std::stod("2.5");
    std::string s = std::to_string(n * 2) + " and " + std::to_string(7);
    std::cout << n + 1 << ' ' << d * 2 << ' ' << s << '\n';
}
```

```output
43 5 84 and 7
```

## Splitting with a stream

```cpp run
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

int main() {
    std::string line = "red,green,blue";
    std::stringstream ss(line);
    std::vector<std::string> parts;
    for (std::string part; std::getline(ss, part, ',');) {
        parts.push_back(part);
    }
    std::cout << parts.size() << " parts, last: " << parts.back() << '\n';
}
```

```output
3 parts, last: blue
```

## string_view

`std::string_view` is a cheap, read-only view into characters owned by someone else. It is a good parameter type for functions that only read text, because it accepts `std::string`s and string literals without copying.

```quiz
? What does `a == b` compare for two std::strings?
* Their text
- Their addresses
- Their lengths only

? What does find return when the text is missing?
- -1
* std::string::npos
- 0

? `std::string copy = s; copy[0] = 'm';` — what happens to s?
- It changes too
* Nothing: copy is an independent string
- It becomes empty
```

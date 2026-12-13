# Control Flow

C++'s `if`, `switch`, `while`, `do … while` and `for` work as in C. This chapter covers what C++ adds.

## if and switch with an initialiser

Since C++17, `if` and `switch` can declare a variable that lives only inside them:

```cpp run
#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> stock{{"tea", 4}, {"jam", 0}};

    if (auto it = stock.find("tea"); it != stock.end()) {
        std::cout << "tea: " << it->second << '\n';
    }

    int code = 404;
    switch (code) {
    case 200: std::cout << "OK\n"; break;
    case 404: std::cout << "Not Found\n"; break;
    default:  std::cout << "Other\n";
    }
}
```

```output
tea: 4
Not Found
```

## Range-based for

The range-based `for` loop visits every element of a container, array or string:

```cpp run
#include <iostream>
#include <vector>

int main() {
    std::vector<int> scores{90, 72, 85};
    for (int s : scores) {          // a copy of each element
        std::cout << s << ' ';
    }
    std::cout << '\n';

    for (int& s : scores) {         // a reference: changes the vector
        s += 5;
    }
    for (const auto& s : scores) {  // read-only, no copy
        std::cout << s << ' ';
    }
    std::cout << '\n';
}
```

```output
90 72 85 
95 77 90 
```

Use `const auto&` to read elements without copying them, and `auto&` to change them.

## Classic loops

```cpp run
#include <iostream>

int main() {
    for (int i = 1; i <= 3; ++i) {
        for (int j = 1; j <= 3; ++j) {
            std::cout << i * j << (j < 3 ? '\t' : '\n');
        }
    }

    int n = 27, steps = 0;
    while (n != 1) {
        n = (n % 2 == 0) ? n / 2 : 3 * n + 1;
        ++steps;
    }
    std::cout << "steps: " << steps << '\n';
}
```

```output
1	2	3
2	4	6
3	6	9
steps: 111
```

```quiz
? In `for (int& s : scores)`, what does changing s do?
* Changes the element in the vector
- Changes a copy
- Does not compile

? What is the best way to loop over big elements you only read?
- for (auto s : v)
* for (const auto& s : v)
- for (auto* s : v)

? Where can a variable declared in `if (auto it = …; cond)` be used?
- In the whole function
* Only inside that if and its else
- Nowhere
```

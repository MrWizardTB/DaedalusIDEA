# Algorithms and Lambdas

The `<algorithm>` header has dozens of ready-made, well-tested operations: sorting, searching, counting, transforming. Prefer them to hand-written loops; their names say what the code does.

```cpp run
#include <algorithm>
#include <iostream>
#include <numeric>
#include <vector>

int main() {
    std::vector<int> v{5, 3, 9, 1, 7};
    std::sort(v.begin(), v.end());
    for (int x : v) std::cout << x << ' ';
    std::cout << '\n';

    std::cout << *std::max_element(v.begin(), v.end()) << ' '
              << std::accumulate(v.begin(), v.end(), 0) << ' '
              << std::count(v.begin(), v.end(), 7) << '\n';
}
```

```output
1 3 5 7 9 
9 25 1
```

Algorithms work on **iterator ranges**: `begin()` points at the first element and `end()` points *one past* the last.

## Lambdas

A lambda is an unnamed function written inline: `[captures](parameters) { body }`. Algorithms take lambdas to customise what they do:

```cpp run
#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> words{"pear", "fig", "banana", "kiwi"};

    std::sort(words.begin(), words.end(),
              [](const std::string& a, const std::string& b) { return a.size() < b.size(); });
    for (const auto& w : words) std::cout << w << ' ';
    std::cout << '\n';

    std::size_t min_len = 4;
    auto n = std::count_if(words.begin(), words.end(),
                           [min_len](const std::string& w) { return w.size() >= min_len; });
    std::cout << n << " words have at least " << min_len << " letters\n";
}
```

```output
fig pear kiwi banana 
3 words have at least 4 letters
```

## Captures

| Capture | Meaning |
|---|---|
| `[]` | nothing |
| `[x]` | a copy of `x` |
| `[&x]` | a reference to `x` |
| `[=]` / `[&]` | everything used, by copy / by reference |

```cpp run
#include <iostream>

int main() {
    int total = 0;
    auto add = [&total](int x) { total += x; };   // changes total
    add(5);
    add(7);
    std::cout << total << '\n';

    auto make_multiplier = [](int factor) {
        return [factor](int x) { return x * factor; };
    };
    auto triple = make_multiplier(3);
    std::cout << triple(14) << '\n';
}
```

```output
12
42
```

## Ranges (C++20)

The `std::ranges` versions take a whole container, and *views* chain steps lazily, like a pipeline:

```cpp run
#include <algorithm>
#include <iostream>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> v{5, 12, 7, 20, 3, 18};
    std::ranges::sort(v);

    auto big_tens = v | std::views::filter([](int n) { return n > 6; })
                      | std::views::transform([](int n) { return n * 10; });
    for (int x : big_tens) std::cout << x << ' ';
    std::cout << '\n';
}
```

```output
70 120 180 200 
```

## Erasing by condition

```cpp run
#include <iostream>
#include <vector>

int main() {
    std::vector<int> v{1, 2, 3, 4, 5, 6};
    std::erase_if(v, [](int x) { return x % 2 == 0; });   // C++20
    for (int x : v) std::cout << x << ' ';
    std::cout << '\n';
}
```

```output
1 3 5 
```

```quiz
? Where does end() point?
- At the last element
* One past the last element
- At the middle

? What does the capture [&total] give a lambda?
* A reference to total, so the lambda can change it
- A copy of total
- Nothing

? Which call sorts a vector v in C++20 without begin/end?
* std::ranges::sort(v)
- v.sort()
- std::sort(v)
```

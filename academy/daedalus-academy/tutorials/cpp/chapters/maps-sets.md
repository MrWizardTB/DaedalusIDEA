# Maps and Sets

## std::map

`std::map<K, V>` stores key–value pairs **sorted by key**:

```cpp run
#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> ages{{"Ada", 36}, {"Alan", 41}};
    ages["Grace"] = 85;          // insert or overwrite
    ages.erase("Alan");
    std::cout << ages.size() << '\n';

    for (const auto& [name, age] : ages) {   // structured bindings
        std::cout << name << ": " << age << '\n';
    }
}
```

```output
2
Ada: 36
Grace: 85
```

## Looking up safely

`m[key]` **inserts** a default value when the key is missing. To only look, use `contains` (C++20), `find` or `at`:

```cpp run
#include <iostream>
#include <map>
#include <string>

int main() {
    std::map<std::string, int> stock{{"tea", 4}};
    std::cout << std::boolalpha << stock.contains("jam") << '\n';

    if (auto it = stock.find("tea"); it != stock.end()) {
        std::cout << it->first << " = " << it->second << '\n';
    }

    int jam = stock["jam"];   // inserts "jam" with 0!
    std::cout << jam << ' ' << stock.size() << '\n';
}
```

```output
false
tea = 4
0 2
```

## Counting

```cpp run
#include <iostream>
#include <map>
#include <sstream>
#include <string>

int main() {
    std::istringstream text("the cat and the hat and the bat");
    std::map<std::string, int> counts;
    for (std::string w; text >> w;) {
        ++counts[w];          // here the auto-insert of 0 is exactly what we want
    }
    for (const auto& [w, n] : counts) std::cout << w << '=' << n << ' ';
    std::cout << '\n';
}
```

```output
and=2 bat=1 cat=1 hat=1 the=3 
```

## std::set

A set keeps each value once, sorted:

```cpp run
#include <iostream>
#include <set>

int main() {
    std::set<int> s{5, 1, 5, 3, 1};
    s.insert(4);
    for (int x : s) std::cout << x << ' ';
    std::cout << '\n' << s.count(3) << ' ' << s.count(9) << '\n';
}
```

```output
1 3 4 5 
1 0
```

## Unordered versions

`std::unordered_map` and `std::unordered_set` use a hash table: lookups are usually faster (constant time instead of logarithmic), but the elements come out in no particular order.

| Container | Order | Lookup |
|---|---|---|
| `map`, `set` | sorted by key | O(log n) |
| `unordered_map`, `unordered_set` | none | O(1) on average |

```quiz
? What does `m["missing"]` do on a std::map<std::string, int>?
- Throws an exception
* Inserts "missing" with value 0 and returns it
- Returns -1

? In which order does a std::map visit its elements?
* Sorted by key
- Insertion order
- No order

? Why choose unordered_map over map?
- To keep the keys sorted
* Faster average lookups when order does not matter
- It uses less memory in every case
```

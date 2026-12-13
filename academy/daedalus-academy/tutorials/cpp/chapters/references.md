# References and Pointers

## References

A **reference** is another name for an existing variable. It must be initialised, and it can never be made to refer to something else:

```cpp run
#include <iostream>

int main() {
    int x = 10;
    int& r = x;     // r is another name for x
    r = 20;
    std::cout << x << '\n';

    const int& cr = x;   // read-only view
    std::cout << cr << '\n';
}
```

```output
20
20
```

![A reference is an alias; a pointer stores an address](images/ref-vs-ptr.svg)

## Pointers

Pointers work as in C: `&x` is the address of `x`, and `*p` follows a pointer. Unlike a reference, a pointer can be null and can be pointed somewhere else. Use `nullptr` (not `NULL` or `0`) for "points nowhere":

```cpp run
#include <iostream>

int main() {
    int a = 1, b = 2;
    int* p = &a;
    *p = 10;
    p = &b;          // a pointer can be re-pointed
    *p = 20;
    std::cout << a << ' ' << b << '\n';

    int* none = nullptr;
    if (!none) std::cout << "none points nowhere\n";
}
```

```output
10 20
none points nowhere
```

## Which one?

- Use a **reference** when there is always an object: function parameters (`const T&`, `T&`), range-for loops.
- Use a **pointer** when "no object" is a valid answer, or when you need to re-point it.
- Use a **smart pointer** (a later chapter) when the pointer *owns* heap memory. Raw `new`/`delete` is rare in modern C++.

## Dangling references

A reference or pointer to a local variable must not outlive it:

```cpp
int& bad() {
    int local = 5;
    return local;   // warning: returns a reference to a local that is about to vanish
}
```

The compiler warns about this case, and tools like AddressSanitizer (`-fsanitize=address`) catch the rest.

## const correctness

`const` on a pointer can protect the pointed-to value, the pointer itself, or both:

```cpp run
#include <iostream>

int main() {
    int a = 1, b = 2;
    const int* p1 = &a;   // can't change *p1, can re-point p1
    p1 = &b;
    int* const p2 = &a;   // can change *p2, can't re-point p2
    *p2 = 5;
    std::cout << *p1 << ' ' << a << '\n';
}
```

```output
2 5
```

Read declarations from right to left: `int* const p2` is "p2 is a const pointer to int".

```quiz
? Can a reference be changed to refer to another variable?
- Yes, with =
* No; = assigns to the variable it already refers to
- Only const references

? Which literal means a null pointer in modern C++?
- NULL
- 0
* nullptr

? When is a pointer a better choice than a reference?
* When "no object" is a valid value or it must be re-pointed
- Always, pointers are faster
- For function parameters you only read
```

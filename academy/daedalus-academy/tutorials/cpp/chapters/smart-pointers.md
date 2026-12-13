# Smart Pointers

A raw pointer from `new` must be `delete`d exactly once, on every path through the code. That is hard to get right. **Smart pointers** are RAII objects that own heap memory and delete it for you.

## unique_ptr

`std::unique_ptr<T>` is the sole owner of an object. It cannot be copied, only moved, and it deletes the object when it goes out of scope:

```cpp run
#include <iostream>
#include <memory>
#include <string>

struct Robot {
    std::string name;
    explicit Robot(std::string n) : name(std::move(n)) { std::cout << name << " built\n"; }
    ~Robot() { std::cout << name << " scrapped\n"; }
};

int main() {
    auto r = std::make_unique<Robot>("R2");
    std::cout << "using " << r->name << '\n';

    std::unique_ptr<Robot> other = std::move(r);   // ownership moves
    std::cout << std::boolalpha << (r == nullptr) << '\n';
}   // other goes out of scope: R2 is deleted
```

```output
R2 built
using R2
true
R2 scrapped
```

Use `std::make_unique` instead of `new`. `unique_ptr` costs nothing extra at run time compared with a raw pointer.

## shared_ptr

`std::shared_ptr<T>` lets several owners share one object. It counts the owners and deletes the object when the last one goes away:

![Two shared_ptrs share one object and a reference count](images/shared-ptr.svg)

```cpp run
#include <iostream>
#include <memory>

struct Texture {
    ~Texture() { std::cout << "texture freed\n"; }
};

int main() {
    auto a = std::make_shared<Texture>();
    std::cout << "owners: " << a.use_count() << '\n';
    {
        auto b = a;                       // copying adds an owner
        std::cout << "owners: " << a.use_count() << '\n';
    }
    std::cout << "owners: " << a.use_count() << '\n';
    a.reset();                            // last owner gone
    std::cout << "done\n";
}
```

```output
owners: 1
owners: 2
owners: 1
texture freed
done
```

## weak_ptr

Two `shared_ptr`s that point at each other never reach a count of zero, so they leak. A `std::weak_ptr` observes an object without owning it, breaking such cycles. Call `lock()` to get a `shared_ptr` if the object still exists:

```cpp run
#include <iostream>
#include <memory>

int main() {
    std::weak_ptr<int> watcher;
    {
        auto value = std::make_shared<int>(42);
        watcher = value;
        if (auto p = watcher.lock()) std::cout << "alive: " << *p << '\n';
    }
    std::cout << std::boolalpha << "expired: " << watcher.expired() << '\n';
}
```

```output
alive: 42
expired: true
```

## Which pointer?

| Situation | Use |
|---|---|
| one clear owner | `std::unique_ptr` (the default) |
| genuinely shared ownership | `std::shared_ptr` |
| observing something that may disappear | `std::weak_ptr` |
| non-owning access to an object that surely outlives you | a reference or raw pointer |

```quiz
? Can a std::unique_ptr be copied?
- Yes
* No, only moved
- Only if T is copyable

? When does a shared_ptr delete its object?
* When the last shared_ptr owning it is destroyed or reset
- Immediately after creation
- At the end of main

? What problem does weak_ptr solve?
- Slow allocation
* Reference cycles between shared_ptrs that would never be freed
- Null pointers
```

# Inheritance and Virtual Functions

A class can derive from a base class. Mark functions `virtual` in the base so that calls through a base pointer or reference run the derived class's version:

```cpp run
#include <iostream>
#include <memory>
#include <vector>
#include <numbers>

class Shape {
public:
    virtual ~Shape() = default;              // always give a polymorphic base a virtual destructor
    virtual double area() const = 0;         // pure virtual: no body, must be overridden
    virtual const char* name() const { return "shape"; }
};

class Circle : public Shape {
public:
    explicit Circle(double r) : r_(r) {}
    double area() const override { return std::numbers::pi * r_ * r_; }
    const char* name() const override { return "circle"; }

private:
    double r_;
};

class Square : public Shape {
public:
    explicit Square(double s) : s_(s) {}
    double area() const override { return s_ * s_; }

private:
    double s_;
};

int main() {
    std::vector<std::unique_ptr<Shape>> shapes;
    shapes.push_back(std::make_unique<Circle>(1.0));
    shapes.push_back(std::make_unique<Square>(2.0));
    for (const auto& s : shapes) {
        std::cout << s->name() << ": " << s->area() << '\n';
    }
}
```

```output
circle: 3.14159
shape: 4
```

- `= 0` makes a function **pure virtual** and the class **abstract**: you cannot create a plain `Shape`.
- `override` asks the compiler to check that you really override a base function.
- `Square` does not override `name`, so it inherits the base version.

![Calls through Shape* go to the real object's function](images/vtable.svg)

## Why the virtual destructor?

When you delete a derived object through a base pointer (as `unique_ptr<Shape>` does), a non-virtual destructor would only run the base part. Rule: if a class has any virtual function, give it a virtual destructor.

## Without virtual

Without `virtual`, the function is chosen from the *static* type of the pointer:

```cpp run
#include <iostream>

struct Base {
    void hello() const { std::cout << "Base::hello\n"; }
    virtual void greet() const { std::cout << "Base::greet\n"; }
    virtual ~Base() = default;
};

struct Derived : Base {
    void hello() const { std::cout << "Derived::hello\n"; }
    void greet() const override { std::cout << "Derived::greet\n"; }
};

int main() {
    Derived d;
    const Base& b = d;
    b.hello();   // not virtual: Base's version
    b.greet();   // virtual: Derived's version
}
```

```output
Base::hello
Derived::greet
```

## Calling the base version and constructors

```cpp run
#include <iostream>
#include <string>

class Employee {
public:
    Employee(std::string name, double salary) : name_(std::move(name)), salary_(salary) {}
    virtual ~Employee() = default;
    virtual double pay() const { return salary_; }
    const std::string& name() const { return name_; }

private:
    std::string name_;
    double salary_;
};

class Manager : public Employee {
public:
    using Employee::Employee;                         // inherit the constructors
    double pay() const override { return Employee::pay() * 1.1; }
};

int main() {
    Manager m{"Grace", 5000};
    std::cout << m.name() << " earns " << m.pay() << '\n';
}
```

```output
Grace earns 5500
```

## Slicing

Copying a derived object into a base **value** cuts off the derived part. Use references or pointers for polymorphism, never plain base values.

```quiz
? What does `virtual double area() const = 0;` make the class?
* Abstract: it cannot be created directly
- Final: it cannot be derived from
- Faster

? Why should a polymorphic base class have a virtual destructor?
* So deleting a derived object through a base pointer runs the derived destructor too
- So the class can be copied
- Virtual destructors are faster

? b is a Base& to a Derived. Which hello() runs if hello is not virtual?
* Base::hello
- Derived::hello
- Neither
```

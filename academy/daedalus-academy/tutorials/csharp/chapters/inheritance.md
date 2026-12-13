# Inheritance and Interfaces

## Inheritance

A class can **inherit** from one base class, getting its members and adding or changing behaviour. A method marked `virtual` (or `abstract`) can be **overridden**:

```csharp run
Shape[] shapes = { new Circle(1), new Rectangle(2, 3), new Square(2) };
foreach (var s in shapes)
{
    Console.WriteLine($"{s.Name}: {s.Area():F2}");
}

abstract class Shape
{
    public abstract double Area();                 // subclasses must implement it
    public virtual string Name => GetType().Name;  // subclasses may override it
}

class Circle(double radius) : Shape
{
    public override double Area() => Math.PI * radius * radius;
}

class Rectangle(double width, double height) : Shape
{
    public override double Area() => width * height;
}

class Square(double side) : Rectangle(side, side)
{
    public override string Name => "Square (a special rectangle)";
}
```

```output
Circle: 3.14
Rectangle: 6.00
Square (a special rectangle): 4.00
```

Each call to `s.Area()` runs the version of the actual object, even though the variable's type is `Shape`. That is **polymorphism**.

![Square inherits from Rectangle, which inherits from Shape](images/inheritance.svg)

## Interfaces

An **interface** is a contract: a list of members a type promises to have. A class inherits from one class but can implement many interfaces:

```csharp run
IPlayable[] media = { new Song("Labyrinth", 214), new Podcast("Daedalus Talks", 3) };
foreach (var m in media)
{
    m.Play();
}
Console.WriteLine(media[0] is ISkippable);

interface IPlayable
{
    string Title { get; }
    void Play() => Console.WriteLine($"playing {Title}");   // default implementation
}

interface ISkippable
{
    void Skip();
}

class Song(string title, int seconds) : IPlayable, ISkippable
{
    public string Title => title;
    public void Play() => Console.WriteLine($"♪ {title} ({seconds / 60}:{seconds % 60:D2})");
    public void Skip() => Console.WriteLine("skipped");
}

class Podcast(string title, int episode) : IPlayable
{
    public string Title => $"{title} #{episode}";
}
```

```output
♪ Labyrinth (3:34)
playing Daedalus Talks #3
True
```

## Choosing between them

- Use an **interface** to describe a capability (`IComparable`, `IDisposable`, `IEnumerable<T>`), especially when unrelated types share it.
- Use a **base class** to share real code and state among closely related types.
- Prefer composition (an object that *has* another) over deep inheritance chains.

## sealed and base

```csharp run
var d = new Dog("Rex");
Console.WriteLine(d.Speak());

class Animal(string name)
{
    public string Name => name;
    public virtual string Speak() => $"{Name} makes a sound";
}

sealed class Dog(string name) : Animal(name)   // sealed: no further subclasses
{
    public override string Speak() => base.Speak() + ": woof";
}
```

```output
Rex makes a sound: woof
```

```quiz
? How many base classes can a C# class have?
* One
- Any number
- None

? What must a subclass do with an abstract method?
* Override it with an implementation
- Call it from the constructor
- Nothing

? What is polymorphism?
* Calling a method runs the version of the object's actual type
- Having many constructors
- Converting between types
```

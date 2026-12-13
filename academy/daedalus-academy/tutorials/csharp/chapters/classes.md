# Classes and Properties

A **class** describes a kind of object: its data (fields and properties) and its behaviour (methods). Each object created with `new` is an **instance** with its own data.

```csharp run
var account = new BankAccount("Ada");
account.Deposit(100);
account.Withdraw(30);
Console.WriteLine($"{account.Owner}: {account.Balance}");
Console.WriteLine(account);

class BankAccount
{
    public string Owner { get; }               // read-only property
    public decimal Balance { get; private set; } // readable everywhere, set only inside

    public BankAccount(string owner)
    {
        Owner = owner;
    }

    public void Deposit(decimal amount) => Balance += amount;

    public bool Withdraw(decimal amount)
    {
        if (amount > Balance) return false;
        Balance -= amount;
        return true;
    }

    public override string ToString() => $"Account of {Owner} ({Balance})";
}
```

```output
Ada: 70
Account of Ada (70)
```

![A class is the blueprint; each object has its own data](images/class-object.svg)

## Properties

Properties look like fields from outside but can run code. **Auto-properties** (`{ get; set; }`) need no explicit field:

```csharp run
var t = new Temperature { Celsius = 25 };
Console.WriteLine(t.Fahrenheit);
t.Celsius = -300;
Console.WriteLine(t.Celsius);

class Temperature
{
    private double _celsius;

    public double Celsius
    {
        get => _celsius;
        set => _celsius = value < -273.15 ? -273.15 : value;   // validate
    }

    public double Fahrenheit => Celsius * 9 / 5 + 32;          // computed, read-only
}
```

```output
77
-273.15
```

`new Temperature { Celsius = 25 }` is an **object initializer**: it sets properties right after construction.

## Access modifiers

| Modifier | Visible to |
|---|---|
| `public` | everyone |
| `private` | the class itself (the default for members) |
| `protected` | the class and its subclasses |
| `internal` | the same assembly (project) |

## Static members

`static` members belong to the class itself, not to an instance:

```csharp run
var a = new Ticket();
var b = new Ticket();
Console.WriteLine($"{a.Number} {b.Number} {Ticket.Issued}");

class Ticket
{
    public static int Issued { get; private set; }
    public int Number { get; }

    public Ticket()
    {
        Issued++;
        Number = Issued;
    }
}
```

```output
1 2 2
```

## Primary constructors and required members

```csharp run
var p = new Point(3, 4);
Console.WriteLine(p.Length);

var user = new User { Name = "Ada", Email = "ada@example.com" };
Console.WriteLine(user.Name);

class Point(int x, int y)
{
    public int X => x;
    public int Y => y;
    public double Length => Math.Sqrt(x * x + y * y);
}

class User
{
    public required string Name { get; init; }    // must be set; then read-only
    public required string Email { get; init; }
}
```

```output
5
Ada
```

`init` allows setting a property only during object creation; `required` makes the compiler insist that it is set.

```quiz
? What does `public decimal Balance { get; private set; }` allow?
* Anyone can read it; only the class can change it
- Anyone can change it
- Nobody can read it

? What is a static member?
* A member that belongs to the class, not to each object
- A member that never changes
- A private member

? What does init mean on a property?
* It can be set only while the object is being created
- It is set to its default value
- It is computed each time
```

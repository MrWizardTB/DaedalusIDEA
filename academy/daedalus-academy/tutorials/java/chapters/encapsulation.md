# Constructors and Encapsulation

## Constructors

A constructor sets up a new object. It has the class's name and no return type:

```java run
public class Main {
    public static void main(String[] args) {
        Account a = new Account("Ada", 100);
        Account b = new Account("Alan");
        System.out.println(a.describe());
        System.out.println(b.describe());
    }
}

class Account {
    String owner;
    double balance;

    Account(String owner, double balance) {
        this.owner = owner;
        this.balance = balance;
    }

    Account(String owner) {
        this(owner, 0);   // calls the other constructor
    }

    String describe() {
        return owner + ": " + balance;
    }
}
```

```output
Ada: 100.0
Alan: 0.0
```

## Encapsulation

If anyone can write `account.balance = -1000`, the class cannot protect its rules. **Encapsulation** means making fields `private` and offering methods that check the rules:

```java run
public class Main {
    public static void main(String[] args) {
        BankAccount acc = new BankAccount("Ada");
        acc.deposit(50);
        acc.withdraw(20);
        try {
            acc.withdraw(500);
        } catch (IllegalArgumentException e) {
            System.out.println("refused: " + e.getMessage());
        }
        System.out.println(acc.getBalance());
    }
}

class BankAccount {
    private final String owner;
    private double balance;

    BankAccount(String owner) {
        this.owner = owner;
    }

    public void deposit(double amount) {
        if (amount <= 0) throw new IllegalArgumentException("amount must be positive");
        balance += amount;
    }

    public void withdraw(double amount) {
        if (amount > balance) throw new IllegalArgumentException("not enough money");
        balance -= amount;
    }

    public double getBalance() {   // a getter: read-only access
        return balance;
    }
}
```

```output
refused: not enough money
30.0
```

![Private fields behind public methods](images/encapsulation.svg)

## Access modifiers

| Modifier | Visible from |
|---|---|
| `private` | the same class only |
| (none) | the same package |
| `protected` | the same package and subclasses |
| `public` | everywhere |

A good default: fields `private`, methods `public` only when other code needs them.

## Immutable objects

An object whose fields are all `private final` and never change is *immutable*. Immutable objects are simple to reason about and safe to share. `String` is one; records (a later chapter) make your own in one line.

```quiz
? What is the return type of a constructor?
- void
- The class
* It has none

? Why make fields private?
* So the class can enforce its rules through methods
- Private fields use less memory
- So subclasses can change them

? What does `this(owner, 0);` do inside a constructor?
- Creates a second object
* Calls another constructor of the same class
- Returns the object
```

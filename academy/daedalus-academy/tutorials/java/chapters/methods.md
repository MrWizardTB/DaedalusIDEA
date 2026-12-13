# Methods

A method is a named block of code inside a class. It has a return type, a name and parameters.

```java run
public class Main {
    static double average(int a, int b) {
        return (a + b) / 2.0;
    }

    static void greet(String name) {
        System.out.println("Hello, " + name + "!");
    }

    public static void main(String[] args) {
        greet("Grace");
        System.out.println(average(3, 4));
    }
}
```

```output
Hello, Grace!
3.5
```

`static` methods belong to the class and are called without an object. Methods without `static` belong to objects; the next chapter shows them.

## Pass by value

Java always passes **copies**. For a primitive, the method gets a copy of the value. For an object, it gets a copy of the *reference*: it can change the object, but cannot make the caller's variable point somewhere else.

```java run
import java.util.Arrays;

public class Main {
    static void change(int n, int[] arr) {
        n = 100;          // only the copy changes
        arr[0] = 100;     // the shared array changes
        arr = new int[]{7, 7};   // only the local reference moves
    }

    public static void main(String[] args) {
        int x = 1;
        int[] a = {1, 2};
        change(x, a);
        System.out.println(x + " " + Arrays.toString(a));
    }
}
```

```output
1 [100, 2]
```

## Overloading

Several methods can share a name if their parameter lists differ. Java picks the one that matches the arguments:

```java run
public class Main {
    static int area(int side) { return side * side; }
    static int area(int w, int h) { return w * h; }
    static double area(double radius) { return Math.PI * radius * radius; }

    public static void main(String[] args) {
        System.out.println(area(4));
        System.out.println(area(3, 5));
        System.out.printf("%.2f%n", area(1.0));
    }
}
```

```output
16
15
3.14
```

## Varargs

`type...` accepts any number of arguments, which arrive as an array:

```java run
public class Main {
    static int sum(int... values) {
        int total = 0;
        for (int v : values) total += v;
        return total;
    }

    public static void main(String[] args) {
        System.out.println(sum());
        System.out.println(sum(1, 2, 3));
        System.out.println(sum(10, 20, 30, 40));
    }
}
```

```output
0
6
100
```

## Recursion

A method may call itself, as long as a base case stops it:

```java run
public class Main {
    static long factorial(int n) {
        return n <= 1 ? 1 : n * factorial(n - 1);
    }

    public static void main(String[] args) {
        System.out.println(factorial(10));
    }
}
```

```output
3628800
```

```quiz
? A method sets its int parameter to 100. What happens to the caller's variable?
- It becomes 100
* Nothing: the method got a copy
- It depends on whether the method is static

? A method does `arr[0] = 5` on an array parameter. Does the caller see it?
* Yes: both references point to the same array
- No: arrays are copied
- Only if the method returns arr

? What is overloading?
- Calling a method too many times
* Several methods with the same name but different parameters
- A method that calls itself
```

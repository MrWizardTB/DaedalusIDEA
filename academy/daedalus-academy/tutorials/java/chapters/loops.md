# Loops

## for

```java run
public class Main {
    public static void main(String[] args) {
        for (int i = 1; i <= 5; i++) {
            System.out.print(i * i + " ");
        }
        System.out.println();
    }
}
```

```output
1 4 9 16 25 
```

## Enhanced for (for-each)

For arrays and collections, the for-each loop visits every element without an index:

```java run
public class Main {
    public static void main(String[] args) {
        String[] fruits = {"apple", "pear", "plum"};
        for (String f : fruits) {
            System.out.println(f + " has " + f.length() + " letters");
        }
    }
}
```

```output
apple has 5 letters
pear has 4 letters
plum has 4 letters
```

## while and do-while

```java run
public class Main {
    public static void main(String[] args) {
        int n = 27, steps = 0;
        while (n != 1) {               // the Collatz sequence
            n = (n % 2 == 0) ? n / 2 : 3 * n + 1;
            steps++;
        }
        System.out.println("27 reaches 1 in " + steps + " steps");

        int k = 100;
        do {
            System.out.println("runs once, k=" + k);
        } while (k < 10);
    }
}
```

```output
27 reaches 1 in 111 steps
runs once, k=100
```

## break, continue and labels

`break` leaves a loop, `continue` skips to the next round. A **label** lets `break` leave an outer loop from inside an inner one:

```java run
public class Main {
    public static void main(String[] args) {
        int[][] grid = {{1, 2, 3}, {4, -1, 6}, {7, 8, 9}};
        search:
        for (int r = 0; r < grid.length; r++) {
            for (int c = 0; c < grid[r].length; c++) {
                if (grid[r][c] < 0) {
                    System.out.println("negative at " + r + "," + c);
                    break search;
                }
            }
        }
        for (int i = 0; i < 6; i++) {
            if (i % 3 == 0) continue;
            System.out.print(i + " ");
        }
        System.out.println();
    }
}
```

```output
negative at 1,1
1 2 4 5 
```

```quiz
? Which loop is best for visiting every element of an array when you don't need the index?
- while
* The enhanced for loop (for-each)
- do-while

? How many times does a do-while body run if the condition is false at the start?
- 0
* 1
- It loops forever

? What does `break search;` do?
* Leaves the loop labelled search, even from an inner loop
- Restarts the outer loop
- Jumps to a method called search
```

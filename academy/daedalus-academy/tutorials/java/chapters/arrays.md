# Arrays

An array holds a fixed number of values of one type. It knows its own length, and Java **checks every index**.

```java run
public class Main {
    public static void main(String[] args) {
        int[] scores = {90, 72, 85, 64, 99};
        System.out.println(scores.length);
        System.out.println(scores[0] + " " + scores[scores.length - 1]);

        double[] prices = new double[3];   // filled with 0.0
        prices[1] = 4.5;
        System.out.println(java.util.Arrays.toString(prices));
    }
}
```

```output
5
90 99
[0.0, 4.5, 0.0]
```

A new array is filled with default values: `0` for numbers, `false` for booleans and `null` for objects.

## Out of bounds

Reading outside an array throws an exception instead of reading random memory:

```java run
public class Main {
    public static void main(String[] args) {
        int[] a = new int[3];
        try {
            a[3] = 1;
        } catch (ArrayIndexOutOfBoundsException e) {
            System.out.println("Error: " + e.getMessage());
        }
    }
}
```

```output
Error: Index 3 out of bounds for length 3
```

## The Arrays helper class

```java run
import java.util.Arrays;

public class Main {
    public static void main(String[] args) {
        int[] v = {5, 3, 9, 1, 7};
        Arrays.sort(v);
        System.out.println(Arrays.toString(v));
        System.out.println(Arrays.binarySearch(v, 7));
        int[] copy = Arrays.copyOf(v, 7);
        System.out.println(Arrays.toString(copy));
        System.out.println(Arrays.stream(v).sum());
    }
}
```

```output
[1, 3, 5, 7, 9]
3
[1, 3, 5, 7, 9, 0, 0]
25
```

## Two-dimensional arrays

A 2D array is an array of arrays, so rows can even have different lengths:

![int[][] grid: an array of row arrays](images/array-2d.svg)

```java run
public class Main {
    public static void main(String[] args) {
        int[][] grid = {
            {1, 2, 3},
            {4, 5, 6},
        };
        for (int[] row : grid) {
            for (int value : row) {
                System.out.print(value + " ");
            }
            System.out.println();
        }
        System.out.println(grid.length + " rows, " + grid[0].length + " columns");
    }
}
```

```output
1 2 3 
4 5 6 
2 rows, 3 columns
```

Arrays have a fixed size. When you need to add and remove items, use an `ArrayList` (see Collections).

```quiz
? What is in `new int[4]` before you set anything?
- Random values
* Four zeros
- null

? What happens on `a[10]` for a 10-element array?
- It reads memory after the array
* An ArrayIndexOutOfBoundsException is thrown
- It returns 0

? How do you get an array's length?
* a.length
- a.length()
- a.size()
```

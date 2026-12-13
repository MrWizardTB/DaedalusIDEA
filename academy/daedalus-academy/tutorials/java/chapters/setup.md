# Installing and Running Java

To write Java you need a **JDK** (Java Development Kit). It contains the compiler `javac`, the launcher `java` and the standard library.

| System | How to install a JDK 21 |
|---|---|
| Linux | `sudo apt install openjdk-21-jdk` |
| macOS | `brew install openjdk@21`, or a download from adoptium.net |
| Windows | the installer from adoptium.net |

Check the version:

```bash
java --version
```

## Compile, then run

The classic way is two steps: compile to bytecode, then start the JVM.

```bash
javac Main.java     # writes Main.class
java Main           # runs the class
```

Since Java 11 you can also run a single source file directly, and the launcher compiles it in memory:

```bash
java Main.java
```

That is what **Try it** does in this Academy.

```java run
public class Main {
    public static void main(String[] args) {
        System.out.println("Compiled in memory and started");
        System.out.println("Running on the JVM");
    }
}
```

```output
Compiled in memory and started
Running on the JVM
```

## File and class names

A `public class` must live in a file with the same name: `public class Main` goes in `Main.java`. For bigger programs you will use a build tool (Maven or Gradle) and an IDE, which manage compiling many files for you.

```quiz
? Which tool compiles Java source into bytecode?
* javac
- java
- jvm

? A file contains `public class Shop`. What must the file be called?
- Main.java
* Shop.java
- shop.class

? What does `java Main.java` do?
- Prints the source file
* Compiles the file in memory and runs it
- Converts the file to C
```

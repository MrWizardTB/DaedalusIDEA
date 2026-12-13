# Java Overview

Java is a general-purpose, object-oriented language first released in 1995. Its promise was *write once, run anywhere*: you compile Java source into **bytecode**, and a Java Virtual Machine (JVM) runs that bytecode on any operating system.

![Java source becomes bytecode, and the JVM runs it anywhere](images/jvm.svg)

Java runs Android apps (alongside Kotlin), large back-end systems, banking software, big-data tools such as Hadoop and Kafka, and Minecraft's original edition. It is one of the most taught languages in universities.

## What makes Java Java

- **Static types.** Every variable has a type that the compiler checks before the program runs.
- **Objects everywhere.** Code lives in classes, and you build programs out of objects.
- **Garbage collection.** You create objects with `new` and never free them yourself; the JVM reclaims memory nobody uses.
- **A huge standard library.** Collections, networking, dates, concurrency and more come built in.

## A first program

```java run
public class Main {
    public static void main(String[] args) {
        System.out.println("Hello, Java!");
    }
}
```

```output
Hello, Java!
```

Every Java program starts in a `main` method inside a class. `System.out.println` prints a line and adds the newline for you.

## Modern Java

Java has changed a lot since its early versions. This tutorial uses **Java 21** and its modern features: `var`, `switch` expressions, text blocks, records and pattern matching, which make code much shorter than older Java you may find online.

```java run
public class Main {
    public static void main(String[] args) {
        var langs = java.util.List.of("Java", "Kotlin", "Scala");
        for (var lang : langs) {
            System.out.println(lang + " runs on the JVM");
        }
    }
}
```

```output
Java runs on the JVM
Kotlin runs on the JVM
Scala runs on the JVM
```

```quiz
? What does the Java compiler produce?
- Machine code for one CPU
* Bytecode for the Java Virtual Machine
- JavaScript

? Who frees the memory of objects you no longer use?
- You, with free()
* The garbage collector
- Nobody: the memory is never reused

? Where does a Java program start?
* In a main method inside a class
- At the first line of the file
- In a function called start
```

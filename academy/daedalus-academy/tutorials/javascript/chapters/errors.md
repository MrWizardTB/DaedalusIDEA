# Errors and Exceptions

When something goes wrong, JavaScript *throws* an error. If nothing catches it, the program stops.

## try, catch, finally

```javascript run
function parseAge(text) {
  const age = Number(text);
  if (!Number.isInteger(age) || age < 0) {
    throw new RangeError(`not a valid age: "${text}"`);
  }
  return age;
}

for (const input of ["42", "-3", "abc"]) {
  try {
    console.log("age", parseAge(input));
  } catch (err) {
    console.log(`${err.name}: ${err.message}`);
  } finally {
    console.log("checked", input);
  }
}
```

```output
age 42
checked 42
RangeError: not a valid age: "-3"
checked -3
RangeError: not a valid age: "abc"
checked abc
```

`finally` runs whether or not an error happened, which makes it the place to clean up.

## Built-in error types

| Type | Thrown when |
|---|---|
| `TypeError` | A value has the wrong type, like calling `undefined()` |
| `ReferenceError` | A variable does not exist |
| `RangeError` | A number is out of range |
| `SyntaxError` | Code or JSON cannot be parsed |
| `Error` | The general type to throw yourself |

```javascript run
const attempts = [
  () => null.length,
  () => missingVariable,
  () => new Array(-1),
  () => JSON.parse("{"),
];
for (const attempt of attempts) {
  try {
    attempt();
  } catch (err) {
    console.log(err.constructor.name);
  }
}
```

```output
TypeError
ReferenceError
RangeError
SyntaxError
```

## Custom errors

Extend `Error` to create your own error types, and use `instanceof` to handle them differently:

```javascript run
class ValidationError extends Error {
  constructor(field, message) {
    super(message);
    this.name = "ValidationError";
    this.field = field;
  }
}

function register(user) {
  if (!user.email?.includes("@")) {
    throw new ValidationError("email", "an email address needs an @");
  }
  return "registered";
}

try {
  register({ email: "ada.example.com" });
} catch (err) {
  if (err instanceof ValidationError) {
    console.log(`Problem with ${err.field}: ${err.message}`);
  } else {
    throw err;
  }
}
```

```output
Problem with email: an email address needs an @
```

Rethrowing errors you do not expect keeps real bugs visible.

## Error causes

`cause` keeps the original error when you wrap it in a clearer one:

```javascript run
function loadConfig(text) {
  try {
    return JSON.parse(text);
  } catch (err) {
    throw new Error("the settings file is damaged", { cause: err });
  }
}

try {
  loadConfig("{oops}");
} catch (err) {
  console.log(err.message);
  console.log("because:", err.cause.name);
}
```

```output
the settings file is damaged
because: SyntaxError
```

```quiz
? When does a `finally` block run?
* Always, whether or not an error was thrown
- Only when an error was thrown
- Only when no error was thrown

? Which error is thrown by `undefined.x`?
* TypeError
- ReferenceError
- SyntaxError

? What should a catch block do with errors it does not expect?
* Throw them again
- Ignore them silently
- Log them and carry on as if nothing happened
```

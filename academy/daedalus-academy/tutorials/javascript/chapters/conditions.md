# Conditions

## if, else if, else

```javascript run
function describe(temp) {
  if (temp > 30) {
    return "hot";
  } else if (temp > 15) {
    return "mild";
  } else {
    return "cold";
  }
}

console.log(describe(35), describe(20), describe(5));
```

```output
hot mild cold
```

The condition is converted to a boolean, so any truthy value counts as true:

```javascript run
const items = [];
if (items.length) {
  console.log("has items");
} else {
  console.log("empty");
}
```

```output
empty
```

## switch

`switch` compares one value against several cases with `===`. Each case needs `break`, or execution *falls through* into the next case:

```javascript run
function dayType(day) {
  switch (day) {
    case "Sat":
    case "Sun":
      return "weekend";
    case "Fri":
      return "almost weekend";
    default:
      return "weekday";
  }
}

for (const d of ["Mon", "Fri", "Sun"]) {
  console.log(d, dayType(d));
}
```

```output
Mon weekday
Fri almost weekend
Sun weekend
```

Here `return` leaves the function, so no `break` is needed.

## Lookup objects

A plain object often replaces a long `if`/`switch` chain:

```javascript run
const emoji = { sunny: "☀️", rainy: "🌧️", snowy: "❄️" };
function icon(weather) {
  return emoji[weather] ?? "❓";
}
console.log(icon("rainy"), icon("foggy"));
```

```output
🌧️ ❓
```

## Guard clauses

Returning early for the unusual cases keeps the main path unindented and easy to read:

```javascript run
function discount(order) {
  if (!order) return 0;
  if (order.total < 50) return 0;
  if (order.member) return order.total * 0.15;
  return order.total * 0.05;
}

console.log(discount(null), discount({ total: 40 }), discount({ total: 100, member: true }));
```

```output
0 0 15
```

```quiz
? What happens in a `switch` case without `break` (or `return`)?
* Execution falls through into the next case
- The switch ends
- It is a syntax error

? Which operator does `switch` use to compare?
* ===
- ==
- >=

? Is an empty array truthy?
* Yes
- No
```

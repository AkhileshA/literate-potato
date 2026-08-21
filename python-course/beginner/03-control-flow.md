# Module 3: Control Flow

## Learning Objectives
- Master conditional statements
- Understand loops (for, while)
- Use loop control statements
- Practice with comprehensions

## Conditionals

### if / elif / else

```python
age = 20

if age < 13:
    category = "Child"
elif age < 20:
    category = "Teenager"
elif age < 65:
    category = "Adult"
else:
    category = "Senior"

print(category)  # "Teenager"
```

### Ternary Operator

```python
status = "Adult" if age >= 18 else "Minor"
```

### Match/Case (Python 3.10+)

```python
def http_status(code: int) -> str:
    match code:
        case 200:
            return "OK"
        case 404:
            return "Not Found"
        case 500 | 502 | 503:
            return "Server Error"
        case _ if 400 <= code < 500:
            return "Client Error"
        case _:
            return "Unknown"

print(http_status(404))  # "Not Found"
```

## Truthiness

```python
# Falsy values
False
None
0
0.0
""
[]
()
{}
set()

# Everything else is truthy
```

## Comparison Operators

```python
a = 10
b = 20

a == b   # Equal
a != b   # Not equal
a < b    # Less than
a > b    # Greater than
a <= b   # Less than or equal
a >= b   # Greater than or equal

# Chaining
0 < a < 100  # True

# Identity
a is b       # Same object
a is not b   # Different objects

# Membership
"a" in "abc"      # True
"d" not in "abc"  # True
```

## Logical Operators

```python
# Short-circuit evaluation
True and False    # False (stops at False)
False or True     # True (stops at True)
not True          # False

# Practical usage
user = get_user()
if user and user.is_active:
    print("Welcome!")

# Default values
name = user.name if user else "Guest"
# Or
name = user and user.name or "Guest"
```

## Loops

### for Loops

```python
# Iterate over sequence
fruits = ["apple", "banana", "cherry"]
for fruit in fruits:
    print(fruit)

# With index
for i, fruit in enumerate(fruits):
    print(f"{i}: {fruit}")

# With start index
for i, fruit in enumerate(fruits, start=1):
    print(f"{i}. {fruit}")

# Range
for i in range(5):        # 0, 1, 2, 3, 4
    print(i)

for i in range(2, 5):     # 2, 3, 4
    print(i)

for i in range(0, 10, 2): # 0, 2, 4, 6, 8
    print(i)

# Reverse
for i in reversed(range(5)):
    print(i)

# Zip multiple iterables
names = ["Alice", "Bob"]
ages = [30, 25]
for name, age in zip(names, ages):
    print(f"{name} is {age}")
```

### while Loops

```python
count = 0
while count < 5:
    print(count)
    count += 1

# With else (executes if no break)
i = 0
while i < 5:
    if i == 3:
        break
    i += 1
else:
    print("Loop completed normally")  # Won't print

# Infinite loop with break
while True:
    user_input = input("Enter 'quit' to exit: ")
    if user_input == "quit":
        break
    print(f"You entered: {user_input}")
```

## Loop Control

```python
# break - exit loop immediately
for i in range(10):
    if i == 5:
        break
    print(i)  # 0, 1, 2, 3, 4

# continue - skip to next iteration
for i in range(5):
    if i == 2:
        continue
    print(i)  # 0, 1, 3, 4

# pass - placeholder
for i in range(5):
    if i == 2:
        pass  # Do nothing
    print(i)
```

## Comprehensions

### List Comprehensions

```python
# Basic
squares = [x**2 for x in range(10)]
# [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]

# With condition
even_squares = [x**2 for x in range(10) if x % 2 == 0]
# [0, 4, 16, 36, 64]

# Nested
matrix = [[1, 2], [3, 4], [5, 6]]
flattened = [num for row in matrix for num in row]
# [1, 2, 3, 4, 5, 6]

# With else (must be before for)
labels = ["even" if x % 2 == 0 else "odd" for x in range(5)]
# ['even', 'odd', 'even', 'odd', 'even']
```

### Dictionary Comprehensions

```python
# Basic
squares = {x: x**2 for x in range(5)}
# {0: 0, 1: 1, 2: 4, 3: 9, 4: 16}

# From two lists
names = ["Alice", "Bob", "Charlie"]
ages = [30, 25, 35]
people = {name: age for name, age in zip(names, ages)}

# With condition
adults = {name: age for name, age in people.items() if age >= 30}
```

### Set Comprehensions

```python
unique_lengths = {len(word) for word in ["apple", "banana", "cherry", "date"]}
# {4, 5, 6}
```

### Generator Expressions

```python
# Memory efficient - yields one at a time
squares_gen = (x**2 for x in range(10))
# Use with sum, max, min, or iterate
total = sum(x**2 for x in range(10))
```

## Walrus Operator (Python 3.8+)

```python
# Assignment expression
if (n := len(data)) > 10:
    print(f"List too long ({n} elements)")

# In comprehensions
results = [y for x in data if (y := process(x)) is not None]

# In while loops
while (line := file.readline()) != "":
    process(line)
```

## Exercises

1. Print numbers 1-100, but for multiples of 3 print "Fizz", 5 print "Buzz", both print "FizzBuzz"
2. Create a list of squares of even numbers from 1-20 using comprehension
3. Build a dictionary mapping each word in a sentence to its length
4. Write a while loop that asks for numbers until user enters 0, then prints sum
5. Use match/case to categorize HTTP status codes

## Next Steps
Continue to [Module 4: Functions](04-functions.md)
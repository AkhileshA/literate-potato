# Module 4: Functions

## Learning Objectives
- Define and call functions
- Understand parameters and arguments
- Work with return values
- Use type hints and docstrings
- Master scope and closures

## Defining Functions

```python
def greet(name: str) -> str:
    """Return a greeting for the given name."""
    return f"Hello, {name}!"

# Call function
message = greet("Alice")
print(message)  # "Hello, Alice!"
```

## Parameters

### Positional Arguments

```python
def add(a, b):
    return a + b

add(1, 2)        # 3
add(1)           # TypeError: missing 1 argument
```

### Keyword Arguments

```python
def greet(name, greeting="Hello"):
    return f"{greeting}, {name}!"

greet("Alice")              # "Hello, Alice!"
greet("Alice", "Hi")        # "Hi, Alice!"
greet(name="Alice")         # "Hello, Alice!"
greet(greeting="Hi", name="Alice")  # "Hi, Alice!"
```

### Default Parameters

```python
def create_user(name, age=18, active=True):
    return {"name": name, "age": age, "active": active}

# WARNING: Mutable default argument trap
def add_item(item, shopping_list=[]):  # BAD!
    shopping_list.append(item)
    return shopping_list

# Correct way
def add_item(item, shopping_list=None):
    if shopping_list is None:
        shopping_list = []
    shopping_list.append(item)
    return shopping_list
```

### Variable Arguments (*args, **kwargs)

```python
def sum_all(*args):
    return sum(args)

sum_all(1, 2, 3)       # 6
sum_all(*[1, 2, 3])    # 6 (unpacking)

def print_kwargs(**kwargs):
    for key, value in kwargs.items():
        print(f"{key}: {value}")

print_kwargs(name="Alice", age=30)
# name: Alice
# age: 30

# Combined
def func(a, b, *args, **kwargs):
    print(a, b, args, kwargs)

func(1, 2, 3, 4, x=5, y=6)
# 1 2 (3, 4) {'x': 5, 'y': 6}
```

### Keyword-Only & Positional-Only (Python 3.8+)

```python
# Keyword-only after *
def greet(*, name, greeting="Hello"):
    return f"{greeting}, {name}!"

greet(name="Alice")  # OK
greet("Alice")       # TypeError

# Positional-only before /
def divide(a, b, /):
    return a / b

divide(10, 2)    # OK
divide(a=10, b=2)  # TypeError
```

## Return Values

```python
def get_coordinates():
    return 10, 20  # Returns tuple

x, y = get_coordinates()

# Multiple returns
def divide(a, b):
    if b == 0:
        return None, "Division by zero"
    return a / b, None

result, error = divide(10, 2)
```

## Type Hints

```python
from typing import Optional, Union, List, Dict, Callable

# Basic
def greet(name: str) -> str:
    return f"Hello, {name}"

# Optional (can be None)
def find_user(id: int) -> Optional[Dict]:
    ...

# Union (Python 3.10+)
def process(id: int | str) -> bool:
    ...

# Complex types
def analyze(data: List[Dict[str, int]]) -> float:
    ...

# Callable
def apply(func: Callable[[int], int], value: int) -> int:
    return func(value)

# Type aliases
UserId = int
UserMap = Dict[UserId, str]
```

## Docstrings

```python
def calculate_area(radius: float) -> float:
    """Calculate the area of a circle.
    
    Args:
        radius: The radius of the circle.
        
    Returns:
        The area of the circle.
        
    Raises:
        ValueError: If radius is negative.
        
    Example:
        >>> calculate_area(5)
        78.53981633974483
    """
    if radius < 0:
        raise ValueError("Radius cannot be negative")
    return 3.14159 * radius ** 2
```

## Scope (LEGB Rule)

```python
x = "global"

def outer():
    x = "enclosing"
    
    def inner():
        x = "local"
        print(x)  # "local"
    
    inner()
    print(x)  # "enclosing"

outer()
print(x)  # "global"

# Modifying outer scope
count = 0

def increment():
    global count
    count += 1

# Modifying enclosing scope (nonlocal)
def counter():
    count = 0
    
    def increment():
        nonlocal count
        count += 1
        return count
    
    return increment

inc = counter()
inc()  # 1
inc()  # 2
```

## Lambda Functions

```python
# Anonymous functions
square = lambda x: x ** 2
square(5)  # 25

# With multiple args
add = lambda x, y: x + y

# Common use with higher-order functions
numbers = [1, 2, 3, 4, 5]
squared = list(map(lambda x: x**2, numbers))
evens = list(filter(lambda x: x % 2 == 0, numbers))

# Sort with key
students = [("Alice", 90), ("Bob", 85), ("Charlie", 95)]
students.sort(key=lambda s: s[1], reverse=True)
```

## Higher-Order Functions

```python
# Functions that take/return functions
def apply_twice(func, value):
    return func(func(value))

def add_one(x):
    return x + 1

apply_twice(add_one, 5)  # 7

# Decorators (preview)
def my_decorator(func):
    def wrapper(*args, **kwargs):
        print("Before")
        result = func(*args, **kwargs)
        print("After")
        return result
    return wrapper

@my_decorator
def say_hello():
    print("Hello!")

say_hello()
# Before
# Hello!
# After
```

## Recursion

```python
def factorial(n: int) -> int:
    if n <= 1:
        return 1
    return n * factorial(n - 1)

def fibonacci(n: int) -> int:
    if n <= 1:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)

# Tail recursion optimization not in Python - use iteration for large n
```

## Best Practices

1. **Single Responsibility**: One function, one job
2. **Pure Functions**: No side effects, same input = same output
3. **Descriptive Names**: `calculate_tax` not `calc`
4. **Small Functions**: Aim for < 20 lines
5. **Type Hints**: Always use them
6. **Docstrings**: For public functions

## Exercises

1. Write a function that calculates the nth Fibonacci number iteratively
2. Create a function that takes a list and returns only unique elements (preserve order)
3. Write a decorator that times function execution
4. Implement a function that validates email addresses using regex
5. Create a higher-order function that retries a function up to N times

## Next Steps
Continue to [Module 5: Data Structures](05-data-structures.md)
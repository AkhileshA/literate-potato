# Module 2: Decorators & Generators (Intermediate)

## Learning Objectives
- Master decorator patterns
- Understand closures
- Write generators with yield
- Use itertools for composition

## Closures

A closure is a function that remembers its enclosing scope.

```python
def make_multiplier(factor: float):
    """Returns a function that multiplies by factor."""
    def multiplier(x: float) -> float:
        return x * factor  # captures 'factor'
    return multiplier

double = make_multiplier(2)
triple = make_multiplier(3)
double(5)   # 10
triple(5)   # 15

# Closures retain access to enclosing variables
def counter():
    count = 0
    def increment():
        nonlocal count
        count += 1
        return count
    return increment

c = counter()
c()  # 1
c()  # 2
```

## Basic Decorators

```python
# A decorator is just a function that takes a function and returns a function
def my_decorator(func):
    def wrapper(*args, **kwargs):
        print("Something is happening before the function is called.")
        result = func(*args, **kwargs)
        print("Something is happening after the function is called.")
        return result
    return wrapper

# Applying decorator
@my_decorator
def say_hello(name):
    return f"Hello, {name}!"

say_hello("Alice")
# Something is happening before...
# Something is happening after...
```

## Preserving Metadata with functools.wraps

```python
from functools import wraps

def my_decorator(func):
    @wraps(func)  # Preserves __name__, __doc__, etc.
    def wrapper(*args, **kwargs):
        """This is the wrapper docstring."""
        return func(*args, **kwargs)
    return wrapper

@my_decorator
def important_function():
    """This is the important function."""
    return "Done"

print(important_function.__name__)  # 'important_function' (without wraps: 'wrapper')
print(important_function.__doc__)   # 'This is the important function.'
```

## Decorators with Arguments

```python
from functools import wraps

def repeat(times: int):
    """Decorator factory - takes arguments, returns decorator."""
    def decorator(func):
        @wraps(func)
        def wrapper(*args, **kwargs):
            results = []
            for _ in range(times):
                results.append(func(*args, **kwargs))
            return results
        return wrapper
    return decorator

@repeat(3)
def greet(name: str) -> str:
    return f"Hello, {name}!"

greet("Alice")  # ['Hello, Alice!', 'Hello, Alice!', 'Hello, Alice!']
```

## Common Decorator Patterns

### Timing

```python
import time
from functools import wraps

def timer(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        start = time.perf_counter()
        result = func(*args, **kwargs)
        elapsed = time.perf_counter() - start
        print(f"{func.__name__} took {elapsed:.4f}s")
        return result
    return wrapper

@timer
def slow_function():
    time.sleep(0.5)
    return "Done"
```

### Logging

```python
import logging
from functools import wraps

logger = logging.getLogger(__name__)

def log_calls(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        logger.debug(f"Calling {func.__name__} with args={args}, kwargs={kwargs}")
        try:
            result = func(*args, **kwargs)
            logger.debug(f"{func.__name__} returned {result}")
            return result
        except Exception as e:
            logger.exception(f"{func.__name__} failed: {e}")
            raise
    return wrapper
```

### Retry

```python
import time
from functools import wraps

def retry(max_attempts: int = 3, delay: float = 1.0):
    def decorator(func):
        @wraps(func)
        def wrapper(*args, **kwargs):
            for attempt in range(max_attempts):
                try:
                    return func(*args, **kwargs)
                except Exception as e:
                    if attempt == max_attempts - 1:
                        raise
                    print(f"Attempt {attempt + 1} failed: {e}")
                    time.sleep(delay)
        return wrapper
    return decorator

@retry(max_attempts=3)
def flaky_network_call():
    import random
    if random.random() < 0.5:
        raise ConnectionError("Network error")
    return "Success"
```

### Cache / Memoization

```python
from functools import wraps

def memoize(func):
    """Simple memoization for single-argument functions."""
    cache = {}
    
    @wraps(func)
    def wrapper(arg):
        if arg not in cache:
            cache[arg] = func(arg)
        return cache[arg]
    return wrapper

@memoize
def fibonacci(n):
    if n <= 1:
        return n
    return fibonacci(n - 1) + fibonacci(n - 2)

# Better: use functools.lru_cache
from functools import lru_cache

@lru_cache(maxsize=128)
def expensive_operation(n):
    return n * n
```

### Validation

```python
from functools import wraps

def validate_positive(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        for arg in args:
            if isinstance(arg, (int, float)) and arg <= 0:
                raise ValueError(f"Argument must be positive, got {arg}")
        return func(*args, **kwargs)
    return wrapper

@validate_positive
def area(length: float, width: float) -> float:
    return length * width

# area(-5, 10)  # ValueError
```

### Class Decorators

```python
def singleton(cls):
    """Ensure only one instance of the class exists."""
    instances = {}
    
    @wraps(cls)
    def get_instance(*args, **kwargs):
        if cls not in instances:
            instances[cls] = cls(*args, **kwargs)
        return instances[cls]
    return get_instance

@singleton
class Database:
    def __init__(self):
        self.connections = 0

db1 = Database()
db2 = Database()
db1 is db2  # True
```

### Method Decorators

```python
class Calculator:
    @staticmethod
    def add(a, b):
        return a + b
    
    @classmethod
    def from_string(cls, s):
        parts = s.split(",")
        return cls(int(parts[0]), int(parts[1]))
```

## Generators

Generators produce values lazily, one at a time.

```python
# Generator function (uses yield)
def countdown(n: int):
    while n > 0:
        yield n
        n -= 1

# Not executed until iterated
gen = countdown(3)
next(gen)  # 3
next(gen)  # 2
next(gen)  # 1
# next(gen)  # StopIteration

# Or iterate directly
for x in countdown(3):
    print(x)
```

### Why Generators?

```python
# Memory efficient for large sequences
def fibonacci_gen(n: int):
    a, b = 0, 1
    for _ in range(n):
        yield a
        a, b = b, a + b

# Generate one billion fibonacci numbers? No memory issue
fib = fibonacci_gen(1_000_000_000)
next(fib)  # 0

# Without generators: would need to build huge list
def fibonacci_list(n: int):
    result = [0, 1]
    for i in range(2, n):
        result.append(result[-1] + result[-2])
    return result  # Builds entire list in memory
```

### Generator Expressions

```python
# Generator expression (parentheses, not brackets)
squares = (x ** 2 for x in range(10))
sum(squares)  # 285 (only one pass!)

# Chained generators - lazy processing
data = (x for x in range(100))
even = (x for x in data if x % 2 == 0)
squared = (x * x for x in even)
list(squared)
```

### Advanced Generator Features

```python
# Generator with yield from (delegation)
def flatten(nested):
    for sublist in nested:
        yield from sublist  # Yield each item in sublist

list(flatten([[1, 2], [3, 4], [5]]))  # [1, 2, 3, 4, 5]

# Sending values into generators
def accumulator():
    total = 0
    while True:
        value = yield total  # Receives value sent in
        if value is None:
            break
        total += value

gen = accumulator()
next(gen)       # 0 (start)
gen.send(10)    # 10
gen.send(20)    # 30

# Generator with return value
def bounded_generator(n):
    for i in range(n):
        if i == 5:
            return "stopped early"
        yield i

gen = bounded_generator(10)
list(gen)  # [0, 1, 2, 3, 4]
# Return value accessible via StopIteration.value
try:
    next(gen)
except StopIteration as e:
    print(e.value)  # "stopped early"
```

## The itertools Module

```python
import itertools

# Infinite iterators
itertools.count(10, 2)       # 10, 12, 14, ...
itertools.cycle("ABC")       # A, B, C, A, B, C, ...
itertools.repeat(5, 3)       # 5, 5, 5

# Finite iterators
itertools.chain([1, 2], [3, 4])    # 1, 2, 3, 4
itertools.product("AB", "12")       # (A,1), (A,2), (B,1), (B,2)
itertools.permutations("ABC", 2)    # All orderings
itertools.combinations("ABC", 2)    # AB, AC, BC

# Filtering
itertools.islice(range(10), 5)    # 0-4
itertools.takewhile(lambda x: x < 5, [1, 3, 5, 7, 9])  # 1, 3
itertools.dropwhile(lambda x: x < 5, [1, 3, 5, 7, 9])  # 5, 7, 9
itertools.filterfalse(lambda x: x % 2, range(10))      # even numbers

# Grouping
itertools.groupby("AAABBBCC")  # Groups consecutive keys

# zipping
itertools.zip_longest([1, 2], [3, 4, 5], fillvalue=0)  # (1,3), (2,4), (0,5)
```

## Practical Patterns

### Lazy Data Processing Pipeline

```python
import itertools

def read_lines(path):
    with open(path) as f:
        for line in f:
            yield line.strip()

def filter_comments(lines):
    for line in lines:
        if not line.startswith("#"):
            yield line

def parse_csv(lines):
    for line in lines:
        yield line.split(",")

def process_large_file(path):
    """Process file line-by-line without loading entire file."""
    lines = read_lines(path)
    lines = filter_comments(lines)
    rows = parse_csv(lines)
    for row in rows:
        yield [int(x) if x.isdigit() else x for x in row]

# Usage - memory efficient
for row in process_large_file("data.csv"):
    print(row)
```

### Infinite Streams with Early Termination

```python
def fibonacci_stream():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b

# Take first 10
list(itertools.islice(fibonacci_stream(), 10))
# [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]

# Take until condition
first_over_100 = itertools.takewhile(lambda x: x < 100, fibonacci_stream())
```

### Pipeline with map/filter

```python
data = range(100)
result = (
    map(lambda x: x * 2,
        filter(lambda x: x % 3 == 0,
            data)))
# Lazy: nothing computed until consumed
list(result)
```

## Exercises

1. Write a `@debug` decorator that prints function name, arguments, and result
2. Create a `@timeout` decorator that raises TimeoutError if execution takes too long
3. Build a decorator that caches results in memory (with expiry)
4. Write a generator that yields prime numbers indefinitely
5. Create a generator that reads a file in chunks
6. Use itertools to generate all permutations of a string
7. Write a `retry` decorator with exponential backoff

## Next Steps
Continue to [Module 3: Context Managers](03-context-managers.md)
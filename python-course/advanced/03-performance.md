# Module 3: Performance Optimization (Advanced)

## Learning Objectives
- Profile Python code effectively
- Optimize hot paths
- Use C extensions and compiled modules
- Apply memory optimization
- Leverage lazy evaluation

## Measure First, Optimize Second

```python
# Rule: Profile BEFORE optimizing.
# 90% of time is spent in 10% of code.
# Optimize the 10%.
```

## Profiling Tools

### cProfile

```bash
python -m cProfile -s cumtime my_script.py
```

```python
# Programmatic
import cProfile
import pstats

profiler = cProfile.Profile()
profiler.enable()

# Code to profile
slow_function()

profiler.disable()

stats = pstats.Stats(profiler)
stats.sort_stats("cumulative")
stats.print_stats(20)  # Top 20 functions
```

### Timing with timeit

```python
import timeit

# Measure execution time
timeit.timeit(
    "sum(range(100))",
    number=10000,  # Number of runs
)

# From function
def func():
    return sum(x * x for x in range(100))

timeit.timeit(func, number=10000)

# In notebook / REPL
# %timeit sum(range(100))
# %timeit -n 1000 -r 5 sum(range(100))
```

### line_profiler

```python
# pip install line_profiler

# @profile decorator (added by kernprof)
@profile
def expensive_function():
    data = []
    for i in range(1000):
        data.append(i ** 2)
    return sum(data)

# Run:
# kernprof -l -v my_script.py
# Shows line-by-line timing
```

### memory_profiler

```python
# pip install memory_profiler

@profile
def memory_intensive():
    big_list = [i for i in range(1_000_000)]
    big_dict = {i: i * 2 for i in range(1_000_000)}
    del big_list
    return big_dict

# Run:
# python -m memory_profiler my_script.py
```

## Optimization Techniques

### 1. Use Built-in Functions

```python
# Slow - manual implementation
def sum_list_manual(data):
    total = 0
    for x in data:
        total += x
    return total

# Fast - built-in (C implementation)
def sum_list_builtin(data):
    return sum(data)

# Built-ins are implemented in C - massively faster than Python loops
```

### 2. Use Comprehensions

```python
# Slow - loop with append
result = []
for x in range(1000):
    result.append(x ** 2)

# Fast - comprehension
result = [x ** 2 for x in range(1000)]

# Generator for large data
result = (x ** 2 for x in range(1000))  # Lazy - no memory for list
```

### 3. Avoid Attribute Lookup in Loops

```python
# Slow - attribute lookup each iteration
def process(data):
    result = []
    append = result.append  # Cache it!
    for item in data:
        append(item * 2)
    return result

# Slow - repeated module attribute access
import math
def slow():
    result = []
    for i in range(1000):
        result.append(math.sqrt(i))  # Lookup math.sqrt each time

# Fast - cache the function
def fast():
    sqrt = math.sqrt  # Local reference
    result = []
    for i in range(1000):
        result.append(sqrt(i))
```

### 4. Use `in` for Membership

```python
# Sets/dicts have O(1) membership
# Lists have O(n)

data = list(range(1_000_000))
data_set = set(data)

# Slow: 5000 in data          # O(n) - scans list
# Fast: 5000 in data_set      # O(1)
```

### 5. String Concatenation

```python
# Slow - creates new string each time
def slow_concat(items):
    result = ""
    for item in items:
        result += item  # O(n^2) time!

# Fast - join
def fast_join(items):
    return "".join(items)

# f-strings for formatting
name = "Alice"
age = 30
# f"{name} is {age}" - fastest
# WARNING: "{} is {}".format(name, age) - slower
# "%s is %d" % (name, age) - slowest
```

### 6. Localize Globals

```python
# Global lookups are slower than local lookups
# Pass values as parameters or copy to local

def using_global():
    return MY_GLOBAL + 1

def using_local(my_global):
    return my_global + 1
```

### 7. Use `__slots__`

```python
# Reduces memory for many instances
class Point:
    __slots__ = ("x", "y")  # No __dict__ per instance
    def __init__(self, x, y):
        self.x = x
        self.y = y
```

### 8. Batch Operations

```python
# Database: batch inserts instead of individual
# I/O: read in chunks instead of line-by-line
# Network: batch requests instead of individual
```

### 9. Caching and Memoization

```python
from functools import lru_cache

@lru_cache(maxsize=128)
def fib(n):
    if n < 2:
        return n
    return fib(n - 1) + fib(n - 2)

# 100x speedup for recursive algorithms

# LRU cache for expensive computations
@lru_cache(maxsize=1000)
def expensive(x, y):
    return x * y + hash((x, y))
```

### 10. Use the Right Data Structure

```python
# deque for queue operations
from collections import deque
# list.pop(0) is O(n); deque.popleft() is O(1)

# Counter for counting
from collections import Counter
# Manual counting in loop is slower

# defaultdict for grouping
from collections import defaultdict
```

## NumPy for Numeric Computation

```python
import numpy as np

# Slow - pure Python loops
def compute_slow(values):
    result = []
    for v in values:
        result.append(v ** 2 + v * 3)
    return result

# Fast - vectorized NumPy
def compute_fast(values):
    arr = np.array(values)
    return arr ** 2 + arr * 3

# Vectorization replaces loops with C-level operations
# 100x speedup for numeric-heavy code
```

## Numba (JIT Compilation)

```python
# pip install numba

from numba import jit

# JIT-compiled to machine code
@jit(nopython=True)
def compute(n):
    total = 0
    for i in range(n):
        total += i * i
    return total

# First call compiles, subsequent calls run at C speed
compute(10_000_000)
```

## Cython

```python
# .pyx file
# def cython_function(double[:] arr):
#     cdef double total = 0
#     cdef int i
#     for i in range(arr.shape[0]):
#         total += arr[i] ** 2
#     return total

# Compile with setup.py, import as module
# Type annotations give 10-100x speedups
```

## Lazy Evaluation

```python
# Generators - compute on demand
def read_large_file(filepath):
    with open(filepath) as f:
        for line in f:
            yield line  # One line in memory at a time

# vs loading entire file
def read_all(filepath):
    with open(filepath) as f:
        return f.readlines()  # Whole file in memory
```

## Practical Profiling Workflow

```python
# Step 1: Profile to find hot spots
# Step 2: Focus optimization on hot paths
# Step 3: Optimize and re-profile
# Step 4: Repeat until good enough

import cProfile
import pstats
import io


def profile_function(func, *args, **kwargs):
    """Profile a function and return stats."""
    profiler = cProfile.Profile()
    profiler.enable()
    result = func(*args, **kwargs)
    profiler.disable()
    
    s = io.StringIO()
    ps = pstats.Stats(profiler, stream=s).sort_stats("cumulative")
    ps.print_stats(10)
    print(s.getvalue())
    return result


# Find the real bottleneck
# profile_function(process_all_data, dataset)
```

## Micro-optimizations That Matter

```python
# 1. Boolean check order (cheap first)
if item and expensive_check(item):  # Short-circuit
    pass

# 2. Local variable binding
def process(items):
    append = items.append
    for x in range(1000):
        append(x)

# 3. Choose smallest container
# set for membership, dict for lookup, list for iteration

# 4. Early exit
def is_valid(data):
    if not data:
        return False  # Quick reject
    if len(data) > MAX_SIZE:
        return False
    return True

# 5. Use map/filter with builtins
# list(map(str.upper, words)) - C-level loop
```

## Performance Comparison Table

```python
# Operations (approximate relative speed)
# Fastest to slowest:
# 1. Built-in functions (sum, len, min, max)
# 2. List comprehensions
# 3. Generator expressions (memory efficient)
# 4. map/filter
# 5. for loops
# 6. while loops
# 7. Recursion

# These differences matter at 10^6+ iterations
# At small scale, readability wins
```

## Memory Optimization

```python
# 1. Avoid building large lists
# Generator
nums = (i for i in range(10_000_000))  # O(1) memory
# List
nums = [i for i in range(10_000_000)]  # 80MB

# 2. Use array module for numeric data
from array import array
# array('i') uses 4 bytes/int vs 28+ bytes for Python int in list

# 3. Reuse objects
# Object pools for frequently created objects

# 4. Delete unused
del large_object
import gc
gc.collect()  # Manual GC (usually not needed)

# 5. Use smaller data types
# struct.pack for packed binary data
```

## When to Optimize vs When Not

```python
# DO optimize:
# - Hot paths in production (called millions of times)
# - Known bottlenecks (profiled!)
# - Memory issues (OOM errors)
# - Database/network bottlenecks

# DON'T optimize:
# - Prematurely (before profiling)
# - Code that runs rarely
# - At the expense of readability
# - Without benchmarks to verify improvement
```

## Best Practices

1. **Profile before optimizing** - measure, don't guess
2. **Optimize the algorithm first** - O(n^2) -> O(n log n) beats micro-opts
3. **Use built-ins and stdlib** - they're C-optimized
4. **Vectorize numeric code** with NumPy
5. **Benchmark your changes** - verify real improvement
6. **Keep code readable** - only optimize hot paths
7. **Document performance decisions**

## Exercises

1. Profile a recursive function and optimize with memoization
2. Compare list comprehension vs generator memory usage
3. Use NumPy to vectorize a slow numeric loop and measure speedup
4. Find the bottleneck in a string-processing function with line_profiler
5. Implement a simple cache and measure performance improvement
6. Compare membership lookup speed: list vs set vs dict

## Next Steps
Continue to [Module 4: C Extensions](04-c-extensions.md)
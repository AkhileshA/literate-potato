# Module 5: Data Structures

## Learning Objectives
- Understand when to use each data structure
- Master list and dict operations
- Learn advanced techniques (defaultdict, Counter, etc.)
- Understand the collections module

## Choosing the Right Structure

| Structure | Ordered | Mutable | Duplicates | Lookup | Use Case |
|-----------|---------|---------|------------|--------|----------|
| `list` | Yes | Yes | Yes | O(n) index | Sequences, order matters |
| `tuple` | Yes | No | Yes | O(n) index | Fixed data, dict keys |
| `set` | No | Yes | No | O(1) | Uniqueness, membership |
| `dict` | Yes | Yes | Keys | O(1) key | Key-value lookups |

## Lists in Depth

```python
# Building lists
numbers = list(range(10))
zeros = [0] * 5
nested = [[1, 2], [3, 4]]

# Slicing (creates new list)
nums = [0, 1, 2, 3, 4, 5]
nums[1:4]      # [1, 2, 3]
nums[::-1]     # [5, 4, 3, 2, 1, 0]
nums[::2]      # [0, 2, 4]

# Slicing with assignment
nums[1:3] = [20, 30]
# [0, 20, 30, 3, 4, 5]

# Common operations
len(nums), max(nums), min(nums), sum(nums)
nums.count(2)        # count occurrences
nums.index(2)        # first index

# List as stack
stack = []
stack.append(1)   # push
stack.pop()       # pop

# List as queue (use deque for efficiency)
from collections import deque
queue = deque([1, 2, 3])
queue.append(4)   # enqueue
queue.popleft()   # dequeue
```

## Dicts in Depth

```python
# dict.fromkeys
keys = ["a", "b", "c"]
d = dict.fromkeys(keys, 0)  # {'a': 0, 'b': 0, 'c': 0}

# setdefault (get value or set default)
d = {}
d.setdefault("count", 0)   # sets to 0
d["count"] += 1

# get with default
d.get("missing", "default")

# Safe access with nested dicts
person = {"address": {"city": "NYC"}}
person.get("address", {}).get("city", "Unknown")

# Merge dicts (3.9+)
a = {"x": 1}
b = {"y": 2}
merged = a | b  # {'x': 1, 'y': 2}

# Unpacking merge (3.5+)
merged = {**a, **b}
```

## defaultdict (from collections)

```python
from collections import defaultdict

# Grouping
words = ["apple", "banana", "apricot", "blueberry"]
by_first_letter = defaultdict(list)
for word in words:
    by_first_letter[word[0]].append(word)
# {'a': ['apple', 'apricot'], 'b': ['banana', 'blueberry']}

# Counting
counts = defaultdict(int)
for word in words:
    counts[word[0]] += 1

# Nested defaultdict for multi-level data
nested = defaultdict(lambda: defaultdict(list))
nested["2024"]["sales"].append(100)
```

## Counter (from collections)

```python
from collections import Counter

# Counting occurrences
sentence = "the quick brown fox jumps over the lazy dog"
counter = Counter(sentence.split())
# Counter({'the': 2, 'quick': 1, 'brown': 1, ...})

# Most common
counter.most_common(2)  # [('the', 2), ('quick', 1)]

# Counter arithmetic
c1 = Counter(a=3, b=1)
c2 = Counter(a=1, b=2)
c1 + c2  # Counter({'a': 4, 'b': 3})
c1 - c2  # Counter({'a': 2})

# Update and subtract
counter.update(["fox", "dog"])  # adds
counter.subtract(["dog"])        # subtracts (can go negative)

# Elements
sorted(counter.elements())
```

## namedtuple (from collections)

```python
from collections import namedtuple

# Define
Point = namedtuple("Point", ["x", "y"])
p = Point(10, 20)

# Access
p.x        # 10
p.y        # 20
p[0]       # 10 (indexable like tuple)
x, y = p   # unpackable

# Defaults (3.7+)
Person = namedtuple("Person", "name age job", defaults=["Unknown"])
p2 = Person("Alice", 30)  # job defaults to "Unknown"

# _replace (immutability pattern)
p3 = p._replace(x=100)  # Point(x=100, y=20)

# As dict
p._asdict()  # {'x': 10, 'y': 20}
```

## deque (from collections)

```python
from collections import deque

# Double-ended queue
d = deque([1, 2, 3])
d.append(4)         # right
d.appendleft(0)     # left
d.pop()             # right
d.popleft()         # left

# Rotate (efficient)
d.rotate(1)   # right shift
d.rotate(-1)  # left shift

# Bounded deque (circular buffer)
bounded = deque(maxlen=3)
for i in range(5):
    bounded.append(i)
# deque([2, 3, 4], maxlen=3)
```

## Priority Queue

```python
import heapq

heap = []
heapq.heappush(heap, 5)
heapq.heappush(heap, 2)
heapq.heappush(heap, 8)
heapq.heappop(heap)  # 2 (smallest)

# Or use PriorityQueue (thread-safe)
from queue import PriorityQueue
pq = PriorityQueue()
pq.put((2, "medium"))
pq.put((1, "high"))
pq.put((3, "low"))
pq.get()  # (1, 'high')

# heapq with tuples
tasks = []
heapq.heappush(tasks, (3, "low_priority"))
heapq.heappush(tasks, (1, "high_priority"))
heapq.heappush(tasks, (2, "medium_priority"))
while tasks:
    priority, task = heapq.heappop(tasks)
    print(f"{priority}: {task}")
```

## The `array` module (for numeric data)

```python
from array import array

# More memory efficient than lists for numeric data
arr = array("i", [1, 2, 3, 4])  # signed int
arr.append(5)
arr[0]  # 1
```

## Practical Patterns

### Data Transformation Pipeline

```python
raw_data = [
    {"name": "Alice", "age": 30},
    {"name": "Bob", "age": 25},
    {"name": "Alice", "age": 31},
]

# Group by name
from collections import defaultdict
by_name = defaultdict(list)
for entry in raw_data:
    by_name[entry["name"]].append(entry["age"])
```

### Caching with dict

```python
from functools import lru_cache

@lru_cache(maxsize=128)
def expensive_computation(n: int) -> int:
    """Memoization built into functools."""
    return n * 100
```

### Data Frame (list of dicts)

```python
records = [
    {"id": 1, "name": "A", "score": 95},
    {"id": 2, "name": "B", "score": 88},
    {"id": 3, "name": "C", "score": 72},
]

# Sort by score
records.sort(key=lambda r: r["score"], reverse=True)

# Filter
top_scorers = [r for r in records if r["score"] >= 90]
```

## Performance Considerations

```python
# Slow: list membership for large data
data = list(range(100_000))
100_000 in data  # O(n)

# Fast: set membership
data_set = set(data)
100_000 in data_set  # O(1)

# Slow: building list in loop
result = []
for i in range(1000):
    result.append(i ** 2)

# Fast: comprehension
result = [i ** 2 for i in range(1000)]
```

## Exercises

1. Use Counter to find the most frequent word in a text
2. Create a defaultdict that groups numbers by their parity (even/odd)
3. Build a namedtuple for representing a book and use it in a list
4. Implement a cache dictionary with get/set that handles missing keys
5. Use heapq to find the 3 largest numbers in a list
6. Given two lists, create a dict mapping elements to their index

## Next Steps
Continue to [Module 6: File I/O](06-file-io.md)
# Module 2: Variables & Data Types

## Learning Objectives
- Understand variables and assignment
- Learn Python's built-in data types
- Practice type conversion
- Work with string formatting

## Variables

Variables are references to objects in memory.

```python
# Assignment
name = "Alice"
age = 30
height = 5.6
is_student = True

# Multiple assignment
x, y, z = 1, 2, 3
a = b = c = 0

# Naming rules
# - Start with letter or underscore
# - Can contain letters, numbers, underscores
# - Case sensitive
# - Cannot use keywords (if, for, class, etc.)

# Convention: snake_case for variables
user_name = "Bob"
user_age = 25
```

## Built-in Data Types

### Numeric Types

```python
# Integers (unlimited precision)
count = 42
negative = -10
large = 1_000_000_000  # Underscores for readability

# Floats
price = 19.99
scientific = 1.5e-4  # 0.00015

# Complex numbers
impedance = 3 + 4j

# Booleans (subclass of int)
is_active = True
is_deleted = False
# True == 1, False == 0
```

### Strings

```python
# Single, double, triple quotes
single = 'Hello'
double = "World"
multi = """Line 1
Line 2
Line 3"""

# Escape sequences
tabbed = "\tIndented"
newline = "Line 1\nLine 2"
raw = r"C:\Users\name"  # Raw string (no escaping)

# String operations
greeting = "Hello" + " " + "World"  # Concatenation
repeated = "Ha" * 3  # "HaHaHa"
length = len(greeting)  # 11

# Indexing & slicing
text = "Python"
text[0]      # 'P'
text[-1]     # 'n'
text[0:3]    # 'Pyt'
text[:3]     # 'Pyt'
text[3:]     # 'hon'
text[::2]    # 'Pto' (every 2nd char)
text[::-1]   # 'nohtyP' (reversed)
```

### String Methods

```python
text = "  Hello World  "

text.strip()        # "Hello World"
text.lstrip()       # "Hello World  "
text.rstrip()       # "  Hello World"
text.upper()        # "  HELLO WORLD  "
text.lower()        # "  hello world  "
text.title()        # "  Hello World  "
text.replace("World", "Python")  # "  Hello Python  "
text.split()        # ["Hello", "World"]
",".join(["a", "b", "c"])  # "a,b,c"
text.startswith("He")  # False (has spaces)
text.endswith("ld")    # False
```

### String Formatting

```python
name = "Alice"
age = 30

# f-strings (Python 3.6+) - RECOMMENDED
f"Name: {name}, Age: {age}"
f"Next year: {age + 1}"
f"Pi: {3.14159:.2f}"  # "Pi: 3.14"

# .format() method
"Name: {}, Age: {}".format(name, age)
"Name: {n}, Age: {a}".format(n=name, a=age)

# % formatting (legacy)
"Name: %s, Age: %d" % (name, age)
```

### Collections

#### Lists (Mutable, Ordered)

```python
fruits = ["apple", "banana", "cherry"]
numbers = [1, 2, 3, 4, 5]
mixed = [1, "two", 3.0, True]

# Access
fruits[0]      # "apple"
fruits[-1]     # "cherry"

# Slicing
fruits[1:3]    # ["banana", "cherry"]

# Modification
fruits[0] = "avocado"
fruits.append("date")
fruits.insert(1, "blueberry")
fruits.extend(["elderberry", "fig"])
fruits.remove("banana")
popped = fruits.pop()  # Removes and returns last
fruits.pop(0)          # Removes first

# Other operations
len(fruits)
"apple" in fruits
fruits.index("cherry")
fruits.count("apple")
fruits.sort()
fruits.reverse()
sorted_fruits = sorted(fruits)  # New list
```

#### Tuples (Immutable, Ordered)

```python
coordinates = (10, 20)
person = ("Alice", 30, "Engineer")

# Single element tuple needs comma
single = (42,)

# Unpacking
x, y = coordinates
name, age, job = person

# Tuple methods
coordinates.index(10)
coordinates.count(20)
```

#### Sets (Unique, Unordered)

```python
unique_nums = {1, 2, 3, 3, 2}  # {1, 2, 3}
empty_set = set()  # {} creates empty dict!

# Operations
unique_nums.add(4)
unique_nums.remove(2)
unique_nums.discard(10)  # No error if missing

# Set operations
a = {1, 2, 3}
b = {3, 4, 5}
a | b   # Union: {1, 2, 3, 4, 5}
a & b   # Intersection: {3}
a - b   # Difference: {1, 2}
a ^ b   # Symmetric difference: {1, 2, 4, 5}
```

#### Dictionaries (Key-Value, Ordered since 3.7)

```python
person = {
    "name": "Alice",
    "age": 30,
    "skills": ["Python", "SQL"]
}

# Access
person["name"]           # "Alice" (KeyError if missing)
person.get("email")      # None (no error)
person.get("email", "N/A")  # "N/A"

# Modification
person["email"] = "alice@example.com"
person.update({"city": "NYC", "age": 31})
del person["age"]

# Iteration
for key in person:
    print(key, person[key])

for key, value in person.items():
    print(key, value)

# Dictionary methods
person.keys()
person.values()
person.items()
```

## Type Conversion

```python
# Explicit conversion
int("42")           # 42
float("3.14")       # 3.14
str(42)             # "42"
bool(1)             # True
bool(0)             # False
bool("")            # False
bool("hello")       # True

# List/tuple/set conversion
list("abc")         # ['a', 'b', 'c']
tuple([1, 2, 3])    # (1, 2, 3)
set([1, 2, 2, 3])   # {1, 2, 3}

# Dict from pairs
dict([("a", 1), ("b", 2)])  # {"a": 1, "b": 2}
```

## Type Checking

```python
type(42)           # <class 'int'>
isinstance(42, int)  # True
isinstance("hi", (str, int))  # True

# Type hints (Python 3.5+)
name: str = "Alice"
age: int = 30
scores: list[int] = [90, 85, 95]
```

## Exercises

1. Create variables for your name, age, height, and student status
2. Create a list of your 5 favorite movies
3. Create a tuple with your birth date (year, month, day)
4. Create a set of unique letters in your name
5. Create a dictionary with your profile info
6. Practice string formatting with f-strings
7. Convert between types: string to int, int to float, list to tuple

## Next Steps
Continue to [Module 3: Control Flow](03-control-flow.md)
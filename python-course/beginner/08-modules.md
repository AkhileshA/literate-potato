# Module 8: Modules & Packages

## Learning Objectives
- Import and use modules
- Create your own modules and packages
- Understand the import system
- Manage dependencies

## What are Modules?

A module is just a Python file (`.py`) that can be imported.

```python
# mymodule.py
def greet(name: str) -> str:
    return f"Hello, {name}!"

PI = 3.14159
```

```python
# main.py
import mymodule

print(mymodule.greet("Alice"))  # Hello, Alice!
print(mymodule.PI)              # 3.14159
```

## Import Styles

```python
# Full import
import math
math.sqrt(16)  # 4.0

# Import specific
from math import sqrt, pi
sqrt(16), pi

# Alias
import numpy as np
import pandas as pd

# Import all (avoid - pollutes namespace)
from math import *  # NOT recommended

# Multiple imports
import os, sys, json  # works but less readable
```

## The `if __name__ == "__main__"` Pattern

```python
# mymodule.py
def main():
    print("Running as main")
    ...

if __name__ == "__main__":
    main()

# When imported: __name__ = "mymodule", main() NOT called
# When run directly: __name__ = "__main__", main() called
```

## Package Structure

```
mypackage/
├── __init__.py          # Marks as package, controls exports
├── module_a.py
├── module_b.py
└── subpackage/
    ├── __init__.py
    └── module_c.py
```

```text
# Standard Python project layout
project/
├── src/
│   └── mypackage/
│       ├── __init__.py
│       ├── core.py
│       └── utils.py
├── tests/
│   └── test_core.py
├── pyproject.toml
├── requirements.txt
└── README.md
```

## Creating a Package

```python
# __init__.py
from .core import Calculator
from .utils import format_number

__all__ = ["Calculator", "format_number"]
__version__ = "1.0.0"
```

```python
# mypackage/core.py
class Calculator:
    def add(self, a, b):
        return a + b
```

```python
# mypackage/utils.py
def format_number(n: float) -> str:
    return f"{n:,.2f}"
```

### Usage

```python
# Different import approaches
import mypackage
mypackage.Calculator()

from mypackage import Calculator
Calculator()

from mypackage.core import Calculator
Calculator()

from mypackage import *  # Only exports __all__
```

## The Import System

```python
import sys
print(sys.path)  # List of directories Python searches

# sys.path includes:
# 1. Current directory (or script directory)
# 2. PYTHONPATH env var
# 3. Installed packages (site-packages)

# Check import location
import math
print(math.__file__)  # Path to the module
```

## Standard Library Highlights

```python
# os - operating system interface
import os
os.getcwd()          # current dir
os.environ           # environment variables
os.name              # 'posix' or 'nt'

# sys - system-specific
import sys
sys.version          # Python version
sys.platform         # 'darwin', 'linux', 'win32'
sys.argv             # command line arguments

# datetime
from datetime import datetime, date, timedelta
now = datetime.now()
today = date.today()
delta = timedelta(days=7)
future = now + delta

# re - regular expressions
import re
re.search(r"\d+", "Order 123")     # match
re.findall(r"\d+", "a1 b22 c333")  # ['1', '22', '333']
re.sub(r"\d+", "X", "abc123")      # 'abcX'

# random
import random
random.random()      # [0.0, 1.0)
random.randint(1, 100)
random.choice(["a", "b", "c"])
random.shuffle([1, 2, 3])

# math
import math
math.pi, math.e
math.floor(3.7), math.ceil(3.2)
math.pow(2, 10), math.log(100, 10)
math.sqrt(16), math.fabs(-5)

# json, csv, sqlite3, argparse, logging, ...
```

## Third-Party Packages

```bash
# Install
pip install requests pandas flask
```

```text
# Common packages
requests       # HTTP client
pandas         # data analysis
numpy          # numerical computing
flask/fastapi  # web frameworks
pytest         # testing
rich           # beautiful terminal output
click          # CLI building
```

## Relative Imports

```python
# Inside a package
# mypackage/subpackage/module_c.py

# Absolute imports (recommended)
from mypackage.core import Calculator
from mypackage.subpackage import helper

# Relative imports (use inside package)
from .core import Calculator        # same level
from ..utils import format_number   # parent level
from .subpackage import helper      # subpackage
```

## Module Caching

```python
# Modules are imported once and cached
import sys
import mymodule
sys.modules["mymodule"]  # The cached module

# Reload (rarely needed)
import importlib
importlib.reload(mymodule)
```

## Dependency Management

### requirements.txt
```txt
requests==2.31.0
pandas>=2.0,<3.0
flask~=3.0.0
```

### pyproject.toml (modern approach)
```toml
[build-system]
requires = ["setuptools>=61"]
build-backend = "setuptools.build_meta"

[project]
name = "mypackage"
version = "1.0.0"
requires-python = ">=3.10"
dependencies = [
    "requests>=2.31",
    "click>=8.0",
]

[project.optional-dependencies]
dev = [
    "pytest",
    "ruff",
]
```

## Practical Example: Structured Project

```python
# src/calculator/__init__.py
from .core import Calculator, CalculatorError
from .utils import round_to

__all__ = ["Calculator", "CalculatorError", "round_to"]
__version__ = "1.0.0"
```

```python
# src/calculator/core.py
class CalculatorError(Exception):
    pass

class Calculator:
    def divide(self, a: float, b: float) -> float:
        if b == 0:
            raise CalculatorError("Division by zero")
        return a / b
```

```python
# tests/test_calculator.py
from calculator import Calculator, CalculatorError
import pytest

def test_divide():
    calc = Calculator()
    assert calc.divide(10, 2) == 5

def test_divide_by_zero():
    calc = Calculator()
    with pytest.raises(CalculatorError):
        calc.divide(1, 0)
```

## Exercises

1. Create a `mystring` package with modules for `case` (uppercase/lowercase) and `trim` (whitespace handling)
2. Write a program that uses `os`, `sys`, `datetime`, and `random` together
3. Create a package with a subpackage and test relative imports
4. Build a package that reads environment variables safely with defaults
5. Create an `__init__.py` that exposes a clean public API with `__all__`

## Next Steps

 **Congratulations! You've completed the Beginner Level!**

Continue to:
- [Intermediate Level: Module 1 - OOP](../intermediate/01-oop.md)
- Or jump to [Project 1: CLI Todo App](../projects/01-cli-todo.md)
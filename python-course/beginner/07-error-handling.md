# Module 7: Error Handling

## Learning Objectives
- Understand Python's exception hierarchy
- Use try/except/else/finally properly
- Create custom exceptions
- Implement robust error handling strategies

## The Exception Hierarchy

```
BaseException
 ├── SystemExit
 ├── KeyboardInterrupt
 ├── GeneratorExit
 └── Exception
      ├── ArithmeticError
      │    ├── ZeroDivisionError
      │    └── OverflowError
      ├── LookupError
      │    ├── IndexError
      │    ├── KeyError
      │    └── ...
      ├── OSError
      │    ├── FileNotFoundError
      │    ├── PermissionError
      │    └── ...
      ├── ValueError
      ├── TypeError
      ├── RuntimeError
      ├── StopIteration
      └── ...
```

**Rule**: Always catch `Exception` (or specific), never `BaseException` unless re-raising.

## Basic Error Handling

```python
try:
    result = 10 / int("5")
    print(result)
except ZeroDivisionError:
    print("Cannot divide by zero")
except ValueError:
    print("Invalid number format")
except TypeError:
    print("Wrong type")
```

## Multi-Exception Handling

```python
# Catch multiple in one block
try:
    data = int(input("Enter a number: "))
except (ValueError, TypeError) as e:
    print(f"Invalid input: {e}")

# Tuple with different handling
try:
    ...
except (ValueError, KeyError) as e:
    # Log and handle both
    logger.exception("Data validation failed")

# Separate handlers
try:
    ...
except ValueError:
    handle_value_error()
except TypeError:
    handle_type_error()
```

## Exception Object

```python
try:
    result = 1 / 0
except ZeroDivisionError as e:
    print(f"Error message: {e}")       # division by zero
    print(f"Args: {e.args}")           # ('division by zero',)
    print(type(e).__name__)            # ZeroDivisionError
    print(f"String: {str(e)}")
```

## else and finally

```python
# else: runs if no exception
try:
    file = open("data.txt")
except FileNotFoundError:
    print("File not found")
else:
    print("File opened successfully")  # only if no exception
    file.close()

# finally: ALWAYS runs
def read_file(path):
    try:
        with open(path) as f:
            return f.read()
    except FileNotFoundError:
        print("File not found")
    finally:
        print("Cleanup always happens")  # runs even on return/raise

# Common pattern: cleanup resources
conn = None
try:
    conn = connect_db()
    conn.execute("SELECT * FROM users")
except DBError as e:
    logger.error(f"DB error: {e}")
finally:
    if conn:
        conn.close()
```

## Raising Exceptions

```python
# Basic raise
raise ValueError("Invalid value")

# Re-raise
def process():
    try:
        risky_operation()
    except ValueError:
        logger.error("Caught in process")
        raise  # re-raise same exception

# Chaining exceptions
try:
    try:
        1 / 0
    except ZeroDivisionError as e:
        raise RuntimeError("Math failed") from e
except RuntimeError as e:
    print(f"Main error: {e}")
    print(f"Caused by: {e.__cause__}")  # the original

# Suppress chaining
raise RuntimeError("New error") from None
```

## Custom Exceptions

```python
class AppError(Exception):
    """Base exception for the application."""
    pass

class ValidationError(AppError):
    def __init__(self, field: str, message: str):
        self.field = field
        self.message = message
        super().__init__(f"{field}: {message}")

class NotFoundError(AppError):
    pass

class AuthError(AppError):
    pass

# Usage
def get_user(user_id: int) -> dict:
    user = db.query(f"SELECT * FROM users WHERE id = {user_id}")
    if not user:
        raise NotFoundError(f"User {user_id} not found")
    return user

def create_user(data: dict) -> dict:
    if "email" not in data or "@" not in data["email"]:
        raise ValidationError("email", "Invalid email address")
    ...
```

## Exception Hierarchy Design

```python
class Error(Exception):      # top-level
    pass

class InputError(Error):     # subcategory
    pass

class ConfigError(Error):    # another subcategory
    pass

# Catch-all at top level
try:
    main()
except Error:
    print("Application error occurred")
```

## Exception Groups (Python 3.11+)

```python
# Raise multiple exceptions at once
errors = [
    ValueError("bad value 1"),
    TypeError("bad type 2"),
]
try:
    raise ExceptionGroup("Multiple failures", errors)
except* ValueError as eg:
    print("Got ValueErrors:", eg.exceptions)
except* TypeError as eg:
    print("Got TypeErrors:", eg.exceptions)
```

## Practical Error Handling Patterns

### Retry Pattern

```python
import time
from typing import Callable, TypeVar

T = TypeVar("T")

def retry(func: Callable[[], T], retries: int = 3, delay: float = 1.0) -> T:
    """Retry a function on failure."""
    for attempt in range(retries):
        try:
            return func()
        except Exception as e:
            if attempt == retries - 1:
                raise
            print(f"Attempt {attempt + 1} failed: {e}")
            time.sleep(delay * (attempt + 1))
```

### Exception-to-Result Pattern

```python
from typing import Union

def safe_divide(a: float, b: float) -> Union[float, None]:
    """Return None instead of raising."""
    try:
        return a / b
    except ZeroDivisionError:
        return None

# Result tuple pattern
def parse_int(value: str) -> tuple[int | None, str | None]:
    """Return (result, error) tuple."""
    try:
        return int(value), None
    except ValueError as e:
        return None, str(e)
```

### Logging Pattern

```python
import logging

logger = logging.getLogger(__name__)

def risky_operation():
    try:
        ...
    except KeyError as e:
        logger.error(f"Missing key: {e}", exc_info=True)
        raise
    except Exception:
        logger.exception("Unexpected error")  # includes traceback
        raise
```

## Best Practices

1. **Be Specific**: Catch exact exceptions, not `Exception` when possible
2. **Don't Swallow**: Never `except: pass` silently (at least log)
3. **Catch at Boundaries**: Let errors propagate to top-level handler
4. **Fail Fast**: Validate inputs early
5. **Use Custom Exceptions**: Makes error handling clear
6. **Include Context**: Add helpful info to error messages
7. **Document Raises**: Use docstrings for documented exceptions

## Anti-patterns to Avoid

```python
# Bare except - catches everything including KeyboardInterrupt
try:
    ...
except:
    pass

# Swallowing exceptions silently
try:
    risky()
except Exception:
    pass  # NEVER do this

# Catching and not re-raising when you can't handle
try:
    process()
except Exception:
    # Can't do anything meaningful
    pass

# Too broad
try:
    do_stuff()
except Exception as e:
    # Loses the specific type
    handle_generically(e)
```

## Exercises

1. Create a custom exception hierarchy for a banking app
2. Write a function that validates user input and raises specific errors
3. Implement retry logic with exponential backoff
4. Create a safe `float()` that returns a default on failure
5. Build a program that catches and logs all errors in a loop without stopping

## Next Steps
Continue to [Module 8: Modules & Packages](08-modules.md)
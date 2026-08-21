# Module 3: Context Managers (Intermediate)

## Learning Objectives
- Understand the `with` statement protocol
- Implement custom context managers
- Use `contextlib` utilities
- Handle resources safely

## The `with` Statement

```python
# Automatically closes file even on exceptions
with open("data.txt", "r") as f:
    content = f.read()
# File closed here, even if an exception occurred

# Multiple context managers
with open("input.txt", "r") as infile, open("output.txt", "w") as outfile:
    outfile.write(infile.read())
```

## The Context Manager Protocol

```python
# Two methods:
# __enter__ - called on entry, return value bound to 'as'
# __exit__  - called on exit, handles exceptions

class FileManager:
    def __init__(self, filename: str, mode: str):
        self.filename = filename
        self.mode = mode
        self.file = None
    
    def __enter__(self):
        print("Opening file...")
        self.file = open(self.filename, self.mode)
        return self.file  # Bound to 'as'
    
    def __exit__(self, exc_type, exc_val, exc_tb):
        print("Closing file...")
        if self.file:
            self.file.close()
        # Return False/None to propagate exceptions
        # Return True to suppress exceptions
        return False

# Usage
with FileManager("data.txt", "r") as f:
    print(f.read())
```

## Exception Handling in __exit__

```python
class Resource:
    def __enter__(self):
        print("Acquiring resource")
        return self
    
    def __exit__(self, exc_type, exc_val, exc_tb):
        print("Releasing resource")
        if exc_type:
            print(f"An exception occurred: {exc_val}")
        # Return True to suppress the exception
        return False  # Let exception propagate

# Exception propagated (return False)
try:
    with Resource():
        raise ValueError("Something went wrong")
except ValueError:
    print("Caught outside")

# Exception suppressed (return True)
class SuppressAll:
    def __enter__(self):
        return self
    
    def __exit__(self, exc_type, exc_val, exc_tb):
        return True  # Swallows all exceptions

with SuppressAll():
    raise ValueError("This will be silently ignored")
```

## contextlib.contextmanager (Recommended)

```python
from contextlib import contextmanager

@contextmanager
def managed_resource(name: str):
    """Yield control to the with block."""
    print(f"Acquiring {name}")
    resource = {"name": name, "status": "active"}
    try:
        yield resource  # Yield the resource
    finally:
        print(f"Releasing {name}")
        resource["status"] = "released"

# Usage
with managed_resource("connection") as conn:
    print(conn)  # {'name': 'connection', 'status': 'active'}
# Releasing connection
```

### Timer Context Manager

```python
import time
from contextlib import contextmanager

@contextmanager
def timed(label: str = "operation"):
    start = time.perf_counter()
    try:
        yield
    finally:
        elapsed = time.perf_counter() - start
        print(f"{label} took {elapsed:.4f}s")

with timed("database query"):
    time.sleep(0.5)
```

### Database Transaction

```python
from contextlib import contextmanager

@contextmanager
def transaction(connection):
    """Commit on success, rollback on failure."""
    try:
        yield connection
        connection.commit()
    except Exception:
        connection.rollback()
        raise

# Usage
with transaction(db_conn) as conn:
    conn.execute("INSERT INTO users ...")
    # If this raises, rollback happens automatically
```

## contextlib.suppress

```python
import os
from contextlib import suppress

# Suppress specific exceptions
with suppress(FileNotFoundError):
    os.remove("maybe_missing.txt")

# Without suppress:
# try:
#     os.remove("maybe_missing.txt")
# except FileNotFoundError:
#     pass
```

## contextlib.redirect_stdout / redirect_stderr

```python
import io
from contextlib import redirect_stdout

# Capture output
buffer = io.StringIO()
with redirect_stdout(buffer):
    print("This goes to buffer, not console")
    
output = buffer.getvalue()
print(f"Captured: {output}")
```

## contextlib.closing

```python
from contextlib import closing

# Calls .close() on exit for any object with a close method
with closing(open("file.txt", "w")) as f:
    f.write("data")
# Equivalent to open() context manager
```

## Context Manager Patterns

### Chdir (temporary directory change)

```python
import os
from contextlib import contextmanager

@contextmanager
def chdir(path: str):
    old_dir = os.getcwd()
    os.chdir(path)
    try:
        yield
    finally:
        os.chdir(old_dir)

# Usage
with chdir("/tmp"):
    print(os.getcwd())  # /tmp
print(os.getcwd())      # original
```

### Environment Variable Change

```python
import os
from contextlib import contextmanager

@contextmanager
def set_env_var(name: str, value: str):
    old_value = os.environ.get(name)
    os.environ[name] = value
    try:
        yield
    finally:
        if old_value is None:
            del os.environ[name]
        else:
            os.environ[name] = old_value
```

### Temporary File Lifecycle

```python
from contextlib import contextmanager
from pathlib import Path
import tempfile

@contextmanager
def temp_file(content: str = "", suffix: str = ".txt"):
    """Create a temp file, clean it up after."""
    path = None
    try:
        with tempfile.NamedTemporaryFile(suffix=suffix, delete=False) as f:
            f.write(content.encode())
            path = Path(f.name)
        yield path
    finally:
        if path and path.exists():
            path.unlink()

with temp_file("test data") as f:
    print(f.read_text())  # test data
# File deleted automatically
```

### Lock Context Manager

```python
import threading
from contextlib import contextmanager

@contextmanager
def locked(lock: threading.Lock):
    lock.acquire()
    try:
        yield
    finally:
        lock.release()

lock = threading.Lock()
with locked(lock):
    # Thread-safe section
    pass
```

## The `@contextlib.asynccontextmanager`

```python
import asyncio
from contextlib import asynccontextmanager

@asynccontextmanager
async def async_resource():
    print("Async acquiring")
    try:
        yield "async resource"
    finally:
        print("Async releasing")

async def main():
    async with async_resource() as res:
        print(res)

asyncio.run(main())
```

## Nested Context Managers

```python
from contextlib import ExitStack

# Dynamically manage multiple context managers
with ExitStack() as stack:
    files = []
    for name in ["a.txt", "b.txt", "c.txt"]:
        f = stack.enter_context(open(name, "w"))
        files.append(f)
    # All files closed when stack exits

# Conditional context
from contextlib import nullcontext

def process(data, needs_lock=False):
    lock = threading.Lock()
    cm = locked(lock) if needs_lock else nullcontext()
    with cm:
        # Process data
        pass
```

## Best Practices

1. **Always use `with` for resources** (files, connections, locks)
2. **Use `@contextmanager`** for simple cases instead of class-based
3. **Use `finally`** in contextmanager to guarantee cleanup
4. **Don't suppress exceptions** unless you have a good reason
5. **Return `True` from `__exit__` only when you can handle the error**
6. **Keep context managers short** and focused

## Exercises

1. Write a `@contextmanager` that logs entry and exit of a block
2. Create a `timer` context manager that returns elapsed time
3. Build a `connection_pool` context manager that acquires/releases connections
4. Implement a `suppress_exception` context manager that ignores specific exceptions
5. Create a context manager that prints all console output to a file
6. Use ExitStack to manage multiple file handles at once

## Next Steps
Continue to [Module 4: Testing](04-testing.md)
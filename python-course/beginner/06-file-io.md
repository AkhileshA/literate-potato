# Module 6: File I/O

## Learning Objectives
- Read and write text files
- Work with CSV and JSON
- Understand file modes and contexts
- Handle binary files
- Use pathlib for file operations

## Basic File Operations

### Opening Files Safely (with statement)

```python
# Correct - auto-closes file
with open("data.txt", "r") as file:
    content = file.read()

# Wrong - can leak file handles
file = open("data.txt", "r")
content = file.read()
file.close()
```

### File Modes

```python
"r"   # Read (default)
"w"   # Write (truncates existing)
"a"   # Append
"r+"  # Read and write
"w+"  # Write and read (truncates)
"x"   # Exclusive creation (fails if exists)

# Binary modes
"rb"  # Read binary
"wb"  # Write binary
"ab"  # Append binary
```

## Reading Files

```python
# Read entire file
with open("data.txt", "r") as f:
    content = f.read()  # str

# Read lines into list
with open("data.txt", "r") as f:
    lines = f.readlines()  # list of str (with \n)

# Iterate line by line (memory efficient)
with open("data.txt", "r") as f:
    for line in f:
        print(line.rstrip())  # rstrip removes \n

# Read chunks
with open("large_file.bin", "rb") as f:
    while chunk := f.read(1024):  # 1KB at a time
        process(chunk)
```

## Writing Files

```python
# Write text
with open("output.txt", "w") as f:
    f.write("Hello, World!\n")
    f.write("Line 2\n")

# Write multiple lines
lines = ["one", "two", "three"]
with open("output.txt", "w") as f:
    f.writelines(line + "\n" for line in lines)

# Append
with open("log.txt", "a") as f:
    f.write("2024-01-01: Event logged\n")
```

## Encoding

```python
# Specify encoding (important for non-ASCII)
with open("data.txt", "r", encoding="utf-8") as f:
    content = f.read()

# Handle encoding errors
with open("data.txt", "r", encoding="utf-8", errors="replace") as f:
    content = f.read()
```

## CSV Files

```python
import csv

# Read CSV
with open("users.csv", "r") as f:
    reader = csv.DictReader(f)
    for row in reader:
        print(row["name"], row["age"])

# Read with headers
with open("users.csv", "r") as f:
    reader = csv.reader(f)
    headers = next(reader)
    for row in reader:
        print(row)

# Write CSV
with open("users.csv", "w", newline="") as f:
    writer = csv.writer(f)
    writer.writerow(["name", "age", "email"])
    writer.writerow(["Alice", 30, "alice@example.com"])
    writer.writerows([["Bob", 25, "bob@example.com"], ["Carol", 35, "carol@example.com"]])

# Write with DictWriter
with open("users.csv", "w", newline="") as f:
    fieldnames = ["name", "age", "email"]
    writer = csv.DictWriter(f, fieldnames=fieldnames)
    writer.writeheader()
    writer.writerow({"name": "Alice", "age": 30, "email": "alice@example.com"})
```

## JSON Files

```python
import json

data = {
    "users": [
        {"name": "Alice", "age": 30, "active": True},
        {"name": "Bob", "age": 25, "active": False},
    ],
    "metadata": {"version": "1.0"}
}

# Write JSON (pretty printed)
with open("data.json", "w") as f:
    json.dump(data, f, indent=2)

# Read JSON
with open("data.json", "r") as f:
    loaded = json.load(f)

# String conversions
json_str = json.dumps(data, indent=2)   # dict -> str
back_to_dict = json.loads(json_str)     # str -> dict

# Handle non-serializable objects
from datetime import datetime

def serialize(obj):
    if isinstance(obj, datetime):
        return obj.isoformat()
    raise TypeError(f"Cannot serialize {obj}")

json.dumps({"created": datetime.now()}, default=serialize)
```

## Binary Files

```python
# Read/write binary
with open("image.jpg", "rb") as f:
    data = f.read()

with open("copy.jpg", "wb") as f:
    f.write(data)

# struct for packed binary data
import struct

# Pack: format string, values
packed = struct.pack("I3sf", 42, b"abc", 1.5)
# Unpack
a, b, c = struct.unpack("I3sf", packed)
```

## pathlib (Python 3.4+)

```python
from pathlib import Path

# Create paths
p = Path("/home/user/projects")
p2 = Path("~/documents").expanduser()   # expand ~
p3 = Path(".") / "subdir" / "file.txt"  # join operator

# Key properties
p.name        # "projects"
p.stem        # "file" (filename without extension)
p.suffix      # ".txt"
p.parent      # Path("/home/user")
p.parts       # ("/", "home", "user", "projects")

# Check existence
p.exists()          # bool
p.is_file()         # bool
p.is_dir()          # bool
p.is_absolute()     # bool

# File operations
Path("new.txt").write_text("Hello")       # write
content = Path("new.txt").read_text()     # read
Path("new.txt").read_bytes()              # read binary
Path("new.txt").unlink()                  # delete
Path("old.txt").rename("new.txt")         # rename

# Directory operations
d = Path("mydir")
d.mkdir(exist_ok=True)                    # create dir
d.mkdir(parents=True, exist_ok=True)      # nested dirs
d.rmdir()                                 # remove empty dir
d.iterdir()                               # iterate contents
list(d.glob("*.py"))                      # pattern match
list(d.rglob("**/*.json"))                # recursive
```

## File Utilities

```python
import os
import shutil

# os module (older API)
os.listdir(".")          # list dir
os.makedirs("a/b/c", exist_ok=True)
os.path.exists("file")
os.path.join("a", "b")   # path building

# shutil for copying/moving
shutil.copy("source.txt", "dest.txt")
shutil.copy2("source.txt", "dest.txt")  # preserves metadata
shutil.copytree("src_dir", "dst_dir")
shutil.move("file.txt", "new_location/")
shutil.rmtree("dir_to_delete")
```

## Temp Files

```python
import tempfile

# Temporary file
with tempfile.NamedTemporaryFile(mode="w", suffix=".txt", delete=False) as tf:
    tf.write("temporary data")
    temp_path = tf.name

# Temporary directory
with tempfile.TemporaryDirectory() as tmp_dir:
    # Everything cleaned up after
    path = Path(tmp_dir) / "data.txt"
    path.write_text("content")
```

## Error Handling with Files

```python
from pathlib import Path

try:
    content = Path("missing.txt").read_text()
except FileNotFoundError:
    print("File does not exist")
except PermissionError:
    print("No permission to read")
except IsADirectoryError:
    print("Path is a directory, not a file")
except UnicodeDecodeError:
    print("Could not decode content")
```

## Practical Example: Config Parser

```python
import json
from pathlib import Path
from typing import Any

class Config:
    def __init__(self, path: Path | str):
        self.path = Path(path)
    
    def load(self) -> dict[str, Any]:
        if not self.path.exists():
            return {}
        if self.path.suffix == ".json":
            return json.loads(self.path.read_text())
        raise ValueError(f"Unsupported config format: {self.path.suffix}")
    
    def save(self, data: dict[str, Any]) -> None:
        self.path.write_text(json.dumps(data, indent=2))
    
    def update(self, **updates) -> None:
        data = self.load()
        data.update(updates)
        self.save(data)

config = Config("settings.json")
config.update({"theme": "dark", "language": "python"})
```

## Exercises

1. Write a program that counts lines, words, and characters in a text file
2. Read a CSV of students and compute average grade per subject
3. Convert a JSON file to CSV format
4. Create a file organizer that sorts files into folders by extension
5. Use pathlib to find all `.py` files recursively and count lines
6. Implement a simple key-value store backed by JSON

## Next Steps
Continue to [Module 7: Error Handling](07-error-handling.md)
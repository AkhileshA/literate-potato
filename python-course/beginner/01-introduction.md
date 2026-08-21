# Module 1: Introduction & Setup

## Learning Objectives
- Understand what Python is and its use cases
- Set up Python development environment
- Run your first Python program
- Understand Python's philosophy (The Zen of Python)

## What is Python?

Python is a high-level, interpreted programming language known for:
- **Readability**: Clean syntax that reads like English
- **Versatility**: Web development, data science, AI, automation, scripting
- **Large Ecosystem**: 400,000+ packages on PyPI
- **Community**: Massive community support and resources

## Installation

### macOS
```bash
# Using Homebrew (recommended)
brew install python@3.11

# Or download from python.org
```

### Windows
```bash
# Using Chocolatey
choco install python

# Or download installer from python.org
```

### Linux
```bash
# Ubuntu/Debian
sudo apt update && sudo apt install python3 python3-pip python3-venv

# Fedora
sudo dnf install python3 python3-pip
```

### Verify Installation
```bash
python3 --version
pip3 --version
```

## IDE/Editor Setup

### VS Code (Recommended)
1. Install VS Code
2. Install Python extension
3. Select interpreter: `Ctrl+Shift+P` -> "Python: Select Interpreter"

### PyCharm
- Community Edition (free) or Professional
- Excellent Python-specific features

### Other Options
- Sublime Text + LSP
- Vim/Neovim with python-mode
- Jupyter Notebooks for data science

## Your First Program

Create `hello.py`:
```python
print("Hello, World!")
```

Run it:
```bash
python3 hello.py
```

## The Zen of Python

```python
import this
```

Key principles:
- Beautiful is better than ugly
- Explicit is better than implicit
- Simple is better than complex
- Readability counts
- Errors should never pass silently

## Python Execution Model

1. **Source Code** (`.py` files)
2. **Bytecode** (`.pyc` files in `__pycache__/`)
3. **Python Virtual Machine** (PVM) executes bytecode

## Package Management

```bash
# Install package
pip install package_name

# Install specific version
pip install package_name==1.0.0

# Upgrade
pip install --upgrade package_name

# List installed
pip list

# Save dependencies
pip freeze > requirements.txt

# Install from requirements
pip install -r requirements.txt
```

## Virtual Environments (Important!)

```bash
# Create
python3 -m venv venv

# Activate
# macOS/Linux:
source venv/bin/activate
# Windows:
venv\Scripts\activate

# Deactivate
deactivate
```

## Exercises

1. Install Python 3.11+ on your system
2. Set up VS Code with Python extension
3. Create and activate a virtual environment
4. Write a program that prints your name and favorite color
5. Run `import this` and pick your favorite principle

## Next Steps
Continue to [Module 2: Variables & Data Types](02-variables.md)
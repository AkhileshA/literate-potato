# Module 5: Virtual Environments & Dependency Management (Intermediate)

## Learning Objectives
- Understand virtual environments deeply
- Master dependency management tools
- Work with pyproject.toml
- Handle package versioning

## Why Virtual Environments?

```bash
# Problem: System-wide package conflicts
pip install pandas==1.5.3  # Project A needs old version
pip install pandas==2.1.0  # Project B needs new version
# CONFLICT! Both can't coexist system-wide

# Solution: Isolated environments
project-a/venv  -> pandas 1.5.3
project-b/venv  -> pandas 2.1.0
```

## venv

```bash
# Create
python3 -m venv .venv

# Activate
# macOS/Linux:
source .venv/bin/activate
# Windows:
.venv\Scripts\activate

# Check
which python     # Should point to .venv/bin/python
python --version

# Deactivate
deactivate

# Remove
rm -rf .venv
```

## pip

```bash
# Install
pip install requests
pip install "requests==2.31.0"       # Exact version
pip install "requests>=2.31"          # Minimum version
pip install "requests~=2.31"          # Compatible release (>=2.31, <3.0)
pip install -r requirements.txt       # From file

# Uninstall
pip uninstall requests

# List / Check
pip list
pip check                     # Verify dependencies
pip show requests             # Package details

# Download only (no install)
pip download requests --no-deps -d ./wheels
```

## requirements.txt Files

```txt
# requirements.txt
# Core dependencies
requests>=2.31.0
pandas==2.1.0
numpy~=1.24

# Dev dependencies (separate file)
```

```bash
# Generate from current env
pip freeze > requirements.txt

# Install all
pip install -r requirements.txt
```

### Requirements File Features

```txt
# Comment
requests==2.31.0  # Pin for reproducibility

# From requirements
-r base.txt

# Git
git+https://github.com/user/repo.git@main

# Local
./mypackage
```

## Virtualenv vs venv vs conda

| Tool | Pros | Cons |
|------|------|------|
| `venv` | Built-in, simple | Basic features |
| `virtualenv` | Faster, older | Extra install |
| `conda` | Handles non-Python deps | Heavy, separate manager |
| `poetry` | Modern, locking | Learning curve |
| `uv` | Very fast | Newer tool |
| `pipenv` | Combines pip + venv | Slower, sometimes buggy |

## Poetry

```bash
# Install poetry
curl -sSL https://install.python-poetry.org | python3 -

# Create new project
poetry new myproject
# Or init in existing
poetry init

# Structure created:
# myproject/
# ├── myproject/
# │   └── __init__.py
# ├── tests/
# │   └── test_myproject.py
# ├── pyproject.toml
# └── README.md

# Add dependencies
poetry add requests
poetry add --dev pytest

# Install everything
poetry install

# Run commands in env
poetry run pytest
poetry run python main.py
```

### Poetry pyproject.toml

```toml
[tool.poetry]
name = "myproject"
version = "0.1.0"
description = "A description"
authors = ["Your Name <you@example.com>"]
readme = "README.md"
packages = [{include = "myproject"}]

[tool.poetry.dependencies]
python = "^3.11"
requests = "^2.31.0"
pandas = ">=2.1,<3.0"

[tool.poetry.group.dev.dependencies]
pytest = "^7.4.0"
ruff = "^0.1.0"

[tool.poetry.scripts]
myproject = "myproject.cli:main"

[build-system]
requires = ["poetry-core"]
build-backend = "poetry.core.masonry.api"
```

## pip-tools

```bash
# Install
pip install pip-tools

# requirements.in (source of truth)
requests
pandas

# Compile to requirements.txt (pins versions)
pip-compile requirements.in

# Sync installed packages to match
pip-sync requirements.txt
```

## uv (fast, modern)

```bash
# Install
curl -LsSf https://astral.sh/uv/install.sh | sh

# Create venv
uv venv

# Install packages (fast)
uv pip install requests

# Lock dependencies
uv pip compile pyproject.toml -o requirements.txt

# Install from lock
uv pip sync requirements.txt
```

## pyproject.toml (Modern Standard)

```toml
[project]
name = "myapp"
version = "1.0.0"
description = "My application"
readme = "README.md"
requires-python = ">=3.11"
license = {text = "MIT"}
authors = [{name = "Alice", email = "alice@example.com"}]
dependencies = [
    "requests>=2.31",
    "click>=8.0",
]

[project.optional-dependencies]
dev = [
    "pytest",
    "ruff",
    "mypy",
]
test = [
    "pytest",
    "pytest-cov",
]

[project.scripts]
myapp = "myapp.cli:main"

[build-system]
requires = ["setuptools>=68"]
build-backend = "setuptools.build_meta"

[tool.setuptools.packages.find]
include = ["myapp*"]

[tool.ruff]
line-length = 100
target-version = "py311"

[tool.black]
line-length = 100

[tool.mypy]
python_version = "3.11"
strict = true
```

## Version Specifiers

```text
# Understanding version operators
==1.2.3        # Exact
!=1.2.3        # Not equal
>=1.2.3        # Minimum
<=1.2.3        # Maximum
~=1.2.3        # Compatible: >=1.2.3, <2.0.0
~=1.2.3.4      # Compatible: >=1.2.3.4, <1.3.0
```

## Lock Files

```python
# Lock files pin exact versions of ALL transitive dependencies
# Why? Reproducibility

# 1. Development: You have requests==2.31.0
# 2. requests depends on urllib3 (>=1.21, <3)
# 3. pip resolves urllib3 to whatever is current
# 4. Build fails differently on another machine

# Solution: Lock files (poetry.lock, requirements.txt frozen, uv.lock)
# Record EXACT versions of every package
```

## Environment Variables for Config

```env
# .env file
DATABASE_URL=postgresql://user:pass@localhost/dbname
SECRET_KEY=your-secret-key
DEBUG=false
```

```python
# Load with python-dotenv
from dotenv import load_dotenv
import os

load_dotenv()  # Loads .env into os.environ

db_url = os.environ.get("DATABASE_URL")
secret = os.environ.get("SECRET_KEY", "dev-default")

# Don't commit .env files!
# Add to .gitignore
```

## .gitignore for Python

```gitignore
# Virtual environments
.venv/
venv/

# Python
__pycache__/
*.py[cod]
*.egg-info/
dist/
build/

# Testing
.coverage
htmlcov/
.pytest_cache/

# Environment
.env

# IDE
.vscode/
.idea/

# OS
.DS_Store
```

## Managing Python Versions

```bash
# pyenv - manage multiple Python versions
brew install pyenv
pyenv install 3.11.7
pyenv install 3.12.1
pyenv local 3.11.7       # Per project
pyenv global 3.12.1      # Default

# asdf - version manager for many languages
asdf install python 3.12.1
```

## Best Practices

1. **Always use virtual environments** - never install globally
2. **Use lock files** for reproducible builds
3. **Separate dev and prod dependencies**
4. **Commit `requirements.txt`/lock file** to version control
5. **Don't commit `.env` files**
6. **Use `pyproject.toml`** for new projects
7. **Pin exact versions** in production
8. **Upgrade dependencies regularly** and test

## Exercises

1. Create a virtual environment for an existing project
2. Freeze requirements and reproduce the environment in a new venv
3. Initialize a Poetry project and add a dependency
4. Set up a project with separate dev/prod requirements
5. Configure pre-commit with black, ruff, and mypy

## Next Steps
Continue to [Module 6: Working with APIs](06-apis.md)
# Module 7: Packaging & Distribution (Advanced)

## Learning Objectives
- Structure a distributable Python package
- Configure pyproject.toml properly
- Build wheels and sdists
- Publish to PyPI
- Distribute standalone executables

## Package Structure

```
mypackage/
├── pyproject.toml
├── README.md
├── LICENSE
├── src/
│   └── mypackage/
│       ├── __init__.py
│       ├── core.py
│       ├── utils.py
│       └── cli.py
├── tests/
│   ├── test_core.py
│   └── test_cli.py
└── docs/
```

### src Layout (Recommended)

```text
# Why src/ layout?
# - Prevents importing the package from source (forces proper install)
# - Avoids accidental importing of uninstalled code
# - Makes packaging bugs visible during development
```

## pyproject.toml (Full Example)

```toml
[build-system]
requires = ["setuptools>=68", "wheel"]
build-backend = "setuptools.build_meta"

[project]
name = "mypackage"
version = "1.0.0"
description = "A description of my package"
readme = "README.md"
requires-python = ">=3.10"
license = {text = "MIT"}
authors = [
    {name = "Alice Johnson", email = "alice@example.com"},
]
maintainers = [
    {name = "Bob Smith", email = "bob@example.com"},
]
keywords = ["python", "utility", "example"]
classifiers = [
    "Development Status :: 4 - Beta",
    "Intended Audience :: Developers",
    "License :: OSI Approved :: MIT License",
    "Programming Language :: Python :: 3",
    "Programming Language :: Python :: 3.10",
    "Programming Language :: Python :: 3.11",
    "Programming Language :: Python :: 3.12",
    "Topic :: Software Development :: Libraries",
]
dependencies = [
    "click>=8.0",
    "requests>=2.31",
]

[project.urls]
Homepage = "https://github.com/user/mypackage"
Documentation = "https://mypackage.readthedocs.io"
Repository = "https://github.com/user/mypackage"
Issues = "https://github.com/user/mypackage/issues"

[project.optional-dependencies]
dev = [
    "pytest",
    "pytest-cov",
    "ruff",
    "mypy",
    "black",
]
docs = [
    "sphinx",
    "sphinx-rtd-theme",
]

[project.scripts]
mypackage = "mypackage.cli:main"
# Creates console command 'mypackage' -> mypackage/cli.py main()

[tool.setuptools]
package-dir = {"" = "src"}
packages = ["mypackage"]  # Or use find directive below

[tool.setuptools.packages.find]
where = ["src"]
include = ["mypackage*"]

[tool.setuptools.package-data]
mypackage = ["data/*.json", "templates/*.html"]
```

## Versioning (SemVer)

```python
# Semantic Versioning: MAJOR.MINOR.PATCH
# 1.0.0
# MAJOR - breaking changes
# MINOR - new features (backward compatible)
# PATCH - bug fixes (backward compatible)

# Pre-release: 1.0.0-alpha.1, 1.0.0-beta.2, 1.0.0-rc.1

# Use __version__ in package
__version__ = "1.0.0"

# Or importlib.metadata (source of truth)
from importlib.metadata import version
try:
    __version__ = version("mypackage")
except ImportError:
    __version__ = "unknown"
```

## Building Distributions

```bash
# Install build tools
pip install build

# Build wheel + sdist
python -m build

# Results in:
# dist/
# ├── mypackage-1.0.0-py3-none-any.whl   <-- Wheel (fast install)
# └── mypackage-1.0.0.tar.gz              <-- sdist (source)
```

### Wheel vs sdist

| | Wheel (.whl) | sdist (.tar.gz) |
|---|---|---|
| Purpose | Ready to install | Source distribution |
| Speed | Fast | Slower (builds on install) |
| Platform | Specific or universal | Any |
| Size | Small | Larger |
| Content | Pre-compiled | Source + build config |

### Wheel Naming

```text
mypackage-1.0.0-py3-none-any.whl
└──┘    └─┘  └─┘ └─└── └─└── platform

mypackage - distribution name
1.0.0     - version
py3       - Python version (py3 = any 3.x)
none      - ABI
any       - platform (any = pure Python)
```

## Publishing to PyPI

### TestPyPI (first)

```bash
# Install twine
pip install twine

# Register on test.pypi.org and get API token

# Upload to TestPyPI
twine upload dist/* --repository testpypi

# Install from TestPyPI
pip install --index-url https://test.pypi.org/simple/ mypackage
```

### Production PyPI

```bash
# Register on pypi.org, get API token
# Create ~/.pypirc or use env var
export TWINE_USERNAME="__token__"
export TWINE_PASSWORD="pypi-XXXXX"

# Upload
twine upload dist/*

# Verify
pip install mypackage
mypackage --help
```

### .pypirc Configuration

```ini
[distutils]
index-servers =
    pypi
    testpypi

[pypi]
repository = https://upload.pypi.org/legacy/
username = __token__
password = pypi-YOUR_TOKEN

[testpypi]
repository = https://test.pypi.org/legacy/
username = __token__
password = pypi-YOUR_TEST_TOKEN
```

## GitHub Actions Auto-Publish

```yaml
# .github/workflows/publish.yml
name: Publish to PyPI

on:
  release:
    types: [published]

jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-python@v4
        with:
          python-version: "3.11"
      - name: Install tools
        run: |
          pip install build twine
      - name: Build
        run: python -m build
      - name: Publish
        env:
          TWINE_USERNAME: __token__
          TWINE_PASSWORD: ${{ secrets.PYPI_API_TOKEN }}
        run: twine upload dist/*
```

## Version Management Tools

### setuptools-scm (auto version from git)

```toml
[project]
dynamic = ["version"]

[tool.setuptools_scm]
version_file = "src/mypackage/_version.py"
```

```bash
# Tag in git, version follows:
git tag v1.0.0
# Package version automatically = 1.0.0
```

### Poetry version

```bash
poetry version patch   # 1.0.0 -> 1.0.1
poetry version minor   # 1.0.1 -> 1.1.0
poetry version major   # 1.1.0 -> 2.0.0
poetry version prepatch  # 1.0.0 -> 1.0.1a0
```

### Bumpversion / bump-my-version

```bash
pip install bump-my-version
bump-my-version bump patch  # Updates everywhere
bump-my-version bump minor
bump-my-version bump major
```

## Creating Standalone Executables

### PyInstaller

```bash
# pip install pyinstaller

# Single file executable
pyinstaller --onefile myapp.py

# With icon, windowed mode
pyinstaller --onefile --windowed --icon=app.ico myapp.py

# Result: dist/myapp (self-contained)
# Includes Python interpreter + all dependencies
```

```python
# PyInstaller spec file (myapp.spec)
# a = Analysis(['myapp.py'],
#              datas=[('assets/', 'assets')],
#              hiddenimports=['pandas'],
#              )
# exe = EXE(a, name='myapp', console=True)
```

### Nuitka (alternative, faster startup)

```bash
# pip install nuitka
nuitka --standalone --onefile myapp.py
# Compiles to C first, then executable
# Smaller, faster, but slower build
```

### cx_Freeze

```bash
# pip install cx_Freeze
cxfreeze myapp.py --target-dir dist/
```

## Distribution Options Comparison

| Method | Use Case | Pros | Cons |
|--------|----------|------|------|
| Wheel on PyPI | Library for developers | Standard, easy | Needs Python installed |
| PyInstaller | End-user apps | Self-contained | Large files |
| Docker | Server apps | Portable, isolated | Requires Docker |
| Conda package | Data science | Dependency handling | Learning curve |
| Nuitka | Performance apps | Fast, compiled | Slow build |

## Package Data & Resources

```python
# Access bundled data files
from importlib.resources import files

# Modern approach (Python 3.9+)
def load_template(name: str) -> str:
    return files("mypackage").joinpath("templates").joinpath(name).read_text()

# Legacy approach
import pkg_resources
content = pkg_resources.resource_string("mypackage", "data/config.json")

# Include in build:
# [tool.setuptools.package-data]
# mypackage = ["templates/*.html", "data/*.json"]
```

## Entry Points & Plugins

```toml
# Define plugin entry points
[project.entry-points."mypackage.plugins"]
greet = "mypackage.plugins:greet"
echo = "mypackage.plugins:echo"
```

```python
# Discover installed plugins
from importlib.metadata import entry_points

def load_plugins():
    plugins = {}
    for entry in entry_points(group="mypackage.plugins"):
        plugins[entry.name] = entry.load()
    return plugins

# Dynamic plugin architecture!
plugins = load_plugins()
```

## Best Practices

1. **Use src/ layout** - prevents import bugs
2. **Pin build dependencies** in build-system
3. **Test against multiple Python versions** (tox, GitHub Actions)
4. **Publish to TestPyPI first**
5. **Use Semantic Versioning** consistently
6. **Include LICENSE and README** in package
7. **Set package data** for resource files
8. **Document CLI entry points**
9. **Verify wheel contents** before publishing
10. **Automate publishing** in CI

## Exercises

1. Create a package with a CLI entry point using click
2. Build a wheel and sdist, install them in a fresh venv
3. Publish a package to TestPyPI and install it
4. Create a standalone executable with PyInstaller
5. Set up GitHub Actions to test and publish a package
6. Implement a plugin system using entry_points

## Next Steps
Continue to [Module 8: Production Deployment](08-deployment.md)
# Module 4: C Extensions (Advanced)

## Learning Objectives
- Understand when to write C extensions
- Use ctypes and cffi for C integration
- Write Cython extensions
- Build with setuptools
- Understand the Python C API

## When to Use C Extensions

```python
# Good reasons:
# - Integrate existing C/C++ libraries
# - Ultra-hot performance-critical code
# - Access hardware/OS APIs
# - Wrap legacy codebases

# Bad reasons:
# - "Python is slow" (optimize Python first!)
# - Without profiling evidence
# - Readability/maintainability reasons
```

## Options Overview

| Approach | Performance | Ease | Use Case |
|----------|-------------|------|----------|
| ctypes | Moderate | Easy | Call C libraries |
| cffi | Good | Medium | Call C libraries |
| Cython | Excellent | Medium | Compile Python-like code |
| C API | Best | Hard | Deep integration |
| pybind11 | Excellent | Medium | C++ integration |
| CFFI ABI mode | Good | Easy | Quick integration |

## ctypes

```python
# ctypes - call C functions from Python directly
import ctypes

# Load a C library
# On Linux/macOS:
libc = ctypes.CDLL("libc.so.6")  # or "libm.so.6"
# On Windows:
# libc = ctypes.windll.msvcrt

# Example: call strlen from libc
libc.strlen.argtypes = [ctypes.c_char_p]
libc.strlen.restype = ctypes.c_size_t

length = libc.strlen(b"Hello, World!")  # 13
```

### Working with C Types

```python
import ctypes

# Basic types
ctypes.c_int       # 32-bit signed int
ctypes.c_long      # Platform long
ctypes.c_double    # Double precision float
ctypes.c_char_p    # char* (string)
ctypes.c_void_p    # void* (pointer)
ctypes.c_float     # 32-bit float

# Arrays
int_array = (ctypes.c_int * 5)(1, 2, 3, 4, 5)

# Structs
class Point(ctypes.Structure):
    _fields_ = [
        ("x", ctypes.c_double),
        ("y", ctypes.c_double),
    ]

p = Point(1.0, 2.0)
print(p.x, p.y)  # 1.0 2.0
```

### Example: Custom C Library

```c
// mathlib.c
#include <math.h>

double square_root(double x) {
    return sqrt(x);
}

int sum_array(int* arr, int len) {
    int total = 0;
    for (int i = 0; i < len; i++) {
        total += arr[i];
    }
    return total;
}

double multiply_add(double a, double b, double c) {
    return a * b + c;
}
```

```bash
# Compile to shared library
gcc -shared -fPIC -o libmathlib.so mathlib.c -lm
```

```python
import ctypes

# Load library
lib = ctypes.CDLL("./libmathlib.so")

# Call functions
lib.square_root.argtypes = [ctypes.c_double]
lib.square_root.restype = ctypes.c_double
print(lib.square_root(16.0))  # 4.0

# Array passing
lib.sum_array.argtypes = [ctypes.POINTER(ctypes.c_int), ctypes.c_int]
arr = (ctypes.c_int * 4)(1, 2, 3, 4)
print(lib.sum_array(arr, 4))  # 10

# Multiple args
lib.multiply_add.argtypes = [ctypes.c_double] * 3
lib.multiply_add.restype = ctypes.c_double
print(lib.multiply_add(2.0, 3.0, 1.0))  # 7.0
```

### Performance with ctypes

```python
import ctypes
import time

# C function for sum of squares
# double sum_of_squares(int n) {
#     double total = 0;
#     for (int i = 0; i < n; i++) total += i * i;
#     return total;
# }

lib.sum_of_squares.argtypes = [ctypes.c_int]
lib.sum_of_squares.restype = ctypes.c_double

def c_sum_of_squares(n):
    return lib.sum_of_squares(n)

def py_sum_of_squares(n):
    return sum(i * i for i in range(n))

# Compare
# C version is typically 10-50x faster
```

## cffi

```python
# pip install cffi

# Two modes: ABI (dynamic) and API (compiled)

# ABI mode - no compilation
import cffi

ffi = cffi.FFI()
ffi.cdef("""
    double square_root(double x);
    double sum_of_squares(int n);
""")

lib = ffi.dlopen("./libmathlib.so")
print(lib.square_root(16.0))  # 4.0
print(lib.sum_of_squares(10))  # 285.0
```

### cffi API Mode (compiled, faster)

```python
# setup.py
from setuptools import setup

ffi_builder = cffi.FFI()
ffi_builder.cdef("""
    double square_root(double x);
    double sum_of_squares(int n);
""")

setup(
    name="mylib",
    ext_modules=[ffi_builder.distutils_extension()],
)
```

## Cython

```cython
# .pyx file - cythonized Python
# sumsquares.pyx
def sum_of_squares_py(int n):
    """Cython version with C types."""
    cdef double total = 0
    cdef int i
    for i in range(n):
        total += i * i
    return total
```

```python
# setup.py
from setuptools import setup
from Cython.Build import cythonize

setup(
    name="sumsquares",
    ext_modules=cythonize("sumsquares.pyx"),
)

# Build:
# python setup.py build_ext --inplace
```

```python
# Use the compiled module
import sumsquares
result = sumsquares.sum_of_squares_py(1000)  # 332833500.0
```

### Cython Typing

```cython
# cdef.pyx
# cdef functions - C-speed, only callable from Cython
cdef double _helper(double x):
    return x * x

# def functions - callable from Python
def compute(int n):
    cdef double total = 0
    cdef int i
    for i in range(n):
        total += _helper(i)
    return total
```

## The Python C API (Raw)

```c
// module.c
#define PY_SSIZE_T_CLEAN
#include <Python.h>

// Simple function: adds two integers
static PyObject* add(PyObject* self, PyObject* args) {
    int a, b;
    if (!PyArg_ParseTuple(args, "ii", &a, &b)) {
        return NULL;
    }
    return PyLong_FromLong(a + b);
}

// Method table
static PyMethodDef module_methods[] = {
    {"add", add, METH_VARARGS, "Add two integers."},
    {NULL, NULL, 0, NULL}
};

// Module definition
static struct PyModuleDef module = {
    PyModuleDef_HEAD_INIT,
    "fastmod",
    "A fast C extension module",
    -1,
    module_methods
};

// Init function
PyMODINIT_FUNC PyInit_fastmod(void) {
    return PyModule_Create(&module);
}
```

```python
# setup.py
from setuptools import setup, Extension

setup(
    name="fastmod",
    ext_modules=[Extension("fastmod", ["module.c"])],
)

# Build: python setup.py build_ext --inplace
```

```python
import fastmod
result = fastmod.add(3, 4)  # 7
```

## pybind11 (C++ Integration)

```cpp
// example.cpp
#include <pybind11/pybind11.h>

namespace py = pybind11;

int add(int a, int b) {
    return a + b;
}

class Calculator {
public:
    Calculator() {}
    double multiply(double a, double b) { return a * b; }
};

PYBIND11_MODULE(example, m) {
    m.doc() = "Example C++ module";
    m.def("add", &add, "Add two integers");
    
    py::class_<Calculator>(m, "Calculator")
        .def(py::init<>())
        .def("multiply", &Calculator::multiply);
}
```

```python
# setup.py
from setuptools import setup
from pybind11.setup_helpers import Pybind11Extension

setup(
    name="example",
    ext_modules=[Pybind11Extension("example", ["example.cpp"])],
)
```

```python
import example
print(example.add(1, 2))          # 3
calc = example.Calculator()
print(calc.multiply(3, 4))        # 12.0
```

## Numba vs Cython vs ctypes

| Approach | Compile? | Speed | Development | Data Science |
|----------|----------|-------|-------------|--------------|
| Numba | JIT | Near-C | Easy | Great |
| Cython | AOT | C | Medium | Good |
| ctypes | None | Moderate | Easy | Basic |
| C API | AOT | Native | Hard | Overkill |
| pybind11 | AOT | Native | Medium (C++) | Good |

## Best Practices

1. **Only write C extensions for profiled bottlenecks**
2. **Start with ctypes** - easiest way to test if C helps
3. **Prefer Cython for speed + maintainability**
4. **Use pybind11 if the codebase is C++**
5. **Always build for both platforms** (CI for Linux/macOS/Windows)
6. **Keep Python fallback** for portability
7. **Benchmark rigorously** before and after

## Common Pitfalls

```python
# 1. Reference counting (C API)
# Always Py_INCREF/Py_DECREF correctly

# 2. GIL management
# Long C functions should release GIL
# Py_BEGIN_ALLOW_THREADS / Py_END_ALLOW_THREADS

# 3. Type checking
# Always validate input types before conversion

# 4. Error handling
# Check for NULL after Py_* calls

# 5. Platform differences
# Test on all target platforms
```

## Practical Workflow

```bash
# 1. Profile to confirm bottleneck
python -m cProfile my_script.py

# 2. Extract hot function to C
# Write in Cython/C/C++

# 3. Build the extension
python setup.py build_ext --inplace

# 4. Benchmark Python vs C version
python benchmark.py

# 5. Ship both versions with fallback
try:
    from mylib_fast import compute  # C version
except ImportError:
    from mylib import compute  # Pure Python fallback
```

## Exercises

1. Write a ctypes wrapper for a C function that computes Fibonacci
2. Create a Cython version of a slow Python loop and measure speedup
3. Build a C extension with the raw Python C API
4. Use cffi to call functions from a system library
5. Write a pybind11 module wrapping a simple C++ class
6. Benchmark all approaches and create a comparison chart

## Next Steps
Continue to [Module 5: Design Patterns](05-design-patterns.md)
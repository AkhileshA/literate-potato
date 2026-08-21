# Module 4: Testing (Intermediate)

## Learning Objectives
- Write tests with pytest
- Use fixtures and parametrization
- Mock external dependencies
- Measure test coverage
- Apply Test-Driven Development (TDD)

## Why Test?

1. **Confidence**: Refactor without fear
2. **Documentation**: Tests show how code should behave
3. **Regression Prevention**: Catch bugs early
4. **Design**: Forces better, testable design

## pytest Setup

```python
# Install
# pip install pytest pytest-cov pytest-mock

# Directory structure
# project/
# ├── src/
# │   └── mylib.py
# └── tests/
#     └── test_mylib.py
```

```python
# src/mylib.py
def add(a: int, b: int) -> int:
    return a + b

def divide(a: float, b: float) -> float:
    if b == 0:
        raise ValueError("Cannot divide by zero")
    return a / b
```

```python
# tests/test_mylib.py
import pytest
from mylib import add, divide

def test_add():
    assert add(2, 3) == 5

def test_add_negative():
    assert add(-1, -1) == -2

def test_divide():
    assert divide(10, 2) == 5.0

def test_divide_by_zero():
    with pytest.raises(ValueError, match="divide by zero"):
        divide(10, 0)
```

```bash
# Run tests
pytest                    # All tests
pytest tests/test_mylib.py  # Specific file
pytest -k "add"           # By keyword
pytest -x                 # Stop at first failure
pytest -v                 # Verbose
pytest -q                 # Quiet
```

## Assertions

```python
# Basic assertions
assert result == expected
assert result != other
assert result is None
assert result is not None
assert result > threshold
assert "substring" in text
assert key in dictionary

# Approximate float comparisons
def test_float():
    assert 0.1 + 0.2 == pytest.approx(0.3)

# Comparing sequences
def test_sequence():
    assert sorted([3, 1, 2]) == [1, 2, 3]
    assert set([1, 2, 3]) == {1, 2, 3}
```

## Fixtures

```python
import pytest

@pytest.fixture
def sample_data():
    """Fixture provides reusable test data."""
    return {"name": "Alice", "age": 30, "items": [1, 2, 3]}

def test_sample(sample_data):
    assert sample_data["name"] == "Alice"
    assert len(sample_data["items"]) == 3
```

### Fixture Scope

```python
@pytest.fixture(scope="function")  # Default: new per test
def function_fixture():
    return "fresh"

@pytest.fixture(scope="module")    # Once per module
def module_fixture():
    return "shared"

@pytest.fixture(scope="session")   # Once per test run
def session_fixture():
    return "expensive"

@pytest.fixture(scope="class")     # Once per class
def class_fixture():
    return "per-class"
```

### Fixture with Setup/Teardown

```python
@pytest.fixture
def database():
    # Setup
    db = create_test_database()
    db.connect()
    
    yield db  # Provide to test
    
    # Teardown
    db.disconnect()
    drop_test_database(db)
```

### Autouse Fixtures

```python
@pytest.fixture(autouse=True)
def set_environment():
    """Runs automatically for every test."""
    os.environ["TESTING"] = "1"
    yield
    os.environ.pop("TESTING", None)
```

### Fixture Factory Pattern

```python
@pytest.fixture
def make_user():
    def _make_user(name="default", age=25):
        return {"name": name, "age": age}
    return _make_user

def test_user_creation(make_user):
    user = make_user(name="Bob", age=40)
    assert user["name"] == "Bob"
```

## Parametrization

```python
import pytest

@pytest.mark.parametrize("a,b,expected", [
    (1, 2, 3),
    (0, 0, 0),
    (-1, 1, 0),
    (100, 200, 300),
])
def test_add(a, b, expected):
    assert add(a, b) == expected

# Multiple parameter sets
@pytest.mark.parametrize("value", [1, 2, 3])
@pytest.mark.parametrize("multiplier", [10, 100])
def test_multiply(value, multiplier):
    assert value * multiplier == value * multiplier

# Named parameters (ids for better output)
@pytest.mark.parametrize("a,b,expected", [
    (1, 2, 3),
    (10, 20, 30),
], ids=["small", "large"])
def test_add_ids(a, b, expected):
    assert add(a, b) == expected
```

## Markers

```python
@pytest.mark.skip("Not implemented yet")
def test_future_feature():
    pass

@pytest.mark.skipif(sys.version_info < (3, 10), reason="Requires 3.10+")
def test_new_syntax():
    pass

@pytest.mark.xfail(reason="Known bug, will fix later")
def test_buggy():
    assert False

@pytest.mark.slow
def test_slow_operation():
    import time
    time.sleep(5)

# Run only slow tests
# pytest -m slow
```

## Testing Classes

```python
class TestCalculator:
    """Group related tests in a class."""
    
    def setup_method(self):
        """Runs before each test method."""
        self.calc = Calculator()
    
    def teardown_method(self):
        """Runs after each test method."""
        self.calc = None
    
    def test_add(self):
        assert self.calc.add(2, 3) == 5
    
    def test_multiply(self):
        assert self.calc.multiply(4, 5) == 20
```

## Mocking

```python
from unittest.mock import Mock, patch, MagicMock

# Create a mock object
mock = Mock()
mock.method.return_value = 42
mock.method()  # 42

# Assert calls
mock.method.assert_called()
mock.method.assert_called_once()
mock.method.assert_called_with("arg1", kwarg=2)

# Setting exceptions
mock.method.side_effect = ValueError("Boom")
# mock.method()  # raises ValueError

# Assert call arguments
mock.method(1, "two", three=3)
mock.method.call_args        # call(1, 'two', three=3)
mock.method.call_count       # 1
```

### Patch Decorator

```python
from unittest.mock import patch

# Patch a function
@patch("module.function")
def test_with_patch(mock_func):
    mock_func.return_value = "mocked"
    result = module.uses_function()
    assert result == "mocked"

# Patch an object method
@patch.object(Calculator, "add")
def test_patched_method(mock_add):
    mock_add.return_value = 999
    calc = Calculator()
    assert calc.add(1, 2) == 999

# Patch with context manager
def test_context_patch():
    with patch("module.expensive_call") as mock_call:
        mock_call.return_value = "fake"
        result = module.function()
        assert result == "fake"
```

### Mocking External Calls (Requests)

```python
import requests
from unittest.mock import Mock, patch

def get_user_data(user_id: int):
    response = requests.get(f"https://api.example.com/users/{user_id}")
    response.raise_for_status()
    return response.json()

@patch("module.requests.get")
def test_get_user_data(mock_get):
    # Setup mock response
    mock_response = Mock()
    mock_response.json.return_value = {"id": 1, "name": "Alice"}
    mock_response.raise_for_status.return_value = None
    mock_get.return_value = mock_response
    
    result = get_user_data(1)
    assert result == {"id": 1, "name": "Alice"}
    mock_get.assert_called_once_with("https://api.example.com/users/1")
```

## Test Doubles Overview

| Type | Purpose | Use case |
|------|---------|----------|
| Dummy | No implementation | Fill required args |
| Fake | Simple working implementation | In-memory database |
| Stub | Fixed responses | Control external calls |
| Mock | Verify interactions | Check call patterns |
| Spy | Record calls | Watch real calls |

## Testing Async Code

```python
import pytest
import asyncio

@pytest.mark.asyncio
async def test_async_function():
    result = await some_async_function()
    assert result == expected

# Or use anyio
import anyio

@pytest.mark.anyio
async def test_with_anyio():
    ...
```

## Coverage

```bash
# Measure coverage
pytest --cov=src --cov-report=html
pytest --cov=src --cov-report=term-missing

# Coverage report tells you which lines aren't tested
# Aim for: 80%+ coverage
```

```python
# pytest.ini or pyproject.toml configuration
# [tool.coverage.run]
# source = ["src"]
# 
# [tool.coverage.report]
# fail_under = 80
# exclude_lines = ["pragma: no cover", "if TYPE_CHECKING:"]
```

## Test-Driven Development (TDD)

### Red-Green-Refactor Cycle

```python
# 1. RED: Write a failing test
# tests/test_cart.py
def test_cart_total():
    cart = ShoppingCart()
    cart.add("apple", 1.50)
    cart.add("banana", 0.75)
    assert cart.total == 2.25  # Fails - doesn't exist yet

# 2. GREEN: Write minimal code to pass
# src/cart.py
class ShoppingCart:
    def __init__(self):
        self.items = []
        self.total = 0.0
    
    def add(self, item: str, price: float):
        self.items.append(item)
        self.total += price

# 3. REFACTOR: Improve without breaking tests
```

## Practical Example: Full Test Suite

```python
# src/todo.py
class TodoList:
    def __init__(self):
        self._tasks = []
    
    def add(self, title: str) -> int:
        task = {"id": len(self._tasks) + 1, "title": title, "done": False}
        self._tasks.append(task)
        return task["id"]
    
    def complete(self, task_id: int) -> None:
        task = self._find(task_id)
        task["done"] = True
    
    def remove(self, task_id: int) -> None:
        task = self._find(task_id)
        self._tasks.remove(task)
    
    def incomplete(self) -> list:
        return [t for t in self._tasks if not t["done"]]
    
    def _find(self, task_id: int):
        for task in self._tasks:
            if task["id"] == task_id:
                return task
        raise KeyError(f"Task {task_id} not found")
```

```python
# tests/test_todo.py
import pytest
from todo import TodoList

@pytest.fixture
def todo():
    return TodoList()

def test_add_returns_id(todo):
    assert todo.add("Buy milk") == 1
    assert todo.add("Pay rent") == 2

def test_complete(todo):
    task_id = todo.add("Do laundry")
    todo.complete(task_id)
    assert todo.incomplete() == []

def test_remove(todo):
    task_id = todo.add("Clean house")
    todo.remove(task_id)
    assert todo.incomplete() == []

def test_complete_missing_raises(todo):
    with pytest.raises(KeyError, match="not found"):
        todo.complete(999)

@pytest.mark.parametrize("titles", [
    ["A"],
    ["A", "B"],
    ["A", "B", "C", "D", "E"],
])
def test_multiple_adds(todo, titles):
    for title in titles:
        todo.add(title)
    assert len(todo.incomplete()) == len(titles)
```

## Best Practices

1. **Test behavior, not implementation**
2. **One assertion concept per test**
3. **Use descriptive test names** (`test_divide_by_zero_raises`)
4. **Arrange-Act-Assert pattern**
5. **Use fixtures for setup/teardown**
6. **Mock external dependencies, not your own code**
7. **Aim for 80%+ coverage** but focus on critical paths
8. **Make tests fast** so you run them often

## Exercises

1. Write tests for a `BankAccount` class (deposit, withdraw, overdraft)
2. Create a parametrized test for a validation function
3. Mock a third-party API call and test error handling
4. Use pytest-cov to identify untested code in your own module
5. Write a test suite using TDD for a simple calculator
6. Create fixtures for database setup/teardown

## Next Steps
Continue to [Module 5: Virtual Environments & Dependencies](05-venv.md)
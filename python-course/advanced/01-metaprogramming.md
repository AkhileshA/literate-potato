# Module 1: Metaprogramming (Advanced)

## Learning Objectives
- Understand the Python object model
- Use `__new__`, `__init__`, `__call__`
- Work with class decorators and descriptors
- Create metaclasses
- Use introspection tools

## The Python Object Model

```python
# Everything is an object
def func():
    pass

class MyClass:
    pass

obj = MyClass()

# Objects have type
type(42)          # <class 'int'>
type(func)        # <class 'function'>
type(MyClass)     # <class 'type'>
type(obj)         # <class '__main__.MyClass'>

# Classes are objects too - instances of 'type'
MyClass.__class__  # <class 'type'>
```

## Creating Classes Programmatically

```python
# type(name, bases, namespace) creates a class
DynamicClass = type("DynamicClass", (), {"x": 10, "greet": lambda self: "Hello!"})

obj = DynamicClass()
obj.x              # 10
obj.greet()        # "Hello!"

# Equivalent to:
class DynamicClass:
    x = 10
    def greet(self):
        return "Hello!"
```

## __new__ vs __init__

```python
class Point:
    def __new__(cls, x: float, y: float):
        """Called BEFORE __init__. Creates the instance."""
        print(f"Creating instance of {cls.__name__}")
        instance = super().__new__(cls)  # Allocate memory
        return instance
    
    def __init__(self, x: float, y: float):
        """Called AFTER __new__. Initializes the instance."""
        print("Initializing instance")
        self.x = x
        self.y = y

p = Point(1, 2)
# Creating instance of Point
# Initializing instance
```

### Singleton with __new__

```python
class Singleton:
    _instance = None
    
    def __new__(cls, *args, **kwargs):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
        return cls._instance
    
    def __init__(self, value):
        self.value = value

s1 = Singleton("first")
s2 = Singleton("second")
s1 is s2  # True
s1.value  # "second" (re-initialized!)
```

## Descriptors

A descriptor is an object with `__get__`, `__set__`, or `__delete__`.

```python
class ValidatedAttribute:
    """Descriptor that validates attribute values."""
    
    def __init__(self, validator):
        self.validator = validator
        self.name = None
    
    def __set_name__(self, owner, name):
        # Called when class is created
        self.name = name
    
    def __get__(self, obj, objtype=None):
        if obj is None:
            return self
        return obj.__dict__.get(self.name)
    
    def __set__(self, obj, value):
        if not self.validator(value):
            raise ValueError(f"Invalid value: {value}")
        obj.__dict__[self.name] = value


def is_positive(x) -> bool:
    return x > 0


class Product:
    price = ValidatedAttribute(is_positive)
    stock = ValidatedAttribute(is_positive)
    
    def __init__(self, name: str, price: float, stock: int):
        self.name = name
        self.price = price
        self.stock = stock

p = Product("Laptop", 999.99, 10)
p.price = 500  # OK
# p.price = -50  # ValueError: Invalid value: -50
```

### Property as Descriptor

```python
# @property is implemented using descriptors
class Temperature:
    def __init__(self, celsius):
        self._celsius = celsius
    
    @property
    def celsius(self):
        """Getter."""
        return self._celsius
    
    @celsius.setter
    def celsius(self, value):
        """Setter with validation."""
        if value < -273.15:
            raise ValueError("Temperature below absolute zero")
        self._celsius = value
    
    @property
    def fahrenheit(self):
        return self._celsius * 9/5 + 32
```

## Metaclasses

A metaclass is a class whose instances are classes. Metaclass = "class of a class".

```python
class Meta(type):
    """Custom metaclass."""
    
    def __new__(mcs, name, bases, namespace):
        print(f"Creating class: {name}")
        print(f"Bases: {bases}")
        print(f"Namespace keys: {list(namespace.keys())}")
        
        # Add method to all classes using this metaclass
        namespace["created_by_meta"] = True
        
        # Automatically add prefix to methods
        new_namespace = {}
        for key, value in namespace.items():
            new_namespace[key] = value
        
        return super().__new__(mcs, name, bases, new_namespace)
    
    def __call__(cls, *args, **kwargs):
        """Called when creating an instance of the class."""
        print(f"Creating instance of {cls.__name__}")
        return super().__call__(*args, **kwargs)


class MyService(metaclass=Meta):
    def do_work(self):
        return "Working"

# Creating class: MyService
s = MyService()  # Creating instance of MyService
s.created_by_meta  # True
```

### Metaclass Registry Pattern

```python
class PluginRegistry(type):
    """Automatically register all plugin subclasses."""
    
    registry = {}
    
    def __new__(mcs, name, bases, namespace):
        cls = super().__new__(mcs, name, bases, namespace)
        if name != "Plugin":
            mcs.registry[name.lower()] = cls
        return cls


class Plugin(metaclass=PluginRegistry):
    """Base plugin - not registered itself."""
    pass


class HelloPlugin(Plugin):
    def execute(self):
        return "Hello"


class ByePlugin(Plugin):
    def execute(self):
        return "Bye"


# Automatically registered!
PluginRegistry.registry
# {'helloplugin': <class '__main__.HelloPlugin'>,
#  'byeplugin': <class '__main__.ByePlugin'>}
```

## Class Decorators

```python
def add_repr(cls):
    """Class decorator that adds __repr__."""
    def __repr__(self):
        attrs = ", ".join(f"{k}={v}" for k, v in self.__dict__.items())
        return f"{cls.__name__}({attrs})"
    cls.__repr__ = __repr__
    return cls


@add_repr
class Point:
    def __init__(self, x, y):
        self.x = x
        self.y = y

p = Point(1, 2)
print(p)  # Point(x=1, y=2)
```

## The `__slots__` Optimization

```python
# __slots__ - declare attributes, don't create __dict__
class SlottedPoint:
    __slots__ = ("x", "y")
    
    def __init__(self, x, y):
        self.x = x
        self.y = y

# Benefits:
# 1. Less memory (~40-50% savings for many instances)
# 2. Faster attribute access
# 3. Prevents accidental new attributes

# Limitations:
# - Can't add attributes not in __slots__
# - No __dict__ (until added to slots)
```

## Introspection Tools

```python
import inspect

class Example:
    """An example class."""
    
    def method(self, x: int, y: str = "default") -> bool:
        """A method with type hints."""
        return True

# Inspect classes
inspect.getdoc(Example)              # "An example class."
inspect.getmembers(Example)          # All members as (name, value) pairs

# Inspect methods
sig = inspect.signature(Example.method)
list(sig.parameters)                 # ['self', 'x', 'y']
sig.parameters["y"].default          # 'default'
sig.parameters["y"].annotation       # <class 'str'>
sig.return_annotation                # <class 'bool'>

# Check if callable
callable(Example.method)

# Get source
inspect.getsource(Example)

# dir() - list all attributes
dir(Example)

# hasattr / getattr / setattr
hasattr(obj, "attribute")
getattr(obj, "attribute", "default")
setattr(obj, "attribute", value)
```

## The `__getattr__` and `__setattr__`

```python
class Proxy:
    """Proxy object that forwards attributes."""
    
    def __init__(self, target):
        self._target = target
    
    def __getattr__(self, name):
        # Called ONLY when normal lookup fails
        print(f"Forwarding {name} to target")
        return getattr(self._target, name)
    
    def __setattr__(self, name, value):
        if name == "_target":
            object.__setattr__(self, name, value)
        else:
            setattr(self._target, name, value)


class Service:
    def greet(self):
        return "Hello from service"

proxy = Proxy(Service())
proxy.greet()  # Forwarding greet to target -> "Hello from service"
```

## Building an ORM-like Framework

```python
class Field:
    """Descriptor-based field for a mini-ORM."""
    
    def __init__(self, type_=str, default=None):
        self.type = type_
        self.default = default
        self.name = None
    
    def __set_name__(self, owner, name):
        self.name = name
    
    def __get__(self, obj, objtype=None):
        if obj is None:
            return self
        return obj.__dict__.get(self.name, self.default)
    
    def __set__(self, obj, value):
        if not isinstance(value, self.type):
            raise TypeError(f"{self.name} must be {self.type.__name__}")
        obj.__dict__[self.name] = value


class ModelMeta(type):
    """Meta that collects fields into _fields."""
    
    def __new__(mcs, name, bases, namespace):
        cls = super().__new__(mcs, name, bases, namespace)
        cls._fields = {}
        for key, value in cls.__dict__.items():
            if isinstance(value, Field):
                cls._fields[key] = value
        return cls


class Model(metaclass=ModelMeta):
    def save(self):
        fields = ", ".join(self._fields.keys())
        values = ", ".join(repr(getattr(self, f)) for f in self._fields)
        return f"INSERT INTO {self.__class__.__name__.lower()} ({fields}) VALUES ({values})"
    
    def __repr__(self):
        attrs = ", ".join(f"{k}={getattr(self, k)!r}" for k in self._fields)
        return f"{self.__class__.__name__}({attrs})"


class User(Model):
    name = Field(str)
    age = Field(int, default=18)
    email = Field(str)


u = User()
u.name = "Alice"
u.age = 30
u.email = "alice@example.com"
print(u)                      # User(name='Alice', age=30, email='alice@example.com')
print(u.save())               # INSERT INTO user (name, age, email) VALUES ('Alice', 30, 'alice@example.com')
```

## Metaclass vs Decorator vs Descriptor

| Tool | Applies to | Purpose |
|------|-----------|---------|
| Decorator | Functions/Classes | Modify behavior |
| Metaclass | Classes | Control class creation |
| Descriptor | Attributes | Control attribute access |
| `__getattr__` | Instances | Fallback attribute access |
| `__setattr__` | Instances | Intercept attribute assignment |

## Practical Metaprogramming Patterns

### Auto-validation

```python
class ValidateMeta(type):
    """Auto-validate dataclass-like fields."""
    
    def __new__(mcs, name, bases, namespace):
        for attr, value in namespace.items():
            if isinstance(value, type) and attr.startswith("_"):
                namespace[attr] = (value, None)
        return super().__new__(mcs, name, bases, namespace)
```

### Auto-registration of subclasses

```python
class AutoRegister(type):
    """Metaclass that auto-registers subclasses."""
    _registry = {}
    
    def __init__(cls, name, bases, namespace):
        super().__init__(name, bases, namespace)
        if cls.__name__ != "BaseHandler":
            AutoRegister._registry[name] = cls

class BaseHandler(metaclass=AutoRegister):
    pass

class UserHandler(BaseHandler):
    pass

class OrderHandler(BaseHandler):
    pass

AutoRegister._registry
# {'UserHandler': ..., 'OrderHandler': ...}
```

### API for creating functions

```python
def make_getter(attribute):
    """Programmatically create accessor functions."""
    def getter(obj):
        return getattr(obj, attribute)
    getter.__name__ = f"get_{attribute}"
    return getter

get_name = make_getter("name")
person = {"name": "Alice"}
# get_name(person)  # Works with attribute access
```

## Best Practices

1. **Use metaprogramming sparingly** - it makes code harder to understand
2. **Prefer simple solutions** - decorators over metaclasses when possible
3. **Document metaprogramming clearly** - magic needs explanations
4. **Test extensively** - metaprogramming bugs are subtle
5. **Consider maintainability** - will other devs understand it?
6. **Use dataclasses/attrs** for most data modeling needs
7. **Profile before optimizing** with __slots__

## Exercises

1. Create a class decorator that adds `__eq__` based on instance attributes
2. Build a descriptor that logs every read/write access
3. Write a metaclass that enforces naming conventions (methods start with verbs)
4. Implement a mini-ORM with fields that auto-generate SQL
5. Create a singleton pattern using `__new__`
6. Use introspection to print all public methods of a class with signatures

## Next Steps
Continue to [Module 2: Async/Await Deep Dive](02-async.md)
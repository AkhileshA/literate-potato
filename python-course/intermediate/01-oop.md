# Module 1: Object-Oriented Programming (Intermediate)

## Learning Objectives
- Understand OOP principles: encapsulation, inheritance, polymorphism
- Create classes with proper attributes and methods
- Use special (dunder) methods
- Work with dataclasses

## Classes and Objects

```python
class Dog:
    """A simple dog class."""
    
    # Class attribute (shared by all instances)
    species = "Canis familiaris"
    
    # Constructor
    def __init__(self, name: str, age: int):
        self.name = name          # Instance attribute
        self.age = age
        self._tricks = []         # "Protected" by convention
    
    # Instance method
    def bark(self) -> str:
        return f"{self.name} says Woof!"
    
    # Another instance method
    def learn_trick(self, trick: str) -> None:
        self._tricks.append(trick)
    
    def __str__(self) -> str:
        return f"{self.name} ({self.age} years old)"

# Create instances
rex = Dog("Rex", 3)
buddy = Dog("Buddy", 5)

# Access attributes
print(rex.name)       # Rex
print(rex.species)    # Canis familiaris (class attribute)

# Call methods
print(rex.bark())
rex.learn_trick("sit")
```

## Instance, Class, Static Methods

```python
class MathUtils:
    """Demonstrates all three method types."""
    
    pi = 3.14159  # Class attribute
    
    # Instance method - has self
    def __init__(self, precision: int = 2):
        self.precision = precision
    
    def format_pi(self) -> str:
        """Instance method - uses self.precision."""
        return f"{self.pi:.{self.precision}f}"
    
    # Class method - has cls (accesses class, not instance)
    @classmethod
    def from_radians(cls, value: float) -> "MathUtils":
        """Alternative constructor."""
        return cls(precision=int(value * 10) % 10)
    
    # Static method - no self/cls (just a function in the class)
    @staticmethod
    def square(x: float) -> float:
        return x ** 2

# Usage
utils = MathUtils(precision=3)
utils.format_pi()      # 3.142
MathUtils.square(5)    # 25
MathUtils.from_radians(1.57)  # alternative constructor
```

## Inheritance

```python
class Animal:
    def __init__(self, name: str, sound: str):
        self.name = name
        self.sound = sound
    
    def make_sound(self) -> str:
        return f"{self.name} says {self.sound}"
    
    def describe(self) -> str:
        return f"An animal named {self.name}"

class Dog(Animal):
    def __init__(self, name: str):
        super().__init__(name, "Woof")  # Call parent's __init__
        self.tricks = []
    
    def fetch(self) -> str:
        return f"{self.name} fetches the ball!"
    
    # Override parent method
    def describe(self) -> str:
        return f"A dog named {self.name}"

class Cat(Animal):
    def __init__(self, name: str):
        super().__init__(name, "Meow")
    
    def purr(self) -> str:
        return f"{self.name} purrs"

# Usage
rex = Dog("Rex")
whiskers = Cat("Whiskers")

rex.make_sound()    # Rex says Woof (inherited)
rex.fetch()         # Rex fetches the ball!
rex.describe()      # A dog named Rex (overridden)

# isinstance checks
isinstance(rex, Dog)      # True
isinstance(rex, Animal)   # True
issubclass(Dog, Animal)   # True
```

### Multiple Inheritance

```python
class Flyable:
    def fly(self) -> str:
        return "Flying through the sky!"

class Swimmable:
    def swim(self) -> str:
        return "Swimming in the ocean!"

class Duck(Animal, Flyable, Swimmable):
    def __init__(self, name: str):
        super().__init__(name, "Quack")

duck = Duck("Daffy")
duck.fly()    # Flying through the sky!
duck.swim()   # Swimming in the ocean!
```

### Method Resolution Order (MRO)

```python
class A:
    def method(self):
        return "A"

class B(A):
    pass

class C(A):
    def method(self):
        return "C"

class D(B, C):
    pass

d = D()
d.method()      # "C" (C comes before A in MRO)
print(D.mro())  # [D, B, C, A, object]
```

## Encapsulation & Property

```python
class BankAccount:
    def __init__(self, owner: str, balance: float = 0):
        self.owner = owner
        self._balance = balance  # "Protected" (convention)
        self.__secret = "hidden"  # Name mangling (private)
    
    # Getter
    @property
    def balance(self) -> float:
        return self._balance
    
    # Setter with validation
    @balance.setter
    def balance(self, value: float) -> None:
        if value < 0:
            raise ValueError("Balance cannot be negative")
        self._balance = value
    
    # Property without setter = read-only
    @property
    def is_positive(self) -> bool:
        return self._balance > 0
    
    def deposit(self, amount: float) -> None:
        if amount <= 0:
            raise ValueError("Deposit must be positive")
        self._balance += amount
    
    def withdraw(self, amount: float) -> None:
        if amount > self._balance:
            raise ValueError("Insufficient funds")
        self._balance -= amount

# Usage
acct = BankAccount("Alice", 1000)
acct.deposit(500)
acct.balance          # 1500 (through getter)
acct.balance = 2000   # Through setter (validated)
# acct.balance = -100  # ValueError
# acct.__secret       # AttributeError (name mangled)
# acct._BankAccount__secret  # "hidden" (accesses the mangled name)
```

## Special Methods (Dunder Methods)

```python
class Point:
    def __init__(self, x: float, y: float):
        self.x = x
        self.y = y
    
    # Representation
    def __repr__(self) -> str:
        """Unambiguous repr for debugging."""
        return f"Point({self.x}, {self.y})"
    
    def __str__(self) -> str:
        """Human-readable string."""
        return f"({self.x}, {self.y})"
    
    # Arithmetic
    def __add__(self, other: "Point") -> "Point":
        return Point(self.x + other.x, self.y + other.y)
    
    def __sub__(self, other: "Point") -> "Point":
        return Point(self.x - other.x, self.y - other.y)
    
    def __mul__(self, scalar: float) -> "Point":
        return Point(self.x * scalar, self.y * scalar)
    
    # Comparison
    def __eq__(self, other) -> bool:
        return self.x == other.x and self.y == other.y
    
    def __lt__(self, other) -> bool:
        return self.distance_from_origin() < other.distance_from_origin()
    
    # Containment / iteration
    def __len__(self) -> int:
        return 2
    
    def __iter__(self):
        yield self.x
        yield self.y
    
    # Callable
    def __call__(self, scale: float) -> "Point":
        return self * scale
    
    def distance_from_origin(self) -> float:
        return (self.x ** 2 + self.y ** 2) ** 0.5

# Usage
p1 = Point(1, 2)
p2 = Point(3, 4)
p1 + p2           # Point(4, 6)
p1 == Point(1, 2) # True
p1(2)             # Point(2, 4) (callable)
list(p1)          # [1, 2]
```

## Abstract Base Classes

```python
from abc import ABC, abstractmethod

class Shape(ABC):
    """Abstract base class - cannot be instantiated directly."""
    
    @abstractmethod
    def area(self) -> float:
        """Every shape must implement area."""
        pass
    
    @abstractmethod
    def perimeter(self) -> float:
        """Every shape must implement perimeter."""
        pass
    
    # Concrete method with abstract methods
    def description(self) -> str:
        return f"Area: {self.area()}, Perimeter: {self.perimeter()}"

class Rectangle(Shape):
    def __init__(self, width: float, height: float):
        self.width = width
        self.height = height
    
    def area(self) -> float:
        return self.width * self.height
    
    def perimeter(self) -> float:
        return 2 * (self.width + self.height)

class Circle(Shape):
    def __init__(self, radius: float):
        self.radius = radius
    
    def area(self) -> float:
        return 3.14159 * self.radius ** 2
    
    def perimeter(self) -> float:
        return 2 * 3.14159 * self.radius

# shape = Shape()  # TypeError - abstract
rect = Rectangle(3, 4)
circle = Circle(2)
rect.description()  # Area: 12, Perimeter: 14
```

## Composition over Inheritance

```python
class Engine:
    def __init__(self, hp: int):
        self.hp = hp
    
    def start(self) -> str:
        return f"Engine starting with {self.hp} HP"

class Transmission:
    def shift(self) -> str:
        return "Shifting gears"

class Car:
    """Composition: Car HAS-A Engine and Transmission."""
    def __init__(self, hp: int):
        self.engine = Engine(hp)
        self.transmission = Transmission()
        self.speed = 0
    
    def start(self) -> str:
        return self.engine.start()
    
    def accelerate(self) -> str:
        return self.transmission.shift()

my_car = Car(300)
my_car.start()  # Engine starting with 300 HP
```

## Dataclasses (Python 3.7+)

```python
from dataclasses import dataclass, field
from typing import List, Optional

@dataclass
class Product:
    """Dataclass - auto-generates __init__, __repr__, __eq__."""
    name: str
    price: float
    quantity: int = 0
    tags: List[str] = field(default_factory=list)  # Mutable default
    
    @property
    def total_value(self) -> float:
        return self.price * self.quantity

# Usage
p1 = Product("Laptop", 999.99, 2)
p2 = Product("Laptop", 999.99, 2)
p1 == p2                    # True (auto __eq__)
print(p1)                   # Product(name='Laptop', price=999.99, quantity=2, tags=[])
```

### Dataclass Options

```python
from dataclasses import dataclass, field, asdict, astuple

@dataclass(frozen=True)  # Immutable
class Coordinates:
    x: float
    y: float

# frozenset-like hashable
c1 = Coordinates(1, 2)
# c1.x = 5  # FrozenInstanceError

@dataclass(order=True)
class Player:
    score: int
    name: str = ""
    # order=True adds __lt__, __le__, __gt__, __ge__

@dataclass
class Config:
    debug: bool = False
    max_retries: int = 3
    
    def __post_init__(self):
        """Validate after init."""
        if self.max_retries < 0:
            raise ValueError("max_retries cannot be negative")

# Conversion
config = Config()
asdict(config)      # {'debug': False, 'max_retries': 3}
astuple(config)     # (False, 3)
```

## Slots for Performance

```python
class Point:
    """__slots__ saves memory by not creating __dict__."""
    __slots__ = ("x", "y")
    
    def __init__(self, x: float, y: float):
        self.x = x
        self.y = y

# Memory: __dict__ (~96 bytes per object) saved
# Limitation: cannot add new attributes
```

## Practical Example: E-commerce System

```python
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from datetime import datetime
from typing import List

class PaymentProcessor(ABC):
    @abstractmethod
    def process_payment(self, amount: float) -> str:
        pass

class CreditCardProcessor(PaymentProcessor):
    def process_payment(self, amount: float) -> str:
        return f"Credit card payment of ${amount} processed"

class PayPalProcessor(PaymentProcessor):
    def process_payment(self, amount: float) -> str:
        return f"PayPal payment of ${amount} processed"

@dataclass
class Product:
    name: str
    price: float
    sku: str

@dataclass
class Order:
    order_id: str
    products: List[Product] = field(default_factory=list)
    created_at: datetime = field(default_factory=datetime.now)
    
    def add_product(self, product: Product) -> None:
        self.products.append(product)
    
    @property
    def total(self) -> float:
        return sum(p.price for p in self.products)
    
    def checkout(self, processor: PaymentProcessor) -> str:
        """Strategy pattern - any processor works."""
        return processor.process_payment(self.total)

# Usage
order = Order(order_id="ORD-001")
order.add_product(Product("Keyboard", 49.99, "KB-01"))
order.add_product(Product("Mouse", 29.99, "MS-02"))
order.checkout(CreditCardProcessor())  # Strategy swap
order.checkout(PayPalProcessor())
```

## Best Practices

1. **Favor Composition over Inheritance** where possible
2. **Single Responsibility**: One class, one reason to change
3. **Interface Segregation**: Don't force methods on clients
4. **Use Dataclasses** for simple data containers
5. **Design for Extension**: Use ABCs for polymorphic behavior
6. **Immutability**: Use frozen dataclasses for value objects

## Exercises

1. Create a `Vehicle` hierarchy (Car, Truck, Motorcycle) with abstract methods
2. Build a `Bank` system with accounts, transactions, and error handling
3. Implement a `ShoppingCart` using dataclasses with `total` and `apply_discount`
4. Create a custom iterable `RangedList` that supports slicing, iteration, and equality
5. Design a shape hierarchy with area/perimeter calculations using ABCs
6. Add a `__call__` method to a class to make it callable

## Next Steps
Continue to [Module 2: Decorators & Generators](02-decorators-generators.md)
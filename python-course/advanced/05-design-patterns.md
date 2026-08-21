# Module 5: Design Patterns (Advanced)

## Learning Objectives
- Understand classic GoF patterns
- Apply Python-specific patterns
- Learn functional patterns
- Use creational, structural, behavioral patterns

## What are Design Patterns?

> "A design pattern is a reusable solution to a commonly occurring problem in software design."

Patterns are **guidelines**, not rules. Python's dynamic features often simplify patterns.

## Creational Patterns

### Singleton

```python
# Pythonic singleton using __new__
class Database:
    _instance = None
    
    def __new__(cls):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
            cls._instance.connection = None
        return cls._instance

db1 = Database()
db2 = Database()
print(db1 is db2)  # True

# With threading safety
import threading

class ThreadSafeDatabase:
    _instance = None
    _lock = threading.Lock()
    
    def __new__(cls):
        if cls._instance is None:
            with cls._lock:
                if cls._instance is None:  # Double-checked locking
                    cls._instance = super().__new__(cls)
        return cls._instance

# Alternative: module-level singleton (Pythonic!)
# module: database.py
class _Database:
    pass

database = _Database()  # Import this singleton directly
```

### Factory Method

```python
from abc import ABC, abstractmethod

class Notification(ABC):
    @abstractmethod
    def send(self, message: str) -> None:
        pass

class EmailNotification(Notification):
    def send(self, message: str) -> None:
        print(f"Sending email: {message}")

class SMSNotification(Notification):
    def send(self, message: str) -> None:
        print(f"Sending SMS: {message}")

class PushNotification(Notification):
    def send(self, message: str) -> None:
        print(f"Sending push: {message}")

class NotificationFactory:
    """Factory creates the right notification type."""
    @staticmethod
    def create(notification_type: str) -> Notification:
        factories = {
            "email": EmailNotification,
            "sms": SMSNotification,
            "push": PushNotification,
        }
        try:
            return factories[notification_type]()
        except KeyError:
            raise ValueError(f"Unknown type: {notification_type}")

# Usage - client doesn't know concrete classes
def notify_user(user, message, channel="email"):
    notification = NotificationFactory.create(channel)
    notification.send(message)
```

### Abstract Factory

```python
class Button(ABC):
    @abstractmethod
    def render(self) -> str:
        pass

class Checkbox(ABC):
    @abstractmethod
    def render(self) -> str:
        pass

class DarkButton(Button):
    def render(self) -> str:
        return "Dark button"

class DarkCheckbox(Checkbox):
    def render(self) -> str:
        return "Dark checkbox"

class LightButton(Button):
    def render(self) -> str:
        return "Light button"

class LightCheckbox(Checkbox):
    def render(self) -> str:
        return "Light checkbox"

class ThemeFactory(ABC):
    @abstractmethod
    def create_button(self) -> Button:
        pass
    
    @abstractmethod
    def create_checkbox(self) -> Checkbox:
        pass

class DarkTheme(ThemeFactory):
    def create_button(self) -> Button:
        return DarkButton()
    
    def create_checkbox(self) -> Checkbox:
        return DarkCheckbox()

class LightTheme(ThemeFactory):
    def create_button(self) -> Button:
        return LightButton()
    
    def create_checkbox(self) -> Checkbox:
        return LightCheckbox()

# Usage
theme = DarkTheme()
button = theme.create_button()
checkbox = theme.create_checkbox()
```

### Builder

```python
class Pizza:
    def __init__(self):
        self.size = None
        self.cheese = False
        self.toppings = []
        self.dough = "regular"
    
    def __repr__(self):
        return f"Pizza(size={self.size}, cheese={self.cheese}, toppings={self.toppings})"


class PizzaBuilder:
    """Fluent builder for Pizza."""
    def __init__(self):
        self.pizza = Pizza()
    
    def size(self, size: str) -> "PizzaBuilder":
        self.pizza.size = size
        return self
    
    def with_cheese(self) -> "PizzaBuilder":
        self.pizza.cheese = True
        return self
    
    def add_topping(self, topping: str) -> "PizzaBuilder":
        self.pizza.toppings.append(topping)
        return self
    
    def with_dough(self, dough: str) -> "PizzaBuilder":
        self.pizza.dough = dough
        return self
    
    def build(self) -> Pizza:
        return self.pizza

# Usage - readable construction
pizza = (
    PizzaBuilder()
    .size("large")
    .with_cheese()
    .add_topping("pepperoni")
    .add_topping("mushrooms")
    .with_dough("thin")
    .build()
)
```

### Prototype

```python
import copy

class Document:
    def __init__(self, title: str, content: str):
        self.title = title
        self.content = content
        self.metadata = {}
    
    def clone(self, **overrides) -> "Document":
        """Clone with modifications."""
        clone = copy.deepcopy(self)
        for key, value in overrides.items():
            setattr(clone, key, value)
        return clone

# Template document
template = Document("Template", "Default content")
template.metadata["author"] = "Unknown"

# Create variations
report = template.clone(title="Q3 Report")
report.metadata["author"] = "Alice"
blog = template.clone(title="Blog Post")
```

## Structural Patterns

### Adapter

```python
# Adapt one interface to another
class LegacyAPI:
    def old_method(self, param: str) -> str:
        return f"Legacy: {param}"

class NewInterface:
    def new_method(self, param: str) -> str:
        raise NotImplementedError

class Adapter(NewInterface):
    """Adapts LegacyAPI to NewInterface."""
    def __init__(self, legacy: LegacyAPI):
        self.legacy = legacy
    
    def new_method(self, param: str) -> str:
        return self.legacy.old_method(param)

# Usage
legacy = LegacyAPI()
adapter = Adapter(legacy)
print(adapter.new_method("data"))  # Legacy: data
```

### Decorator (Structural)

```python
class Coffee:
    def cost(self) -> float:
        return 5.0
    
    def description(self) -> str:
        return "Coffee"


class MilkDecorator:
    """Adds milk to any coffee."""
    def __init__(self, coffee: Coffee):
        self._coffee = coffee
    
    def cost(self) -> float:
        return self._coffee.cost() + 1.5
    
    def description(self) -> str:
        return self._coffee.description() + ", milk"


class SugarDecorator:
    def __init__(self, coffee: Coffee):
        self._coffee = coffee
    
    def cost(self) -> float:
        return self._coffee.cost() + 0.5
    
    def description(self) -> str:
        return self._coffee.description() + ", sugar"

# Usage
coffee = Coffee()
coffee = MilkDecorator(coffee)
coffee = SugarDecorator(coffee)
print(coffee.description())  # Coffee, milk, sugar
print(coffee.cost())         # 7.0
```

### Facade

```python
class CPU:
    def start(self): return "CPU starting"
    def execute(self, data): return f"Executing {data}"

class Memory:
    def load(self, address, data): return f"Loading {data} at {address}"

class HardDrive:
    def read(self, sector): return f"Reading sector {sector}"


class Computer:
    """Facade - hides subsystem complexity."""
    def __init__(self):
        self.cpu = CPU()
        self.memory = Memory()
        self.drive = HardDrive()
    
    def start(self) -> list:
        """Simple interface to complex subsystem."""
        return [
            self.cpu.start(),
            self.memory.load(0, "boot_sector"),
            self.drive.read(0),
            self.cpu.execute("boot_sector"),
        ]

computer = Computer()
for step in computer.start():
    print(step)
```

### Proxy

```python
class Database:
    def query(self, sql: str) -> str:
        return f"Result of: {sql}"


class DatabaseProxy:
    """Adds caching and access control."""
    def __init__(self, db: Database):
        self.db = db
        self.cache = {}
        self.accessed = set()
    
    def query(self, sql: str, user: str) -> str:
        if user not in self.accessed:
            print(f"Logging access for {user}")
            self.accessed.add(user)
        
        if sql in self.cache:
            print(f"Cache hit: {sql}")
            return self.cache[sql]
        
        result = self.db.query(sql)
        self.cache[sql] = result
        return result

proxy = DatabaseProxy(Database())
proxy.query("SELECT 1", "alice")   # Cache miss
proxy.query("SELECT 1", "bob")     # Cache hit
```

## Behavioral Patterns

### Observer

```python
from abc import ABC, abstractmethod

class Observer(ABC):
    @abstractmethod
    def update(self, subject, **kwargs):
        pass


class Subject:
    """Observable that notifies observers of changes."""
    def __init__(self):
        self._observers = []
    
    def attach(self, observer: Observer):
        if observer not in self._observers:
            self._observers.append(observer)
    
    def detach(self, observer: Observer):
        self._observers.remove(observer)
    
    def notify(self, **kwargs):
        for observer in self._observers:
            observer.update(self, **kwargs)


class Stock(Subject):
    def __init__(self, symbol: str, price: float):
        super().__init__()
        self.symbol = symbol
        self._price = price
    
    @property
    def price(self) -> float:
        return self._price
    
    @price.setter
    def price(self, value: float):
        self._price = value
        self.notify(price=value)


class Trader(Observer):
    def __init__(self, name: str):
        self.name = name
    
    def update(self, subject, **kwargs):
        price = kwargs["price"]
        print(f"{self.name}: {subject.symbol} is now ${price}")

stock = Stock("AAPL", 150.0)
alice = Trader("Alice")
bob = Trader("Bob")
stock.attach(alice)
stock.attach(bob)
stock.price = 155.0
# Alice: AAPL is now $155.0
# Bob: AAPL is now $155.0
```

### Strategy

```python
from abc import ABC, abstractmethod

class PaymentStrategy(ABC):
    @abstractmethod
    def pay(self, amount: float) -> str:
        pass

class CreditCard(PaymentStrategy):
    def pay(self, amount: float) -> str:
        return f"Paid ${amount} via credit card"

class PayPal(PaymentStrategy):
    def pay(self, amount: float) -> str:
        return f"Paid ${amount} via PayPal"

class Crypto(PaymentStrategy):
    def pay(self, amount: float) -> str:
        return f"Paid ${amount} via crypto"

class Cart:
    """Context that uses a strategy."""
    def __init__(self, strategy: PaymentStrategy = None):
        self.strategy = strategy
        self.items = []
    
    def add_item(self, item: str, price: float):
        self.items.append((item, price))
    
    @property
    def total(self) -> float:
        return sum(price for _, price in self.items)
    
    def set_strategy(self, strategy: PaymentStrategy):
        self.strategy = strategy
    
    def checkout(self) -> str:
        if not self.strategy:
            raise ValueError("No payment strategy set")
        return self.strategy.pay(self.total)

cart = Cart()
cart.add_item("Book", 20.0)
cart.set_strategy(CreditCard())
print(cart.checkout())       # Paid $20.0 via credit card
cart.set_strategy(PayPal())
print(cart.checkout())       # Paid $20.0 via PayPal
```

### Template Method

```python
from abc import ABC, abstractmethod

class DataProcessor(ABC):
    """Template with fixed algorithm structure."""
    
    def process(self, data) -> object:
        """Template method - defines algorithm skeleton."""
        cleaned = self.clean(data)
        validated = self.validate(cleaned)
        transformed = self.transform(validated)
        return self.save(transformed)
    
    @abstractmethod
    def clean(self, data):
        pass
    
    def validate(self, data):
        """Default implementation - can be overridden."""
        if not data:
            raise ValueError("Empty data")
        return data
    
    @abstractmethod
    def transform(self, data):
        pass
    
    def save(self, data):
        print(f"Saving: {data}")
        return data


class JSONProcessor(DataProcessor):
    def clean(self, data):
        return data.strip()
    
    def transform(self, data):
        import json
        return json.loads(data)


class CSVProcessor(DataProcessor):
    def clean(self, data):
        return data.replace("\r", "")
    
    def transform(self, data):
        return data.split(",")
```

### Command

```python
from abc import ABC, abstractmethod

class Command(ABC):
    @abstractmethod
    def execute(self):
        pass
    
    @abstractmethod
    def undo(self):
        pass


class TextEditor:
    def __init__(self):
        self.text = ""
    
    def insert(self, text: str, position: int = None):
        position = position or len(self.text)
        self.text = self.text[:position] + text + self.text[position:]
        return position
    
    def delete(self, start: int, end: int):
        removed = self.text[start:end]
        self.text = self.text[:start] + self.text[end:]
        return removed


class InsertCommand(Command):
    def __init__(self, editor: TextEditor, text: str):
        self.editor = editor
        self.text = text
        self.position = None
    
    def execute(self):
        self.position = self.editor.insert(self.text)
    
    def undo(self):
        start = self.position - len(self.text)
        self.editor.delete(start, self.position)


class DeleteCommand(Command):
    def __init__(self, editor: TextEditor, start: int, end: int):
        self.editor = editor
        self.start = start
        self.end = end
        self.removed = ""
    
    def execute(self):
        self.removed = self.editor.delete(self.start, self.end)
    
    def undo(self):
        self.editor.insert(self.removed, self.start)


class History:
    """Manages undo/redo stack."""
    def __init__(self):
        self.undo_stack = []
        self.redo_stack = []
    
    def execute(self, command: Command):
        command.execute()
        self.undo_stack.append(command)
        self.redo_stack.clear()
    
    def undo(self):
        if self.undo_stack:
            cmd = self.undo_stack.pop()
            cmd.undo()
            self.redo_stack.append(cmd)
    
    def redo(self):
        if self.redo_stack:
            cmd = self.redo_stack.pop()
            cmd.execute()
            self.undo_stack.append(cmd)

editor = TextEditor()
history = History()
history.execute(InsertCommand(editor, "Hello "))
history.execute(InsertCommand(editor, "World"))
history.undo()
history.undo()
print(editor.text)  # ""
```

### Iterator

```python
class Range:
    """Custom iterator."""
    def __init__(self, start: int, end: int, step: int = 1):
        self.current = start
        self.end = end
        self.step = step
    
    def __iter__(self):
        return self
    
    def __next__(self):
        if self.current >= self.end:
            raise StopIteration
        value = self.current
        self.current += self.step
        return value

for i in Range(0, 5):
    print(i)  # 0 1 2 3 4

# Generators are the Pythonic iterator
def gen_range(start: int, end: int, step: int = 1):
    current = start
    while current < end:
        yield current
        current += step
```

## Pythonic Pattern Alternatives

```python
# 1. Singleton -> Module-level object
# 2. Iterator -> Generator
# 3. Observer -> Event system / callbacks
# 4. Factory -> dict of constructors
# 5. Strategy -> First-class functions
# 6. Command -> Function + closure
# 7. Prototype -> copy module
# 8. Builder -> dataclass + defaults

# Pythonic strategy
strategies = {
    "credit_card": lambda amount: f"Paid via credit: {amount}",
    "paypal": lambda amount: f"Paid via paypal: {amount}",
    "crypto": lambda amount: f"Paid via crypto: {amount}",
}
result = strategies["paypal"](100.0)
```

## Best Practices

1. **Prefer Pythonic solutions** over literal GoF implementations
2. **Use patterns to communicate** - not for their own sake
3. **Start simple** - add patterns when complexity demands
4. **YAGNI** - don't over-engineer
5. **Match pattern to problem** - not problem to pattern
6. **Combine patterns** - they work well together

## Exercises

1. Implement a Singleton logger that all modules share
2. Build an Observer-based stock notification system
3. Create a Strategy pattern for data compression (zip, gzip, lzma)
4. Implement a Command pattern with undo for a text editor
5. Use the Builder pattern for a URL/HTTP request builder
6. Refactor a factory with many `if/elif` into a dict-based registry

## Next Steps
Continue to [Module 6: Security Best Practices](06-security.md)
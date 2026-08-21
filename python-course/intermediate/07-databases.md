# Module 7: Database Integration (Intermediate)

## Learning Objectives
- Work with SQLite (built-in)
- Use SQLAlchemy ORM
- Write raw SQL with psycopg2
- Handle database transactions
- Use connection pooling

## SQLite (Built-in)

```python
import sqlite3
from pathlib import Path

# Connect (creates file if doesn't exist)
conn = sqlite3.connect("mydb.db")
cursor = conn.cursor()

# In-memory database (for tests)
# conn = sqlite3.connect(":memory:")
```

### Create Tables

```python
import sqlite3

conn = sqlite3.connect("mydb.db")
cursor = conn.cursor()

cursor.execute("""
CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    email TEXT UNIQUE NOT NULL,
    age INTEGER,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
)
""")

conn.commit()
```

### Insert Data

```python
# Safe parameterized queries (prevent SQL injection)
user = ("Alice", "alice@example.com", 30)
cursor.execute(
    "INSERT INTO users (name, email, age) VALUES (?, ?, ?)",
    user,
)

# Insert multiple
users = [
    ("Bob", "bob@example.com", 25),
    ("Carol", "carol@example.com", 35),
]
cursor.executemany(
    "INSERT INTO users (name, email, age) VALUES (?, ?, ?)",
    users,
)

conn.commit()
print(cursor.lastrowid)  # Last inserted row id
```

### Query Data

```python
# Fetch all
cursor.execute("SELECT * FROM users")
rows = cursor.fetchall()  # List of tuples
for row in rows:
    print(row)

# Fetch one
cursor.execute("SELECT * FROM users WHERE email = ?", ("alice@example.com",))
user = cursor.fetchone()

# Fetch with conditions
cursor.execute("SELECT name, age FROM users WHERE age > ? ORDER BY age DESC", (18,))
users = cursor.fetchall()

# Using row factory for dict-like access
conn.row_factory = sqlite3.Row
cursor.execute("SELECT * FROM users")
for row in cursor:
    print(row["name"], row["email"])
```

### Update and Delete

```python
# Update
cursor.execute(
    "UPDATE users SET age = ? WHERE name = ?",
    (31, "Alice"),
)

# Delete
cursor.execute("DELETE FROM users WHERE id = ?", (5,))

conn.commit()
print(cursor.rowcount)  # Rows affected
```

### Transactions

```python
conn = sqlite3.connect("mydb.db")
try:
    cursor = conn.cursor()
    cursor.execute("INSERT INTO users (name, email) VALUES (?, ?)", ("Dave", "dave@example.com"))
    cursor.execute("INSERT INTO users (name, email) VALUES (?, ?)", ("Eve", "eve@example.com"))
    conn.commit()  # Save both
except sqlite3.Error as e:
    conn.rollback()  # Undo all changes
    print(f"Error: {e}")
finally:
    conn.close()
```

### With Context Manager

```python
import sqlite3

# The connection context manager commits/rollbacks automatically
with sqlite3.connect("mydb.db") as conn:
    cursor = conn.cursor()
    cursor.execute("INSERT INTO users (name, email) VALUES (?, ?)", ("Frank", "frank@example.com"))
    # Auto-commit on success, auto-rollback on error
```

## SQLAlchemy ORM

```python
# pip install sqlalchemy
from sqlalchemy import create_engine, Column, Integer, String, Float, DateTime, ForeignKey
from sqlalchemy.orm import declarative_base, sessionmaker, relationship
from datetime import datetime

# Setup
engine = create_engine("sqlite:///shop.db", echo=False)
Session = sessionmaker(bind=engine)
Base = declarative_base()
```

### Define Models

```python
class User(Base):
    __tablename__ = "users"
    
    id = Column(Integer, primary_key=True)
    name = Column(String(100), nullable=False)
    email = Column(String(120), unique=True, nullable=False)
    created_at = Column(DateTime, default=datetime.utcnow)
    
    # Relationship
    orders = relationship("Order", back_populates="user")
    
    def __repr__(self):
        return f"<User {self.name}>"


class Product(Base):
    __tablename__ = "products"
    
    id = Column(Integer, primary_key=True)
    name = Column(String(100), nullable=False)
    price = Column(Float, nullable=False)
    stock = Column(Integer, default=0)


class Order(Base):
    __tablename__ = "orders"
    
    id = Column(Integer, primary_key=True)
    user_id = Column(Integer, ForeignKey("users.id"), nullable=False)
    created_at = Column(DateTime, default=datetime.utcnow)
    
    user = relationship("User", back_populates="orders")

# Create tables
Base.metadata.create_all(engine)
```

### CRUD Operations

```python
session = Session()

# CREATE
user = User(name="Alice", email="alice@example.com")
session.add(user)
session.commit()          # Save to DB
print(user.id)            # Now has ID

# Add multiple
session.add_all([
    User(name="Bob", email="bob@example.com"),
    User(name="Carol", email="carol@example.com"),
])
session.commit()

# READ
users = session.query(User).all()                    # All users
user = session.query(User).get(1)                    # By ID (deprecated, use get)
user = session.get(User, 1)                          # By ID
user = session.query(User).filter_by(name="Alice").first()
users = session.query(User).filter(User.age > 18).all()
users = session.query(User).order_by(User.name).all()

# UPDATE
user = session.get(User, 1)
user.name = "Alicia"
session.commit()

# DELETE
user = session.get(User, 1)
session.delete(user)
session.commit()

session.close()
```

### Query Filters

```python
from sqlalchemy import or_, and_, not_

# Complex queries
users = session.query(User).filter(
    and_(User.age >= 18, User.age <= 65),
).all()

users = session.query(User).filter(
    or_(User.email.like("%@gmail.com"), User.email.like("%@outlook.com"))
).all()

# In
users = session.query(User).filter(User.id.in_([1, 2, 3])).all()

# LIKE
users = session.query(User).filter(User.name.like("A%")).all()

# Join
results = (
    session.query(User, Order)
    .join(Order, User.id == Order.user_id)
    .all()
)

# Aggregation
from sqlalchemy import func
count = session.query(func.count(User.id)).scalar()
total = session.query(func.sum(Product.price)).scalar()
```

### Session Lifecycle

```python
# Session is a transaction boundary
from contextlib import contextmanager

@contextmanager
def get_session():
    """Provide a transactional scope."""
    session = Session()
    try:
        yield session
        session.commit()
    except Exception:
        session.rollback()
        raise
    finally:
        session.close()

# Usage
with get_session() as session:
    user = session.get(User, 1)
    user.age = 31
# Auto-commit on success
```

## psycopg2 (PostgreSQL)

```python
# pip install psycopg2-binary
import psycopg2
from psycopg2 import sql

# Connect
conn = psycopg2.connect(
    host="localhost",
    port=5432,
    dbname="mydb",
    user="postgres",
    password="password",
)

cursor = conn.cursor()

# Parameterized queries (use %s placeholders)
cursor.execute(
    "INSERT INTO users (name, email) VALUES (%s, %s)",
    ("Alice", "alice@example.com"),
)

# Dynamic table names need sql module
table = "users"
query = sql.SQL("SELECT * FROM {} WHERE email = %s").format(sql.Identifier(table))
cursor.execute(query, ("alice@example.com",))

conn.commit()
cursor.close()
conn.close()
```

## Connection Pooling

```python
# SQLAlchemy pooling (built-in)
from sqlalchemy import create_engine

# Default pool (QueuePool)
engine = create_engine(
    "postgresql://user:pass@localhost/mydb",
    pool_size=5,          # Max connections in pool
    max_overflow=10,      # Extra connections beyond pool_size
    pool_timeout=30,      # Seconds to wait for connection
    pool_recycle=1800,    # Recycle connections every 30 min
)

# For SQLite, use StaticPool for threading
from sqlalchemy.pool import StaticPool
engine = create_engine(
    "sqlite:///mydb.db",
    connect_args={"check_same_thread": False},
    poolclass=StaticPool,
)
```

## Redis (Key-Value Store)

```python
# pip install redis
import redis

# Connect
r = redis.Redis(host="localhost", port=6379, db=0, decode_responses=True)

# Strings
r.set("user:1:name", "Alice")
name = r.get("user:1:name")     # "Alice"
r.setex("temp:code", 300, "123456")  # Expires in 5 min

# Lists
r.lpush("tasks", "task1", "task2")
r.rpush("tasks", "task3")
r.lrange("tasks", 0, -1)  # All items

# Hashes
r.hset("user:1", mapping={"name": "Alice", "age": "30"})
r.hgetall("user:1")
r.hincrby("user:1", "age", 1)

# Sets
r.sadd("online", "user1", "user2")
r.sismember("online", "user1")

# Caching pattern
def get_data_with_cache(key: str, ttl: int = 300):
    cached = r.get(key)
    if cached:
        return json.loads(cached)
    
    data = expensive_database_query()
    r.setex(key, ttl, json.dumps(data))
    return data
```

## Database Design Best Practices

### Normalization (avoid duplication)

```python
# Denormalized (redundant data)
# orders table stores customer_name, customer_email on every order

# Normalized
# customers: id, name, email
# orders: id, customer_id, created_at
# Join when needed
```

### Indexes for performance

```python
# SQLAlchemy
from sqlalchemy import Index

class Order(Base):
    __tablename__ = "orders"
    
    id = Column(Integer, primary_key=True)
    user_id = Column(Integer, ForeignKey("users.id"), index=True)
    status = Column(String(20), index=True)
    created_at = Column(DateTime, index=True)
    
    __table_args__ = (
        Index("idx_user_status", "user_id", "status"),
    )

# Raw SQL
# CREATE INDEX idx_users_email ON users(email);
```

### Migration Strategy

```python
# Use Alembic for schema migrations
# pip install alembic

# alembic init alembic
# alembic revision --autogenerate -m "add orders table"
# alembic upgrade head

# Migration file (auto-generated)
"""
Revision ID: abc123
Revises: 
Create Date: 2024-01-01

"""
from alembic import op
import sqlalchemy as sa

revision = "abc123"
down_revision = None

def upgrade():
    op.create_table(
        "orders",
        sa.Column("id", sa.Integer(), primary_key=True),
        sa.Column("user_id", sa.Integer(), nullable=False),
        sa.Column("created_at", sa.DateTime(), server_default=sa.text("now()")),
    )

def downgrade():
    op.drop_table("orders")
```

## N+1 Query Problem

```python
# N+1: 1 query for users + N queries for each user's orders
users = session.query(User).all()
for user in users:
    orders = session.query(Order).filter_by(user_id=user.id).all()
    # N additional queries!

# Use eager loading / joins
from sqlalchemy.orm import joinedload

users = session.query(User).options(joinedload(User.orders)).all()
for user in users:
    orders = user.orders  # Already loaded, no extra query
```

## Repository Pattern

```python
from typing import Optional, List
from sqlalchemy.orm import Session


class UserRepository:
    """Encapsulate database operations for User."""
    
    def __init__(self, session: Session):
        self.session = session
    
    def get_by_id(self, user_id: int) -> Optional[User]:
        return self.session.get(User, user_id)
    
    def get_by_email(self, email: str) -> Optional[User]:
        return (
            self.session.query(User)
            .filter(User.email == email)
            .first()
        )
    
    def create(self, name: str, email: str) -> User:
        user = User(name=name, email=email)
        self.session.add(user)
        self.session.commit()
        return user
    
    def list_active(self) -> List[User]:
        return self.session.query(User).filter(User.is_active == True).all()
    
    def delete(self, user_id: int) -> bool:
        user = self.get_by_id(user_id)
        if user:
            self.session.delete(user)
            self.session.commit()
            return True
        return False

# Usage
repo = UserRepository(session)
alice = repo.create(name="Alice", email="alice@example.com")
```

## Best Practices

1. **Always use parameterized queries** - never f-string SQL
2. **Use ORM for complex domains**, raw SQL for complex queries
3. **Never trust user input** - validate before insert
4. **Use transactions** for multi-step operations
5. **Add indexes** on frequently queried columns
6. **Use migrations** (Alembic) for schema changes
7. **Close connections** - use context managers
8. **Handle connection failures** with retries

## Exercises

1. Create a SQLite database for a library with books and authors
2. Use SQLAlchemy to model a blog with users, posts, and comments
3. Implement a repository pattern for a Product model
4. Add Redis caching to a slow function
5. Write a migration script using Alembic
6. Create an in-memory database for tests

## Next Steps
Continue to [Module 8: Concurrency](08-concurrency.md)
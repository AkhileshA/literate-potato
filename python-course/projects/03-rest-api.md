# Project 3: REST API (Intermediate)

## Overview
Build a production-quality REST API with FastAPI, SQLAlchemy, and proper testing.

**Level**: Intermediate
**Skills**: FastAPI, SQLAlchemy, Pydantic, testing, authentication

## Requirements

### Core Features
1. CRUD operations for resources
2. SQLAlchemy models with PostgreSQL/SQLite
3. Request/response validation with Pydantic
4. Authentication (JWT)
5. Pagination and filtering
6. Comprehensive tests
7. OpenAPI documentation

## Setup

```bash
pip install fastapi uvicorn sqlalchemy pydantic pydantic-settings \
    python-jose[cryptography] passlib[bcrypt] python-multipart pytest
```

## Implementation Guide

### Step 1: Project Structure

```
api/
├── app/
│   ├── __init__.py
│   ├── main.py            # FastAPI app
│   ├── config.py          # Settings
│   ├── database.py        # DB setup
│   ├── models.py          # SQLAlchemy models
│   ├── schemas.py         # Pydantic schemas
│   ├── routers/
│   │   ├── __init__.py
│   │   ├── auth.py        # Login/register
│   │   ├── users.py       # User CRUD
│   │   └── items.py       # Item CRUD
│   ├── security.py        # Auth helpers
│   └── dependencies.py    # Shared dependencies
├── tests/
│   ├── conftest.py
│   ├── test_auth.py
│   ├── test_users.py
│   └── test_items.py
├── alembic/               # Migrations
├── requirements.txt
└── README.md
```

### Step 2: Configuration

```python
# app/config.py
from functools import lru_cache
from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    app_name: str = "My API"
    debug: bool = False
    database_url: str = "sqlite:///./dev.db"
    secret_key: str = "change-me-in-production"
    algorithm: str = "HS256"
    access_token_expire_minutes: int = 30
    
    class Config:
        env_file = ".env"


@lru_cache
def get_settings() -> Settings:
    return Settings()
```

### Step 3: Database Setup

```python
# app/database.py
from sqlalchemy import create_engine
from sqlalchemy.orm import sessionmaker, DeclarativeBase

from config import get_settings

settings = get_settings()

engine = create_engine(
    settings.database_url,
    connect_args={"check_same_thread": False} if settings.database_url.startswith("sqlite") else {},
)

SessionLocal = sessionmaker(autocommit=False, autoflush=False, bind=engine)


class Base(DeclarativeBase):
    pass


def get_db():
    """FastAPI dependency for database sessions."""
    db = SessionLocal()
    try:
        yield db
    finally:
        db.close()
```

### Step 4: Models

```python
# app/models.py
from datetime import datetime
from sqlalchemy import Column, Integer, String, Float, DateTime, Boolean, ForeignKey
from sqlalchemy.orm import relationship

from database import Base


class User(Base):
    __tablename__ = "users"
    
    id = Column(Integer, primary_key=True, index=True)
    email = Column(String, unique=True, index=True, nullable=False)
    username = Column(String, unique=True, index=True, nullable=False)
    hashed_password = Column(String, nullable=False)
    is_active = Column(Boolean, default=True)
    created_at = Column(DateTime, default=datetime.utcnow)
    
    items = relationship("Item", back_populates="owner")


class Item(Base):
    __tablename__ = "items"
    
    id = Column(Integer, primary_key=True, index=True)
    title = Column(String, index=True, nullable=False)
    description = Column(String)
    price = Column(Float, nullable=False)
    owner_id = Column(Integer, ForeignKey("users.id"), nullable=False)
    created_at = Column(DateTime, default=datetime.utcnow)
    
    owner = relationship("User", back_populates="items")
```

### Step 5: Schemas

```python
# app/schemas.py
from datetime import datetime
from typing import Optional, List
from pydantic import BaseModel, EmailStr, Field


class UserBase(BaseModel):
    email: EmailStr
    username: str = Field(min_length=3, max_length=50)


class UserCreate(UserBase):
    password: str = Field(min_length=8)


class UserUpdate(BaseModel):
    email: Optional[EmailStr] = None
    username: Optional[str] = None


class UserOut(UserBase):
    id: int
    is_active: bool
    created_at: datetime
    
    class Config:
        from_attributes = True


class ItemBase(BaseModel):
    title: str = Field(min_length=1, max_length=200)
    description: Optional[str] = None
    price: float = Field(ge=0)


class ItemCreate(ItemBase):
    pass


class ItemUpdate(BaseModel):
    title: Optional[str] = None
    description: Optional[str] = None
    price: Optional[float] = Field(default=None, ge=0)


class ItemOut(ItemBase):
    id: int
    owner_id: int
    created_at: datetime
    
    class Config:
        from_attributes = True


class Token(BaseModel):
    access_token: str
    token_type: str = "bearer"


class TokenData(BaseModel):
    user_id: Optional[int] = None
```

### Step 6: Security

```python
# app/security.py
from datetime import datetime, timedelta
from typing import Optional

from jose import JWTError, jwt
from passlib.context import CryptContext

from config import get_settings

settings = get_settings()
pwd_context = CryptContext(schemes=["bcrypt"], deprecated="auto")


def hash_password(password: str) -> str:
    return pwd_context.hash(password)


def verify_password(plain_password: str, hashed_password: str) -> bool:
    return pwd_context.verify(plain_password, hashed_password)


def create_access_token(user_id: int, expires_delta: Optional[timedelta] = None) -> str:
    expire = datetime.utcnow() + (
        expires_delta or timedelta(minutes=settings.access_token_expire_minutes)
    )
    payload = {"sub": str(user_id), "exp": expire}
    return jwt.encode(payload, settings.secret_key, algorithm=settings.algorithm)


def decode_token(token: str) -> Optional[int]:
    try:
        payload = jwt.decode(token, settings.secret_key, algorithms=[settings.algorithm])
        return int(payload.get("sub"))
    except (JWTError, TypeError, ValueError):
        return None
```

### Step 7: Dependencies

```python
# app/dependencies.py
from fastapi import Depends, HTTPException, status
from fastapi.security import OAuth2PasswordBearer
from sqlalchemy.orm import Session

from database import get_db
from models import User
from security import decode_token

oauth2_scheme = OAuth2PasswordBearer(tokenUrl="/api/auth/login")


def get_current_user(
    token: str = Depends(oauth2_scheme),
    db: Session = Depends(get_db),
) -> User:
    user_id = decode_token(token)
    if user_id is None:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid authentication credentials",
            headers={"WWW-Authenticate": "Bearer"},
        )
    
    user = db.get(User, user_id)
    if user is None or not user.is_active:
        raise HTTPException(status_code=401, detail="User not found or inactive")
    
    return user


def get_optional_user(
    token: str = Depends(oauth2_scheme),
    db: Session = Depends(get_db),
) -> Optional[User]:
    user_id = decode_token(token)
    if user_id is None:
        return None
    return db.get(User, user_id)
```

### Step 8: Auth Router

```python
# app/routers/auth.py
from datetime import timedelta
from fastapi import APIRouter, Depends, HTTPException, status
from fastapi.security import OAuth2PasswordRequestForm
from sqlalchemy.orm import Session

from database import get_db
from models import User
from schemas import Token, UserCreate, UserOut
from security import hash_password, verify_password, create_access_token
from config import get_settings

router = APIRouter(prefix="/api/auth", tags=["auth"])
settings = get_settings()


@router.post("/register", response_model=UserOut, status_code=status.HTTP_201_CREATED)
def register(user_data: UserCreate, db: Session = Depends(get_db)):
    # Check email uniqueness
    if db.query(User).filter(User.email == user_data.email).first():
        raise HTTPException(status_code=400, detail="Email already registered")
    
    if db.query(User).filter(User.username == user_data.username).first():
        raise HTTPException(status_code=400, detail="Username already taken")
    
    user = User(
        email=user_data.email,
        username=user_data.username,
        hashed_password=hash_password(user_data.password),
    )
    db.add(user)
    db.commit()
    db.refresh(user)
    return user


@router.post("/login", response_model=Token)
def login(
    form_data: OAuth2PasswordRequestForm = Depends(),
    db: Session = Depends(get_db),
):
    user = db.query(User).filter(User.username == form_data.username).first()
    if not user or not verify_password(form_data.password, user.hashed_password):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Incorrect username or password",
        )
    
    token = create_access_token(
        user.id,
        timedelta(minutes=settings.access_token_expire_minutes),
    )
    return Token(access_token=token)
```

### Step 9: Items Router

```python
# app/routers/items.py
from typing import Optional
from fastapi import APIRouter, Depends, HTTPException, status, Query
from sqlalchemy.orm import Session

from database import get_db
from dependencies import get_current_user
from models import Item, User
from schemas import ItemCreate, ItemUpdate, ItemOut

router = APIRouter(prefix="/api/items", tags=["items"])


@router.post("", response_model=ItemOut, status_code=status.HTTP_201_CREATED)
def create_item(
    item_data: ItemCreate,
    current_user: User = Depends(get_current_user),
    db: Session = Depends(get_db),
):
    item = Item(**item_data.model_dump(), owner_id=current_user.id)
    db.add(item)
    db.commit()
    db.refresh(item)
    return item


@router.get("", response_model=list[ItemOut])
def list_items(
    skip: int = Query(0, ge=0),
    limit: int = Query(100, ge=1, le=100),
    min_price: Optional[float] = Query(None, ge=0),
    db: Session = Depends(get_db),
):
    query = db.query(Item)
    if min_price is not None:
        query = query.filter(Item.price >= min_price)
    return query.offset(skip).limit(limit).all()


@router.get("/{item_id}", response_model=ItemOut)
def get_item(item_id: int, db: Session = Depends(get_db)):
    item = db.get(Item, item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    return item


@router.patch("/{item_id}", response_model=ItemOut)
def update_item(
    item_id: int,
    item_data: ItemUpdate,
    current_user: User = Depends(get_current_user),
    db: Session = Depends(get_db),
):
    item = db.get(Item, item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    
    # Ownership check
    if item.owner_id != current_user.id:
        raise HTTPException(status_code=403, detail="Not authorized")
    
    for field, value in item_data.model_dump(exclude_unset=True).items():
        setattr(item, field, value)
    
    db.commit()
    db.refresh(item)
    return item


@router.delete("/{item_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_item(
    item_id: int,
    current_user: User = Depends(get_current_user),
    db: Session = Depends(get_db),
):
    item = db.get(Item, item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    
    if item.owner_id != current_user.id:
        raise HTTPException(status_code=403, detail="Not authorized")
    
    db.delete(item)
    db.commit()
```

### Step 10: Main App

```python
# app/main.py
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from config import get_settings
from database import Base, engine
from routers import auth, items

settings = get_settings()

# Create tables (use Alembic in production)
Base.metadata.create_all(bind=engine)

app = FastAPI(
    title=settings.app_name,
    description="A REST API built with FastAPI",
    version="1.0.0",
)

# CORS
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # Restrict in production
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Routers
app.include_router(auth.router)
app.include_router(items.router)


@app.get("/")
def root():
    return {"message": "Welcome to the API", "docs": "/docs"}


@app.get("/health")
def health_check():
    return {"status": "ok"}
```

### Step 11: Tests

```python
# tests/conftest.py
import pytest
from fastapi.testclient import TestClient
from sqlalchemy import create_engine
from sqlalchemy.orm import sessionmaker
from sqlalchemy.pool import StaticPool

from app.database import Base, get_db
from app.main import app

# In-memory SQLite for tests
engine = create_engine(
    "sqlite://",
    connect_args={"check_same_thread": False},
    poolclass=StaticPool,
)
TestingSession = sessionmaker(bind=engine)


@pytest.fixture
def db_session():
    Base.metadata.create_all(bind=engine)
    session = TestingSession()
    try:
        yield session
    finally:
        session.close()
        Base.metadata.drop_all(bind=engine)


@pytest.fixture
def client(db_session):
    def override_get_db():
        try:
            yield db_session
        finally:
            pass
    
    app.dependency_overrides[get_db] = override_get_db
    yield TestClient(app)
    app.dependency_overrides.clear()


@pytest.fixture
def auth_headers(client):
    """Register a user and return auth headers."""
    client.post("/api/auth/register", json={
        "email": "test@example.com",
        "username": "testuser",
        "password": "strongpass123",
    })
    response = client.post("/api/auth/login", data={
        "username": "testuser",
        "password": "strongpass123",
    })
    token = response.json()["access_token"]
    return {"Authorization": f"Bearer {token}"}
```

```python
# tests/test_auth.py
def test_register_success(client):
    response = client.post("/api/auth/register", json={
        "email": "alice@example.com",
        "username": "alice",
        "password": "password123",
    })
    assert response.status_code == 201
    data = response.json()
    assert data["email"] == "alice@example.com"
    assert "password" not in data


def test_register_duplicate_email(client):
    payload = {
        "email": "bob@example.com",
        "username": "bob",
        "password": "password123",
    }
    client.post("/api/auth/register", json=payload)
    response = client.post("/api/auth/register", json=payload)
    assert response.status_code == 400


def test_login_success(client):
    client.post("/api/auth/register", json={
        "email": "carol@example.com",
        "username": "carol",
        "password": "password123",
    })
    response = client.post("/api/auth/login", data={
        "username": "carol",
        "password": "password123",
    })
    assert response.status_code == 200
    assert "access_token" in response.json()


def test_login_wrong_password(client):
    client.post("/api/auth/register", json={
        "email": "dave@example.com",
        "username": "dave",
        "password": "password123",
    })
    response = client.post("/api/auth/login", data={
        "username": "dave",
        "password": "wrongpassword",
    })
    assert response.status_code == 401
```

```python
# tests/test_items.py
def test_create_item(client, auth_headers):
    response = client.post("/api/items", headers=auth_headers, json={
        "title": "Test Item",
        "description": "A test item",
        "price": 19.99,
    })
    assert response.status_code == 201
    data = response.json()
    assert data["title"] == "Test Item"
    assert data["price"] == 19.99


def test_create_item_requires_auth(client):
    response = client.post("/api/items", json={
        "title": "No Auth",
        "price": 10.0,
    })
    assert response.status_code == 401


def test_list_items(client, auth_headers):
    client.post("/api/items", headers=auth_headers, json={
        "title": "Item 1", "price": 5.0,
    })
    client.post("/api/items", headers=auth_headers, json={
        "title": "Item 2", "price": 15.0,
    })
    response = client.get("/api/items")
    assert response.status_code == 200
    assert len(response.json()) == 2


def test_get_missing_item(client):
    response = client.get("/api/items/999")
    assert response.status_code == 404


def test_cannot_update_others_item(client, auth_headers):
    item = client.post("/api/items", headers=auth_headers, json={
        "title": "Mine", "price": 10.0,
    }).json()
    
    # New user
    client.post("/api/auth/register", json={
        "email": "other@example.com",
        "username": "other",
        "password": "password123",
    })
    other_login = client.post("/api/auth/login", data={
        "username": "other", "password": "password123",
    })
    other_headers = {"Authorization": f"Bearer {other_login.json()['access_token']}"}
    
    response = client.patch(
        f"/api/items/{item['id']}",
        headers=other_headers,
        json={"price": 1.0},
    )
    assert response.status_code == 403
```

## Run It

```bash
# Start server
uvicorn app.main:app --reload

# Interactive docs at:
# http://localhost:8000/docs
# http://localhost:8000/redoc

# Test
pytest
```

## Extensions

1. **Pagination links** - add `Link` header or pagination metadata
2. **Search** - full-text search on items
3. **Soft delete** - `deleted_at` instead of hard delete
4. **Rate limiting** - use slowapi
5. **Redis caching** - cache frequent GET endpoints
6. **Async version** - use async SQLAlchemy
7. **Refresh tokens** - for longer sessions
8. **Email verification** - send verification emails

## Acceptance Criteria

- [ ] All CRUD operations work with authentication
- [ ] Validation rejects bad input
- [ ] Ownership rules enforced
- [ ] Tests cover auth and CRUD
- [ ] `/docs` shows complete API documentation
- [ ] Token expiry works

## Showcase Tips
1. Deploy with Docker (see [deployment](../advanced/08-deployment.md))
2. Add comprehensive OpenAPI descriptions
3. Create a frontend that consumes the API
4. Add Swagger documentation screenshots to README

## Next Steps
Try [Project 4: Real-time Chat](04-realtime-chat.md) for WebSockets and async.
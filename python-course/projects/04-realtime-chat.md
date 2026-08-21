# Project 4: Real-time Chat (Advanced)

## Overview
Build a real-time chat application with WebSockets.

**Level**: Advanced
**Skills**: AsyncIO, WebSockets, async database, pub/sub, production deployment

## Requirements

### Core Features
1. WebSocket connections for real-time messaging
2. Multiple chat rooms
3. Message history from database
4. User presence (online/offline)
5. Typing indicators
6. Message persistence

### Stretch Features
- Private direct messages
- Redis pub/sub for multi-server scaling
- File/image sharing
- Read receipts
- Emoji reactions

## Setup

```bash
pip install fastapi uvicorn[standard] sqlalchemy asyncpg redis pytest pytest-asyncio
```

## Architecture

```
┌──────────┐  WebSocket  ┌──────────┐  DB writes  ┌──────────────┐
│  Client  │─────────────>│  Server  │────────────>│  PostgreSQL  │
└──────────┘              └────┬─────┘             └──────────────┘
                               │
                               │ pub/sub
                               |
                          ┌──────────┐
                          │   Redis  │
                          └──────────┘
```

## Implementation Guide

### Step 1: WebSocket Connection Manager

```python
# app/connection_manager.py
import asyncio
from collections import defaultdict
from typing import Dict, Set

from fastapi import WebSocket


class ConnectionManager:
    """Manage WebSocket connections per room."""
    
    def __init__(self):
        # room_name -> {user_id: WebSocket}
        self.connections: Dict[str, Dict[int, WebSocket]] = defaultdict(dict)
        self.lock = asyncio.Lock()
    
    async def connect(self, room: str, user_id: int, websocket: WebSocket) -> None:
        await websocket.accept()
        async with self.lock:
            self.connections[room][user_id] = websocket
    
    async def disconnect(self, room: str, user_id: int) -> None:
        async with self.lock:
            if user_id in self.connections[room]:
                del self.connections[room][user_id]
            if not self.connections[room]:
                del self.connections[room]
    
    async def send_to_user(self, room: str, user_id: int, message: dict) -> None:
        if user_id in self.connections.get(room, {}):
            await self.connections[room][user_id].send_json(message)
    
    async def broadcast(self, room: str, message: dict, exclude_user: int = None) -> None:
        async with self.lock:
            connections = list(self.connections.get(room, {}).items())
        for user_id, ws in connections:
            if user_id != exclude_user:
                try:
                    await ws.send_json(message)
                except Exception:
                    # Connection might be closed - clean up
                    await self.disconnect(room, user_id)
    
    def get_online_users(self, room: str) -> Set[int]:
        return set(self.connections.get(room, {}).keys())

manager = ConnectionManager()
```

### Step 2: Async Database

```python
# app/database.py
from sqlalchemy.ext.asyncio import create_async_engine, AsyncSession
from sqlalchemy.orm import declarative_base, sessionmaker
from sqlalchemy import Column, Integer, String, DateTime, ForeignKey, Text, func
from datetime import datetime

DATABASE_URL = "postgresql+asyncpg://user:pass@localhost/chatdb"

engine = create_async_engine(DATABASE_URL, echo=False)
AsyncSessionLocal = sessionmaker(engine, class_=AsyncSession, expire_on_commit=False)
Base = declarative_base()


class User(Base):
    __tablename__ = "users"
    
    id = Column(Integer, primary_key=True)
    username = Column(String(50), unique=True, nullable=False)
    created_at = Column(DateTime, default=func.now())


class Room(Base):
    __tablename__ = "rooms"
    
    id = Column(Integer, primary_key=True)
    name = Column(String(100), unique=True, nullable=False)
    created_at = Column(DateTime, default=func.now())


class Message(Base):
    __tablename__ = "messages"
    
    id = Column(Integer, primary_key=True)
    room_id = Column(Integer, ForeignKey("rooms.id"), nullable=False, index=True)
    user_id = Column(Integer, ForeignKey("users.id"), nullable=False, index=True)
    content = Column(Text, nullable=False)
    created_at = Column(DateTime, default=func.now())


async def get_db():
    async with AsyncSessionLocal() as session:
        yield session
```

### Step 3: Redis Pub/Sub for Multi-Server

```python
# app/redis_client.py
import json
import asyncio
import redis.asyncio as aioredis
from typing import Optional

class RedisPubSub:
    """Publish and subscribe to chat messages."""
    
    def __init__(self, url: str = "redis://localhost:6379/0"):
        self.redis = aioredis.from_url(url, decode_responses=True)
        self.pubsub = None
        self._subscriber_lock = asyncio.Lock()
    
    async def publish(self, channel: str, message: dict) -> None:
        """Publish a message to a channel."""
        await self.redis.publish(channel, json.dumps(message))
    
    async def subscribe(self, channel: str) -> None:
        """Subscribe to a channel."""
        if self.pubsub is None:
            self.pubsub = self.redis.pubsub()
        await self.pubsub.subscribe(channel)
    
    async def get_message(self, timeout: float = 0.01) -> Optional[dict]:
        """Poll for new messages."""
        if self.pubsub is None:
            return None
        message = await self.pubsub.get_message(ignore_subscribe_messages=True, timeout=timeout)
        if message and message.get("type") == "message":
            return json.loads(message["data"])
        return None
    
    async def close(self) -> None:
        if self.pubsub:
            await self.pubsub.close()
        await self.redis.close()

redis_pubsub = RedisPubSub()
```

### Step 4: Chat Service

```python
# app/chat_service.py
import asyncio
import json
from datetime import datetime
from typing import List, Optional

from sqlalchemy import select, desc
from sqlalchemy.ext.asyncio import AsyncSession

from models import Message, Room, User
from connection_manager import manager
from redis_client import redis_pubsub


class ChatService:
    """Business logic for chat."""
    
    @staticmethod
    async def save_message(
        session: AsyncSession,
        room_id: int,
        user_id: int,
        content: str,
    ) -> Message:
        message = Message(room_id=room_id, user_id=user_id, content=content)
        session.add(message)
        await session.commit()
        await session.refresh(message)
        return message
    
    @staticmethod
    async def get_history(
        session: AsyncSession,
        room_id: int,
        limit: int = 50,
        before_id: Optional[int] = None,
    ) -> List[Message]:
        query = (
            select(Message)
            .where(Message.room_id == room_id)
            .order_by(desc(Message.id))
            .limit(limit)
        )
        if before_id:
            query = query.where(Message.id < before_id)
        result = await session.execute(query)
        return list(result.scalars().all())
    
    @staticmethod
    async def send_message(room_id: int, message: Message, username: str) -> None:
        """Send to Redis pub/sub AND local connections."""
        payload = {
            "type": "message",
            "data": {
                "id": message.id,
                "room_id": room_id,
                "user_id": message.user_id,
                "username": username,
                "content": message.content,
                "created_at": message.created_at.isoformat(),
            },
        }
        
        # Publish for other servers
        await redis_pubsub.publish(f"room:{room_id}", payload)
        
        # Deliver locally
        await manager.broadcast(f"room:{room_id}", payload)
    
    @staticmethod
    async def send_presence(room_id: int, user_id: int, username: str, online: bool) -> None:
        payload = {
            "type": "presence",
            "data": {
                "user_id": user_id,
                "username": username,
                "online": online,
            },
        }
        await redis_pubsub.publish(f"room:{room_id}", payload)
        await manager.broadcast(f"room:{room_id}", payload, exclude_user=user_id)
    
    @staticmethod
    async def send_typing(room_id: int, user_id: int, is_typing: bool) -> None:
        payload = {
            "type": "typing",
            "data": {"user_id": user_id, "is_typing": is_typing},
        }
        await manager.broadcast(f"room:{room_id}", payload, exclude_user=user_id)
```

### Step 5: Redis Listener Task

```python
# app/redis_listener.py
import asyncio
from connection_manager import manager


class RedisListener:
    """Background task that relays cross-server messages."""
    
    def __init__(self, redis_pubsub):
        self.redis_pubsub = redis_pubsub
        self.running = False
    
    async def start(self, rooms: list[int]) -> None:
        """Subscribe to all room channels and start listening."""
        self.running = True
        for room_id in rooms:
            await self.redis_pubsub.subscribe(f"room:{room_id}")
        asyncio.create_task(self._listen())
    
    async def _listen(self) -> None:
        while self.running:
            message = await self.redis_pubsub.get_message()
            if message:
                # Already delivered locally? No - relay to local websockets
                room_id = message.get("data", {}).get("room_id")
                if room_id:
                    await manager.broadcast(f"room:{room_id}", message)
            await asyncio.sleep(0.01)
    
    async def stop(self) -> None:
        self.running = False

redis_listener = RedisListener(redis_pubsub)
```

### Step 6: Chat WebSocket Endpoint

```python
# app/routers/chat.py
import asyncio
from fastapi import APIRouter, WebSocket, WebSocketDisconnect, Depends
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from connection_manager import manager
from chat_service import ChatService
from database import get_db, Message, User, Room
from redis_client import redis_pubsub
from redis_listener import redis_listener

router = APIRouter(prefix="/ws", tags=["chat"])


@router.websocket("/rooms/{room_id}")
async def chat_websocket(
    websocket: WebSocket,
    room_id: int,
    user_id: int,
    db: AsyncSession = Depends(get_db),
):
    """Main chat WebSocket endpoint."""
    channel = f"room:{room_id}"
    
    # Validate user and room exist
    user = await db.get(User, user_id)
    room = await db.get(Room, room_id)
    if not user or not room:
        await websocket.close(code=4404, reason="Not found")
        return
    
    # Connect
    await manager.connect(channel, user_id, websocket)
    await redis_pubsub.subscribe(channel)
    
    # Notify others
    await ChatService.send_presence(room_id, user.id, user.username, online=True)
    
    try:
        while True:
            # Receive message
            data = await websocket.receive_json()
            msg_type = data.get("type")
            
            if msg_type == "message":
                content = data.get("content", "").strip()
                if not content:
                    continue
                if len(content) > 4000:
                    content = content[:4000]
                
                # Save to DB
                message = await ChatService.save_message(db, room_id, user.id, content)
                
                # Distribute
                await ChatService.send_message(room_id, message, user.username)
            
            elif msg_type == "typing":
                await ChatService.send_typing(room_id, user.id, data.get("is_typing", False))
            
            elif msg_type == "history":
                messages = await ChatService.get_history(
                    db, room_id,
                    limit=data.get("limit", 50),
                    before_id=data.get("before_id"),
                )
                history = [{
                    "id": m.id,
                    "user_id": m.user_id,
                    "content": m.content,
                    "created_at": m.created_at.isoformat(),
                } for m in reversed(messages)]
                await manager.send_to_user(channel, user.id, {
                    "type": "history",
                    "data": history,
                })
    
    except WebSocketDisconnect:
        pass
    except Exception as e:
        print(f"WebSocket error: {e}")
    finally:
        # Cleanup
        await manager.disconnect(channel, user_id)
        await ChatService.send_presence(room_id, user.id, user.username, online=False)
```

### Step 7: Presence Service

```python
# app/presence.py
import asyncio
from datetime import datetime, timedelta
from collections import defaultdict

class PresenceTracker:
    """Track heartbeat-based presence."""
    
    def __init__(self, timeout_seconds: int = 60):
        self.timeout = timeout_seconds
        self._heartbeats: dict = defaultdict(dict)
    
    def update(self, room_id: int, user_id: int) -> None:
        self._heartbeats[room_id][user_id] = datetime.utcnow()
    
    def is_online(self, room_id: int, user_id: int) -> bool:
        last = self._heartbeats[room_id].get(user_id)
        if not last:
            return False
        return datetime.utcnow() - last < timedelta(seconds=self.timeout)
    
    def prune(self) -> list:
        """Remove stale heartbeats, return expired users."""
        expired = []
        now = datetime.utcnow()
        for room_id, users in self._heartbeats.items():
            for user_id, last_seen in list(users.items()):
                if now - last_seen > timedelta(seconds=self.timeout):
                    expired.append((room_id, user_id))
                    del users[user_id]
        return expired

presence = PresenceTracker()


async def heartbeat_loop():
    """Background task to clean up stale presence."""
    while True:
        expired = presence.prune()
        for room_id, user_id in expired:
            await manager.broadcast(f"room:{room_id}", {
                "type": "presence",
                "data": {"user_id": user_id, "online": False},
            })
        await asyncio.sleep(10)
```

### Step 8: Main App with Background Tasks

```python
# app/main.py
from contextlib import asynccontextmanager
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
import asyncio

from database import Base, engine, AsyncSessionLocal, Room
from routers import chat
from redis_listener import redis_listener
from presence import heartbeat_loop


@asynccontextmanager
async def lifespan(app: FastAPI):
    """Setup/teardown for background tasks."""
    # Create tables
    async with engine.begin() as conn:
        await conn.run_sync(Base.metadata.create_all)
    
    # Load rooms for Redis subscription
    async with AsyncSessionLocal() as session:
        rooms = await session.execute(select(Room.id))
        room_ids = [r.id for r in rooms.scalars()]
    
    # Start background tasks
    await redis_listener.start(room_ids)
    heartbeat_task = asyncio.create_task(heartbeat_loop())
    
    yield  # App runs here
    
    # Cleanup
    heartbeat_task.cancel()
    await redis_listener.stop()


app = FastAPI(title="Realtime Chat", lifespan=lifespan)
app.include_router(chat.router)


@app.get("/")
async def root():
    return {"message": "Realtime Chat API"}


@app.get("/health")
async def health():
    return {"status": "ok"}
```

## Client Example

```javascript
// static/chat.js
const ws = new WebSocket(`ws://localhost:8000/ws/rooms/1?user_id=1`);

ws.onopen = () => {
    console.log('Connected');
    ws.send(JSON.stringify({ type: 'history', limit: 50 }));
};

ws.onmessage = (event) => {
    const msg = JSON.parse(event.data);
    switch (msg.type) {
        case 'message':
            appendMessage(msg.data);
            break;
        case 'presence':
            updatePresence(msg.data);
            break;
        case 'typing':
            showTyping(msg.data.user_id, msg.data.is_typing);
            break;
        case 'history':
            renderHistory(msg.data);
            break;
    }
};

function sendMessage(content) {
    ws.send(JSON.stringify({ type: 'message', content }));
}
```

## Testing WebSockets

```python
# tests/test_chat.py
import pytest
import asyncio
from fastapi.testclient import TestClient


def test_websocket_chat(client: TestClient):
    with client.websocket_connect("/ws/rooms/1?user_id=1") as ws1:
        # First message is presence notification (may come)
        ws1.receive_json()  # presence or nothing
        
        # Connect a second client
        with client.websocket_connect("/ws/rooms/1?user_id=2") as ws2:
            # ws2 receives presence of user 1
            presence = ws2.receive_json()
            assert presence["type"] == "presence"
            
            # Send message
            ws1.send_json({"type": "message", "content": "Hello world"})
            
            # Both receive the message
            msg1 = ws1.receive_json()
            msg2 = ws2.receive_json()
            
            # One of them is the message
            received = [m for m in (msg1, msg2) if m["type"] == "message"]
            assert received
            assert received[0]["data"]["content"] == "Hello world"
```

## Deployment

### Docker Compose

```yaml
version: "3.8"

services:
  app:
    build: .
    ports:
      - "8000:8000"
    environment:
      - DATABASE_URL=postgresql+asyncpg://postgres:postgres@db/chatdb
      - REDIS_URL=redis://redis:6379/0
    depends_on:
      - db
      - redis
    deploy:
      replicas: 2   # Multi-server demo

  db:
    image: postgres:16
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
      POSTGRES_DB: chatdb

  redis:
    image: redis:7

  nginx:
    image: nginx:alpine
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
    ports:
      - "80:80"
    depends_on:
      - app
```

### nginx.conf (WebSocket proxy)

```nginx
events {}

http {
    upstream chat_backend {
        server app:8000;
    }
    
    server {
        listen 80;
        
        location / {
            proxy_pass http://chat_backend;
            proxy_http_version 1.1;
            proxy_set_header Upgrade $http_upgrade;
            proxy_set_header Connection "upgrade";
            proxy_set_header Host $host;
            proxy_read_timeout 86400;
        }
    }
}
```

## Scaling Strategy

```
Single server (dev):
  Client ──WebSocket──> App ──> SQLite
  
Multi-server (prod):
  Client ──> LB ──> App A ──┐
                        ├──> Redis pub/sub
  Client ──> LB ──> App B ──┘
                        └──> PostgreSQL

  - LB handles sticky sessions (least-connections)
  - Redis broadcasts between servers
  - PostgreSQL stores message history
  - App A's messages reach App B's clients via Redis
```

## Acceptance Criteria

- [ ] Two clients can exchange messages in real-time
- [ ] Messages persist and are retrievable with history
- [ ] Presence updates broadcast to all clients
- [ ] Typing indicators work
- [ ] Multiple rooms isolated from each other
- [ ] WebSocket disconnects handled cleanly
- [ ] Scales to multiple servers with Redis

## Showcase Tips
1. Deploy with Docker Compose
2. Add a simple web frontend
3. Add private messaging with a separate room scheme
4. Add read receipts and message status
5. Record a demo video of multi-client chat

## Next Steps
Try [Project 5: ML Pipeline](05-ml-pipeline.md) for the data science workflow.
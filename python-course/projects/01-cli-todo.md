# Project 1: CLI Todo App (Beginner)

## Overview
Build a command-line todo application that persists tasks to a JSON file.

**Level**: Beginner
**Skills**: Functions, file I/O, error handling, argparse

## Requirements

### Core Features
1. Add tasks with description and optional priority
2. List tasks (all, or filter by status)
3. Mark tasks as complete
4. Delete tasks
5. Search tasks by keyword
6. Persist tasks between runs

### Stretch Features
- Due dates with reminders
- Categories/tags
- Statistics (completed today, completion rate)
- Export to CSV
- Colors in terminal output

## Design

### Data Model

```python
{
    "id": 1,
    "description": "Buy groceries",
    "priority": "high",       # low, medium, high
    "status": "pending",      # pending, completed
    "created_at": "2024-01-01T10:00:00",
    "completed_at": null
}
```

### File Structure

```
todo/
├── todo.py          # Main CLI entry point
├── storage.py       # File persistence
├── models.py        # Data models
├── tests/
│   └── test_todo.py
└── requirements.txt
```

## Implementation Guide

### Step 1: Data Model

```python
# models.py
from dataclasses import dataclass, field
from datetime import datetime
from typing import Optional


@dataclass
class Task:
    description: str
    priority: str = "medium"
    id: int = 0
    status: str = "pending"
    created_at: datetime = field(default_factory=datetime.now)
    completed_at: Optional[datetime] = None
    
    def complete(self) -> None:
        self.status = "completed"
        self.completed_at = datetime.now()
    
    def to_dict(self) -> dict:
        return {
            "id": self.id,
            "description": self.description,
            "priority": self.priority,
            "status": self.status,
            "created_at": self.created_at.isoformat(),
            "completed_at": self.completed_at.isoformat() if self.completed_at else None,
        }
    
    @classmethod
    def from_dict(cls, data: dict) -> "Task":
        task = cls(
            id=data["id"],
            description=data["description"],
            priority=data["priority"],
            status=data["status"],
        )
        task.created_at = datetime.fromisoformat(data["created_at"])
        if data.get("completed_at"):
            task.completed_at = datetime.fromisoformat(data["completed_at"])
        return task
```

### Step 2: Storage Layer

```python
# storage.py
import json
from pathlib import Path
from typing import List
from models import Task


class TaskStorage:
    """Handles task persistence."""
    
    def __init__(self, path: Path = Path("tasks.json")):
        self.path = path
        self._tasks: List[Task] = []
        self._next_id = 1
        self._load()
    
    def _load(self) -> None:
        if self.path.exists():
            data = json.loads(self.path.read_text())
            self._tasks = [Task.from_dict(item) for item in data.get("tasks", [])]
            self._next_id = max([t.id for t in self._tasks], default=0) + 1
    
    def _save(self) -> None:
        data = {"tasks": [t.to_dict() for t in self._tasks]}
        self.path.write_text(json.dumps(data, indent=2))
    
    def add(self, description: str, priority: str) -> Task:
        task = Task(
            id=self._next_id,
            description=description,
            priority=priority,
        )
        self._next_id += 1
        self._tasks.append(task)
        self._save()
        return task
    
    def list_tasks(self, status: str = None) -> List[Task]:
        if status is None:
            return self._tasks
        return [t for t in self._tasks if t.status == status]
    
    def complete(self, task_id: int) -> Task:
        task = self.get(task_id)
        task.complete()
        self._save()
        return task
    
    def delete(self, task_id: int) -> None:
        task = self.get(task_id)
        self._tasks.remove(task)
        self._save()
    
    def get(self, task_id: int) -> Task:
        for task in self._tasks:
            if task.id == task_id:
                return task
        raise KeyError(f"Task {task_id} not found")
```

### Step 3: CLI Interface

```python
# todo.py
import argparse
from storage import TaskStorage
from models import Task

PRIORITY_ORDER = {"high": 0, "medium": 1, "low": 2}


def format_task(task: Task) -> str:
    status_icon = "[x]" if task.status == "completed" else "[ ]"
    return f"{status_icon} {task.id:3d}. {task.description} ({task.priority})"


def add_task(args, storage: TaskStorage) -> None:
    task = storage.add(args.description, args.priority)
    print(f"Added task {task.id}: {task.description}")


def list_tasks(args, storage: TaskStorage) -> None:
    tasks = storage.list_tasks(args.status)
    if not tasks:
        print("No tasks found.")
        return
    
    for task in sorted(tasks, key=lambda t: PRIORITY_ORDER[t.priority]):
        print(format_task(task))
    pending = sum(1 for t in tasks if t.status == "pending")
    print(f"\n{pending} pending, {len(tasks)} total")


def complete_task(args, storage: TaskStorage) -> None:
    try:
        task = storage.complete(args.id)
        print(f"Completed: {task.description}")
    except KeyError as e:
        print(f"Error: {e}")


def delete_task(args, storage: TaskStorage) -> None:
    try:
        storage.delete(args.id)
        print(f"Deleted task {args.id}")
    except KeyError as e:
        print(f"Error: {e}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Manage your tasks")
    subparsers = parser.add_subparsers(dest="command", required=True)
    
    # add
    add_parser = subparsers.add_parser("add", help="Add a new task")
    add_parser.add_argument("description", help="Task description")
    add_parser.add_argument(
        "-p", "--priority",
        choices=["high", "medium", "low"],
        default="medium",
        help="Task priority",
    )
    add_parser.set_defaults(func=add_task)
    
    # list
    list_parser = subparsers.add_parser("list", help="List tasks")
    list_parser.add_argument(
        "-s", "--status",
        choices=["pending", "completed"],
        help="Filter by status",
    )
    list_parser.set_defaults(func=list_tasks)
    
    # complete
    complete_parser = subparsers.add_parser("complete", help="Complete a task")
    complete_parser.add_argument("id", type=int, help="Task ID")
    complete_parser.set_defaults(func=complete_task)
    
    # delete
    delete_parser = subparsers.add_parser("delete", help="Delete a task")
    delete_parser.add_argument("id", type=int, help="Task ID")
    delete_parser.set_defaults(func=delete_task)
    
    storage = TaskStorage()
    args = parser.parse_args()
    args.func(args, storage)


if __name__ == "__main__":
    main()
```

### Step 4: Tests

```python
# tests/test_todo.py
import pytest
from pathlib import Path
from tempfile import TemporaryDirectory
from storage import TaskStorage
from models import Task


@pytest.fixture
def storage(tmp_path: Path) -> TaskStorage:
    """Create storage with a temp file."""
    return TaskStorage(tmp_path / "tasks.json")


def test_add_task(storage: TaskStorage):
    task = storage.add("Buy milk", "high")
    assert task.id == 1
    assert task.description == "Buy milk"
    assert task.priority == "high"
    assert task.status == "pending"


def test_add_persists(storage: TaskStorage):
    storage.add("Buy milk", "high")
    storage2 = TaskStorage(storage.path)
    tasks = storage2.list_tasks()
    assert len(tasks) == 1
    assert tasks[0].description == "Buy milk"


def test_complete_task(storage: TaskStorage):
    task = storage.add("Do laundry", "low")
    completed = storage.complete(task.id)
    assert completed.status == "completed"
    assert completed.completed_at is not None


def test_complete_missing_task(storage: TaskStorage):
    with pytest.raises(KeyError):
        storage.complete(999)


def test_delete_task(storage: TaskStorage):
    task = storage.add("Clean room", "medium")
    storage.delete(task.id)
    assert storage.list_tasks() == []


def test_filter_by_status(storage: TaskStorage):
    t1 = storage.add("Task 1", "high")
    storage.add("Task 2", "low")
    storage.complete(t1.id)
    pending = storage.list_tasks("pending")
    completed = storage.list_tasks("completed")
    assert len(pending) == 1
    assert len(completed) == 1
```

## Extensions

### 1. Search

```python
def search(storage: TaskStorage, keyword: str) -> List[Task]:
    keyword = keyword.lower()
    return [t for t in storage.list_tasks() if keyword in t.description.lower()]
```

### 2. Due Dates

```python
from datetime import date

@dataclass
class Task:
    # ... existing fields
    due_date: Optional[date] = None
    
    @property
    def overdue(self) -> bool:
        if self.due_date is None or self.status == "completed":
            return False
        return self.due_date < date.today()
```

### 3. Terminal Colors

```python
COLORS = {
    "high": "\033[91m",     # Red
    "medium": "\033[93m",   # Yellow
    "low": "\033[92m",      # Green
    "reset": "\033[0m",
}

def colored(text: str, color: str) -> str:
    return f"{COLORS[color]}{text}{COLORS['reset']}"
```

## Acceptance Criteria

- [ ] `python todo.py add "Buy groceries"` adds a task
- [ ] `python todo.py list` shows all tasks sorted by priority
- [ ] `python todo.py complete 1` marks task complete
- [ ] `python todo.py delete 1` removes a task
- [ ] Tasks survive program restart
- [ ] All tests pass with `pytest`

## Showcase Tips
1. Add a `--json` flag for scriptable output
2. Use `rich` library for beautiful terminal output
3. Add keyboard shortcuts with `curses`
4. Sync with a real API (e.g., Todoist)

## Next Steps
Try [Project 2: Web Scraper](02-web-scraper.md) to practice APIs and parsing.
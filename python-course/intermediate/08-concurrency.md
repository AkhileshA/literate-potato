# Module 8: Concurrency (Intermediate)

## Learning Objectives
- Understand threading, multiprocessing, async
- Know when to use each approach
- Handle shared state safely
- Use ThreadPoolExecutor and ProcessPoolExecutor

## Concurrency vs Parallelism

```
Concurrency: Multiple tasks making progress (interleaved)
Parallelism: Multiple tasks running simultaneously (multicore)

Concurrency is about structure, parallelism is about execution.
```

## Three Approaches

| Feature | Threading | Multiprocessing | AsyncIO |
|---------|-----------|-----------------|---------|
| Best for | I/O-bound | CPU-bound | I/O-bound |
| Uses | Multiple threads | Multiple processes | Single thread |
| GIL | Yes (limited) | No (separate processes) | N/A |
| Memory | Shared | Separate | Shared |
| Overhead | Low | High | Very low |
| Complexity | Medium | Medium | Medium |

## Threading

```python
import threading
import time

def worker(name: str, duration: float):
    print(f"Worker {name} starting")
    time.sleep(duration)
    print(f"Worker {name} finished")

# Create and start threads
threads = []
for i in range(3):
    t = threading.Thread(target=worker, args=(f"T{i}", 2))
    threads.append(t)
    t.start()

# Wait for all
for t in threads:
    t.join()

print("All done")
```

### Thread Pools (Recommended)

```python
from concurrent.futures import ThreadPoolExecutor
import time

def fetch_url(url: str) -> str:
    time.sleep(1)  # Simulate network I/O
    return f"Fetched {url}"

# Simple usage
with ThreadPoolExecutor(max_workers=4) as executor:
    results = list(executor.map(fetch_url, ["url1", "url2", "url3", "url4"]))
# All fetch_url calls run concurrently (4 at a time)

# Submit individual tasks
with ThreadPoolExecutor() as executor:
    futures = [executor.submit(fetch_url, f"url{i}") for i in range(5)]
    for future in futures:
        print(future.result())

# Threads for I/O-bound work
# 4 seconds sequential
# 1 second with 4 workers
```

### Shared State and Locks

```python
import threading

counter = 0
lock = threading.Lock()

def increment():
    global counter
    for _ in range(100000):
        with lock:  # Protect critical section
            counter += 1

threads = [threading.Thread(target=increment) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()

print(counter)  # 400000 (correct, protected by lock)
```

### RLock, Semaphore, Events

```python
import threading

# RLock - reentrant (same thread can acquire multiple times)
rlock = threading.RLock()
with rlock:
    with rlock:  # OK - same thread
        pass

# Semaphore - limit concurrency
semaphore = threading.Semaphore(3)  # Max 3 concurrent

def limited_work():
    with semaphore:
        time.sleep(1)
        print("Doing work")

# Event - signal between threads
event = threading.Event()

def waiter():
    print("Waiting for event...")
    event.wait()
    print("Event received!")

def signaler():
    time.sleep(2)
    event.set()  # Notify waiter

threading.Thread(target=waiter).start()
threading.Thread(target=signaler).start()

# Queue for thread-safe data sharing
from queue import Queue

q = Queue(maxsize=10)
q.put("item")       # Thread-safe
item = q.get()      # Thread-safe (blocks if empty)
```

## Multiprocessing

```python
import multiprocessing
import time

def cpu_bound(n: int) -> int:
    """Pure CPU work - benefits from multiprocessing."""
    return sum(i * i for i in range(n))

if __name__ == "__main__":
    # Create processes
    with multiprocessing.Pool(processes=4) as pool:
        results = pool.map(cpu_bound, [1000000, 2000000, 3000000])
    
    # Or use ProcessPoolExecutor (recommended)
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(max_workers=4) as executor:
        results = list(executor.map(cpu_bound, [1000000, 2000000, 3000000]))
```

### The GIL (Global Interpreter Lock)

```python
# The GIL allows only ONE thread to execute Python bytecode at a time
# Implications:
# - Threads DON'T speed up CPU-bound Python code
# - Threads DO speed up I/O-bound code (release GIL during I/O)
# - Multiprocessing bypasses GIL (separate interpreters)

# CPU-bound -> Multiprocessing
# I/O-bound -> Threads or AsyncIO
# Mixed -> Depends on bottleneck
```

### Process Pool for CPU Work

```python
from concurrent.futures import ProcessPoolExecutor
import math

def compute_primes(limit: int) -> int:
    """Count primes up to limit - CPU intensive."""
    count = 0
    for n in range(2, limit):
        if all(n % i != 0 for i in range(2, int(math.sqrt(n)) + 1)):
            count += 1
    return count

with ProcessPoolExecutor(max_workers=4) as executor:
    results = list(executor.map(compute_primes, [100000, 200000, 300000, 400000]))

print(results)
```

## AsyncIO

```python
import asyncio

async def fetch(url: str) -> str:
    """Coroutine - runs concurrently with others."""
    await asyncio.sleep(1)  # Simulate I/O
    return f"Fetched {url}"

async def main():
    # Run tasks concurrently
    tasks = [
        asyncio.create_task(fetch(f"url{i}"))
        for i in range(5)
    ]
    results = await asyncio.gather(*tasks)
    return results

# Run the event loop
results = asyncio.run(main())
print(results)  # All 5 complete in ~1 second, not 5
```

### Key AsyncIO Concepts

```python
import asyncio

# 1. async def - defines a coroutine
async def coroutine():
    return 42

# 2. await - suspends coroutine, yields to event loop
async def example():
    result = await coroutine()
    return result

# 3. Tasks - schedule coroutines concurrently
async def concurrent():
    task1 = asyncio.create_task(coroutine())
    task2 = asyncio.create_task(coroutine())
    r1, r2 = await asyncio.gather(task1, task2)

# 4. Timeouts
async def with_timeout():
    try:
        result = await asyncio.wait_for(coroutine(), timeout=5)
    except asyncio.TimeoutError:
        print("Timed out")

# 5. Run blocking code in thread pool
async def mixed():
    loop = asyncio.get_event_loop()
    result = await loop.run_in_executor(None, blocking_function)
```

### Real Example: Concurrent HTTP

```python
import asyncio
import httpx

async def fetch(client: httpx.AsyncClient, url: str) -> dict:
    response = await client.get(url)
    return response.json()

async def fetch_all(urls: list[str]) -> list[dict]:
    async with httpx.AsyncClient() as client:
        tasks = [fetch(client, url) for url in urls]
        return await asyncio.gather(*tasks)

urls = [
    "https://jsonplaceholder.typicode.com/posts/1",
    "https://jsonplaceholder.typicode.com/posts/2",
    "https://jsonplaceholder.typicode.com/posts/3",
]

results = asyncio.run(fetch_all(urls))
```

### Semaphores in AsyncIO

```python
import asyncio
import httpx

async def fetch_with_limit(client, url, semaphore):
    async with semaphore:  # Limit concurrent requests
        response = await client.get(url)
        return response.json()

async def main():
    semaphore = asyncio.Semaphore(10)  # Max 10 concurrent
    async with httpx.AsyncClient() as client:
        tasks = [
            fetch_with_limit(client, url, semaphore)
            for url in urls
        ]
        results = await asyncio.gather(*tasks)
```

## When to Use What

### I/O-bound tasks (network, disk, database)
```python
# Threads or asyncio
# Downloading 100 files: threads/async cut time dramatically
def download_files(urls: list[str]):
    with ThreadPoolExecutor(max_workers=10) as executor:
        return list(executor.map(download, urls))
```

### CPU-bound tasks (computation, processing)
```python
# Multiprocessing
# Image processing, data analysis, heavy math
def process_data(items: list):
    with ProcessPoolExecutor() as executor:
        return list(executor.map(heavy_computation, items))
```

### Mixed workloads
```python
# Combination
# HTTP + parsing: threads for I/O, then parallelize parsing
with ThreadPoolExecutor(max_workers=4) as thread_pool:
    html_pages = list(thread_pool.map(fetch_html, urls))
with ProcessPoolExecutor() as process_pool:
    parsed = list(process_pool.map(parse_html, html_pages))
```

## Thread Safety in Practice

### Immutable approach (preferred)

```python
# Mutable shared state requires locks
shared_list = []
def add_item(item):
    with lock:
        shared_list.append(item)

# Return values instead of mutating shared state
def process_item(item):
    return transform(item)

results = executor.map(process_item, items)  # No shared state needed
```

### Local State

```python
# Thread-local storage
import threading

local = threading.local()

def set_user(user):
    local.user = user  # Each thread has its own

def get_user():
    return getattr(local, "user", None)
```

## Practical Example: Web Scraper

```python
from concurrent.futures import ThreadPoolExecutor, as_completed
import time
import requests

def scrape_page(url: str) -> tuple[str, int]:
    """Fetch a page and return its size."""
    response = requests.get(url, timeout=10)
    return url, len(response.content)

urls = [
    "https://example.com",
    "https://python.org",
    "https://github.com",
    "https://stackoverflow.com",
    "https://google.com",
]

# Sequential: 5 URLs x 1s = 5s
# start = time.time()
# results = [scrape_page(url) for url in urls]

# Concurrent: max(5s/5 workers) = 1s
start = time.time()
with ThreadPoolExecutor(max_workers=5) as executor:
    future_to_url = {executor.submit(scrape_page, url): url for url in urls}
    for future in as_completed(future_to_url):
        url, size = future.result()
        print(f"{url}: {size} bytes")

print(f"Total time: {time.time() - start:.2f}s")
```

## Best Practices

1. **Use pools** (`ThreadPoolExecutor`/`ProcessPoolExecutor`) not raw threads
2. **Prefer asyncio** for high-concurrency I/O (thousands of connections)
3. **Never share mutable state** without locks
4. **Use `queue.Queue`** for producer-consumer patterns
5. **Always join/wait** for threads and processes
6. **Handle exceptions** in worker functions
7. **Test concurrency carefully** - race conditions are hard to debug
8. **Use semaphores** to limit resource usage

## Exercises

1. Download 10 web pages concurrently with ThreadPoolExecutor and measure speedup
2. Compute CPU-intensive work in parallel with ProcessPoolExecutor
3. Write an async version of the page downloader with asyncio + httpx
4. Implement a producer-consumer pattern with a queue
5. Create a rate-limited concurrent API caller
6. Race condition demo: increment a counter with/without locks

## Next Steps

 **Congratulations! You've completed the Intermediate Level!**

Continue to:
- [Advanced Level: Module 1 - Metaprogramming](../advanced/01-metaprogramming.md)
- Or jump to [Project 3: REST API](../projects/03-rest-api.md)
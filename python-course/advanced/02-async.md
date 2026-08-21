# Module 2: Async/Await Deep Dive (Advanced)

## Learning Objectives
- Understand the async event loop internals
- Master task management and cancellation
- Use asyncio streams and queues
- Handle large-scale concurrency
- Avoid common async pitfalls

## The Event Loop

```python
import asyncio

async def main():
    print("Hello")
    await asyncio.sleep(1)
    print("World")

# How asyncio.run works:
# 1. Creates a new event loop
# 2. Runs main() coroutine on it
# 3. Closes loop after completion
asyncio.run(main())

# Manual loop control
loop = asyncio.new_event_loop()
try:
    loop.run_until_complete(main())
finally:
    loop.close()
```

### What happens during `await`?

```
Event loop timeline:
1. main() starts, hits await asyncio.sleep(1)
2. sleep(1) suspends main, registers timer
3. Event loop runs other ready tasks
4. Timer fires, sleep resumes main
5. main() finishes
```

## Task Management

```python
import asyncio

async def worker(name: str, delay: float):
    print(f"{name} starting")
    await asyncio.sleep(delay)
    print(f"{name} finished")
    return name

# create_task - schedule a coroutine
async def main():
    # Schedule tasks
    task1 = asyncio.create_task(worker("A", 1))
    task2 = asyncio.create_task(worker("B", 2))
    
    # Run and collect results
    results = await asyncio.gather(task1, task2)
    print(results)  # ['A', 'B']

# gather - run many concurrently
async def main_gather():
    tasks = [worker(f"W{i}", i * 0.5) for i in range(5)]
    results = await asyncio.gather(*tasks)
    print(results)
```

## Task Cancellation

```python
import asyncio

async def long_running():
    try:
        print("Starting long task")
        await asyncio.sleep(100)  # Would run forever
        print("Finished normally")
    except asyncio.CancelledError:
        print("Task was cancelled")
        # Cleanup here
        raise  # Always re-raise CancelledError

async def main():
    task = asyncio.create_task(long_running())
    await asyncio.sleep(1)
    task.cancel()  # Request cancellation
    try:
        await task
    except asyncio.CancelledError:
        print("Handled cancellation")

asyncio.run(main())
```

### Graceful Shutdown

```python
import asyncio

async def main():
    # Create tasks
    tasks = [asyncio.create_task(worker(i)) for i in range(5)]
    
    # Wait with timeout
    done, pending = await asyncio.wait(tasks, timeout=5)
    
    # Cancel pending
    for task in pending:
        task.cancel()
    
    # Wait for cancellations to complete
    results = await asyncio.gather(*pending, return_exceptions=True)
```

## Waiting Strategies

```python
import asyncio

async def task(delay: float, name: str):
    await asyncio.sleep(delay)
    return name

async def wait_strategies():
    tasks = [task(1, "A"), task(2, "B"), task(3, "C")]
    
    # Wait for ALL to complete
    all_done = await asyncio.gather(*tasks)
    
    # Wait for FIRST to complete
    tasks2 = [task(1, "A"), task(2, "B"), task(3, "C")]
    done, pending = await asyncio.wait(
        tasks2, return_when=asyncio.FIRST_COMPLETED
    )
    # done has 1 task, pending has 2
    
    # Wait for FIRST exception
    tasks3 = [task(1, "A"), task(2, "B"), task(3, "C")]
    done, pending = await asyncio.wait(
        tasks3, return_when=asyncio.FIRST_EXCEPTION
    )
```

## Timeouts and Limits

```python
import asyncio

# Simple timeout
async def main():
    try:
        result = await asyncio.wait_for(slow_task(), timeout=5)
    except asyncio.TimeoutError:
        print("Task timed out")
        # Note: wait_for cancels the task on timeout

# asyncio.timeout (Python 3.11+)
async def main_timeout():
    try:
        async with asyncio.timeout(5):
            result = await slow_task()
    except TimeoutError:
        print("Timed out")

# Timeout context manager (works with multiple awaits)
async def multi_await_timeout():
    try:
        async with asyncio.timeout(5):
            await task1()
            await task2()  # Total budget of 5s for both
            await task3()
    except TimeoutError:
        print("Overall time exceeded")

# Deadline (absolute time)
async def deadline_example():
    deadline = asyncio.get_running_loop().time() + 5
    async with asyncio.timeout_at(deadline):
        await slow_task()
```

## asyncio.Queue

```python
import asyncio
import random

async def producer(queue: asyncio.Queue):
    """Produce items."""
    for i in range(10):
        await queue.put(f"item-{i}")
        await asyncio.sleep(0.1)
    await queue.put(None)  # Sentinel: signal done

async def consumer(name: str, queue: asyncio.Queue):
    """Consume items."""
    while True:
        item = await queue.get()
        if item is None:
            queue.task_done()
            break
        print(f"{name} processing {item}")
        queue.task_done()
        await asyncio.sleep(random.random())

async def main():
    queue = asyncio.Queue(maxsize=5)  # Bounded queue
    
    # Start consumers
    consumers = [
        asyncio.create_task(consumer(f"C{i}", queue))
        for i in range(3)
    ]
    
    # Run producer
    await producer(queue)
    
    # Wait for all consumers
    await queue.join()
    for c in consumers:
        c.cancel()

asyncio.run(main())
```

## asyncio Streams (TCP/UDP)

```python
import asyncio

async def handle_client(reader: asyncio.StreamReader, writer: asyncio.StreamWriter):
    """Handle a single client connection."""
    addr = writer.get_extra_info("peername")
    print(f"Client connected: {addr}")
    
    while True:
        data = await reader.read(1024)
        if not data:
            break
        
        message = data.decode()
        print(f"Received: {message}")
        
        # Echo back
        writer.write(f"Echo: {message}".encode())
        await writer.drain()
    
    writer.close()
    await writer.wait_closed()

async def server():
    server = await asyncio.start_server(
        handle_client, "127.0.0.1", 8888
    )
    async with server:
        await server.serve_forever()

# Client
async def client():
    reader, writer = await asyncio.open_connection("127.0.0.1", 8888)
    writer.write("Hello server".encode())
    await writer.drain()
    data = await reader.read(100)
    print(f"Received: {data.decode()}")
    writer.close()
    await writer.wait_closed()
```

## Worker Pool Pattern

```python
import asyncio

async def worker(name: str, queue: asyncio.Queue):
    """Worker that processes tasks from queue."""
    while True:
        task = await queue.get()
        if task is None:
            break
        try:
            print(f"{name} doing {task}")
            await asyncio.sleep(0.5)
        finally:
            queue.task_done()
    print(f"{name} shutting down")

async def main():
    queue = asyncio.Queue()
    
    # Add tasks
    for i in range(20):
        await queue.put(f"task-{i}")
    
    # Add sentinels (one per worker)
    num_workers = 4
    for _ in range(num_workers):
        await queue.put(None)
    
    # Start workers
    workers = [
        asyncio.create_task(worker(f"W{i}", queue))
        for i in range(num_workers)
    ]
    
    # Wait for all to finish
    await asyncio.gather(*workers)

asyncio.run(main())
```

## Making Blocking Code Async

```python
import asyncio
import time

def blocking_function(x: int) -> int:
    """CPU/IO bound blocking function."""
    time.sleep(1)
    return x * 2

async def main():
    loop = asyncio.get_running_loop()
    
    # Run blocking function in thread pool
    result = await loop.run_in_executor(None, blocking_function, 21)
    
    # With custom executor
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = await asyncio.gather(
            *[loop.run_in_executor(pool, blocking_function, i) for i in range(8)]
        )
    
    # asyncio.to_thread (Python 3.9+)
    result = await asyncio.to_thread(blocking_function, 42)
```

## Limiting Concurrency

```python
import asyncio

async def limited_concurrency():
    semaphore = asyncio.Semaphore(10)  # Max 10 concurrent
    
    async def fetch_with_limit(url):
        async with semaphore:
            return await fetch(url)
    
    # Or use asyncio.gather with semaphore
    tasks = [fetch_with_limit(url) for url in many_urls]
    results = await asyncio.gather(*tasks)
```

### Batch Processing with Bar

```python
import asyncio

async def process_in_batches(items, batch_size=100, concurrency=10):
    """Process items in batches with limited concurrency."""
    results = []
    semaphore = asyncio.Semaphore(concurrency)
    
    for i in range(0, len(items), batch_size):
        batch = items[i:i + batch_size]
        
        async def process_item(item):
            async with semaphore:
                return await handle(item)
        
        batch_results = await asyncio.gather(
            *[process_item(item) for item in batch]
        )
        results.extend(batch_results)
    
    return results
```

## Common Pitfalls

### 1. Blocking the event loop

```python
# NEVER do this - blocks the entire event loop
async def bad():
    time.sleep(5)  # Blocks everything!
    return "done"

# Do this
async def good():
    await asyncio.sleep(5)  # Yields to event loop
    return "done"

# Or use to_thread for actual blocking work
async def good2():
    await asyncio.to_thread(time.sleep, 5)
```

### 2. Forgetting to await

```python
# Creates a coroutine but never runs it
async def bad():
    coro = some_async_function()  # NOT executed!
    return "done"

# Correct
async def good():
    result = await some_async_function()
    return result
```

### 3. Creating tasks and losing references

```python
# Task may be garbage collected before completion
async def bad():
    asyncio.create_task(background_job())  # No reference kept

# Keep references
async def good():
    task = asyncio.create_task(background_job())
    # ... eventually await it
    await task
```

### 4. Using sync libraries in async code

```python
# requests blocks the event loop
async def bad():
    response = requests.get(url)  # Blocking!
    return response.json()

# Use async HTTP client
import httpx
async def good():
    async with httpx.AsyncClient() as client:
        response = await client.get(url)
        return response.json()
```

## Real-World Pattern: HTTP Service

```python
import asyncio
import httpx
from typing import Any

class ConcurrentFetcher:
    """Fetch multiple URLs concurrently with retries."""
    
    def __init__(self, concurrency: int = 10, timeout: float = 10.0):
        self.semaphore = asyncio.Semaphore(concurrency)
        self.timeout = timeout
    
    async def fetch_one(self, client: httpx.AsyncClient, url: str) -> dict | None:
        async with self.semaphore:
            try:
                response = await client.get(url, timeout=self.timeout)
                response.raise_for_status()
                return response.json()
            except (httpx.TimeoutException, httpx.HTTPError) as e:
                print(f"Failed {url}: {e}")
                return None
    
    async def fetch_many(self, urls: list[str]) -> list[dict | None]:
        async with httpx.AsyncClient() as client:
            tasks = [self.fetch_one(client, url) for url in urls]
            return await asyncio.gather(*tasks)

# Usage
async def main():
    fetcher = ConcurrentFetcher(concurrency=5)
    urls = [f"https://jsonplaceholder.typicode.com/posts/{i}" for i in range(1, 21)]
    results = await fetcher.fetch_many(urls)
    print(f"Fetched {len([r for r in results if r])} of {len(urls)}")
```

## When NOT to use AsyncIO

```python
# 1. CPU-bound work
# asyncio doesn't help - GIL + single thread
async def bad_cpu_bound():
    await asyncio.sleep(0)  # Doesn't parallelize CPU work
    heavy_computation()     # Blocks event loop

# Use multiprocessing for CPU-bound
# ProcessPoolExecutor is the right tool

# 2. Simple scripts
# async adds complexity for little benefit
def simple_fetch():
    return requests.get(url)  # Fine for a one-off

# 3. Small number of I/O tasks
# Threads might be simpler
# async shines with HIGH concurrency (100s-1000s of connections)
```

## Best Practices

1. **Never block the event loop** - use async libraries or `to_thread`
2. **Use `asyncio.create_task`** for background work, keep references
3. **Always handle cancellation** in long-running tasks
4. **Set timeouts** on all external operations
5. **Use semaphores** to bound concurrency
6. **Prefer structured concurrency** (gather, TaskGroup)
7. **Test async code** with pytest-asyncio
8. **Monitor task exceptions** - unhandled exceptions are logged

## Exercises

1. Build a concurrent web crawler with bounded concurrency
2. Implement a producer-consumer pipeline with asyncio.Queue
3. Write a TCP chat server using asyncio streams
4. Create a task that can be paused/resumed with cancellation
5. Implement graceful shutdown that stops accepting new tasks
6. Measure the throughput difference between gather and sequential awaits

## Next Steps
Continue to [Module 3: Performance Optimization](03-performance.md)
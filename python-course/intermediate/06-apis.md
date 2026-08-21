# Module 6: Working with APIs (Intermediate)

## Learning Objectives
- Make HTTP requests with requests/httpx
- Handle authentication
- Parse and validate responses
- Build robust API clients
- Consume REST APIs properly

## HTTP Basics

```
Methods: GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS
Status codes:
  2xx - Success (200 OK, 201 Created, 204 No Content)
  3xx - Redirection (301, 302, 304)
  4xx - Client errors (400 Bad Request, 401 Unauthorized, 403 Forbidden, 404 Not Found)
  5xx - Server errors (500, 502, 503)
```

## requests Library

```python
import requests

# GET request
response = requests.get("https://api.github.com/users/octocat")
print(response.status_code)     # 200
print(response.headers)         # Response headers
print(response.json())          # Parse JSON
print(response.text)            # Raw text
```

### Parameters

```python
import requests

# Query parameters
params = {
    "q": "python",
    "sort": "stars",
    "per_page": 10,
}

# Method 1: params dict
response = requests.get(
    "https://api.github.com/search/repositories",
    params=params,
)
print(response.url)
# https://api.github.com/search/repositories?q=python&sort=stars&per_page=10

# Method 2: inline
response = requests.get(
    "https://api.github.com/search/repositories?q=python&per_page=10"
)
```

### Headers

```python
headers = {
    "User-Agent": "MyApp/1.0",
    "Accept": "application/json",
    "Authorization": "Bearer YOUR_TOKEN",
}

response = requests.get("https://api.example.com/data", headers=headers)
```

### POST Requests

```python
import requests

# Send JSON data
payload = {
    "title": "New Task",
    "description": "Do the thing",
    "priority": "high",
}

# Method 1: json= parameter (sets Content-Type: application/json)
response = requests.post(
    "https://api.example.com/tasks",
    json=payload,
    headers={"Authorization": "Bearer token"},
)

# Method 2: data= (form-encoded)
form_data = {"username": "alice", "password": "secret"}
response = requests.post(
    "https://api.example.com/login",
    data=form_data,
)

# Check response
print(response.status_code)     # 201
print(response.json())          # Created task
```

### Other Methods

```python
# PUT - replace resource
requests.put("https://api.example.com/tasks/1", json=updated_payload)

# PATCH - partial update
requests.patch("https://api.example.com/tasks/1", json={"priority": "low"})

# DELETE - remove resource
requests.delete("https://api.example.com/tasks/1")

# HEAD - headers only
requests.head("https://api.example.com/tasks/1")

# OPTIONS - allowed methods
requests.options("https://api.example.com/tasks")
```

## Error Handling

```python
import requests
from requests.exceptions import RequestException

def fetch_data(url: str, **kwargs) -> dict:
    try:
        response = requests.get(url, timeout=10, **kwargs)
        response.raise_for_status()  # Raises for 4xx/5xx
        return response.json()
    except requests.exceptions.Timeout:
        print("Request timed out")
        raise
    except requests.exceptions.ConnectionError:
        print("Connection failed")
        raise
    except requests.exceptions.HTTPError as e:
        print(f"HTTP error: {e.response.status_code}")
        raise
    except requests.exceptions.JSONDecodeError:
        print("Invalid JSON response")
        raise
    except RequestException as e:
        print(f"Request failed: {e}")
        raise
```

## Timeouts and Retries

```python
import requests
from urllib3.util.retry import Retry
from requests.adapters import HTTPAdapter

# Session with retries
session = requests.Session()

retry_strategy = Retry(
    total=3,                      # Max retries
    backoff_factor=0.5,           # Exponential backoff
    status_forcelist=[429, 500, 502, 503, 504],  # Retry on these
    allowed_methods=["GET", "POST"],             # Only retry safe methods
)

adapter = HTTPAdapter(max_retries=retry_strategy)
session.mount("https://", adapter)
session.mount("http://", adapter)

# Timeout: connect timeout, read timeout
response = session.get("https://api.example.com", timeout=(5, 30))
```

## Sessions (Connection Reuse)

```python
import requests

# Session reuses TCP connection - much faster for multiple requests
session = requests.Session()

# Set defaults for all requests
session.headers.update({
    "User-Agent": "MyApp/1.0",
    "Accept": "application/json",
})

# Login once
session.post("https://api.example.com/login", json={"username": "alice"})

# Subsequent requests carry the session cookie
data1 = session.get("https://api.example.com/me").json()
data2 = session.get("https://api.example.com/posts").json()
```

## Authentication Patterns

```python
import requests

# 1. API Key in headers
headers = {"X-Api-Key": "your-api-key"}
requests.get("https://api.example.com/data", headers=headers)

# 2. Bearer token
headers = {"Authorization": "Bearer YOUR_TOKEN"}
requests.get("https://api.example.com/secure", headers=headers)

# 3. Basic auth
from requests.auth import HTTPBasicAuth
requests.get("https://api.example.com", auth=HTTPBasicAuth("user", "pass"))
requests.get("https://api.example.com", auth=("user", "pass"))  # shorthand

# 4. OAuth2
# Typically: obtain token, use in Bearer header
token_response = requests.post(
    "https://auth.example.com/oauth/token",
    data={
        "grant_type": "client_credentials",
        "client_id": "your-id",
        "client_secret": "your-secret",
    },
)
access_token = token_response.json()["access_token"]
```

## Building an API Client Class

```python
import requests
from typing import Any, Optional


class APIClient:
    """A reusable API client."""
    
    BASE_URL = "https://api.example.com"
    
    def __init__(self, api_key: str):
        self.session = requests.Session()
        self.session.headers.update({
            "Authorization": f"Bearer {api_key}",
            "Accept": "application/json",
        })
    
    def _request(self, method: str, path: str, **kwargs) -> dict:
        url = f"{self.BASE_URL}{path}"
        response = self.session.request(method, url, timeout=10, **kwargs)
        response.raise_for_status()
        return response.json()
    
    def get_user(self, user_id: int) -> dict:
        return self._request("GET", f"/users/{user_id}")
    
    def create_post(self, title: str, body: str) -> dict:
        return self._request("POST", "/posts", json={"title": title, "body": body})
    
    def list_posts(self, page: int = 1) -> dict:
        return self._request("GET", "/posts", params={"page": page})
    
    def update_post(self, post_id: int, **fields) -> dict:
        return self._request("PATCH", f"/posts/{post_id}", json=fields)
    
    def delete_post(self, post_id: int) -> None:
        self._request("DELETE", f"/posts/{post_id}")

# Usage
client = APIClient("your-api-key")
posts = client.list_posts(page=1)
user = client.get_user(123)
```

## httpx (Modern alternative)

```python
import httpx

# Synchronous
response = httpx.get("https://api.example.com/data")
response.raise_for_status()
data = response.json()

# Client with configuration
with httpx.Client(base_url="https://api.example.com", timeout=10) as client:
    response = client.get("/users/1")
    print(response.json())

# Async (see advanced module for more)
import asyncio

async def fetch_all():
    async with httpx.AsyncClient() as client:
        responses = await asyncio.gather(
            client.get("https://api.example.com/users/1"),
            client.get("https://api.example.com/users/2"),
            client.get("https://api.example.com/users/3"),
        )
    return [r.json() for r in responses]

asyncio.run(fetch_all())
```

## Pagination

```python
import requests

def fetch_all_pages(base_url: str, page_size: int = 100):
    """Fetch all pages of a paginated API."""
    all_items = []
    page = 1
    
    while True:
        response = requests.get(
            base_url,
            params={"page": page, "per_page": page_size},
        )
        response.raise_for_status()
        data = response.json()
        
        items = data.get("items", data.get("results", []))
        if not items:
            break
        
        all_items.extend(items)
        
        # Check if there are more pages
        if len(items) < page_size:
            break
        
        page += 1
    
    return all_items
```

## Rate Limiting

```python
import time
import requests
from functools import wraps


def rate_limit(max_per_second: int):
    """Simple rate limiter decorator."""
    min_interval = 1.0 / max_per_second
    last_called = [0.0]
    
    def decorator(func):
        @wraps(func)
        def wrapper(*args, **kwargs):
            elapsed = time.monotonic() - last_called[0]
            wait = min_interval - elapsed
            if wait > 0:
                time.sleep(wait)
            result = func(*args, **kwargs)
            last_called[0] = time.monotonic()
            return result
        return wrapper
    return decorator


@rate_limit(max_per_second=2)
def api_call(endpoint: str) -> dict:
    response = requests.get(f"https://api.example.com{endpoint}")
    response.raise_for_status()
    return response.json()
```

## Response Validation with Pydantic

```python
from pydantic import BaseModel, Field, HttpUrl, validator
from typing import List, Optional
import requests


class Repository(BaseModel):
    """Validated model for GitHub repository data."""
    name: str
    full_name: str
    description: Optional[str] = None
    url: HttpUrl
    stars: int = Field(alias="stargazers_count", ge=0)
    forks: int = Field(alias="forks_count", ge=0)
    language: Optional[str] = None


class SearchResult(BaseModel):
    total_count: int = Field(alias="total_count")
    items: List[Repository]
    
    class Config:
        populate_by_name = True  # Allow using field names, not just aliases


def search_repos(query: str) -> SearchResult:
    response = requests.get(
        "https://api.github.com/search/repositories",
        params={"q": query},
    )
    response.raise_for_status()
    # Validation happens here - raises ValidationError if shape wrong
    return SearchResult.model_validate(response.json())

result = search_repos("python")
for repo in result.items[:3]:
    print(f"{repo.full_name} ({repo.stars} stars)")
```

## Common API Patterns

### GraphQL

```python
import requests

query = """
query {
  user(login: "octocat") {
    name
    repositories(first: 5) {
      nodes {
        name
        description
      }
    }
  }
}
"""

response = requests.post(
    "https://api.github.com/graphql",
    json={"query": query},
    headers={"Authorization": "Bearer YOUR_TOKEN"},
)
```

### Webhook Delivery

```python
# Receiving webhooks - usually with a web framework
from flask import Flask, request, jsonify

app = Flask(__name__)

@app.route("/webhook", methods=["POST"])
def handle_webhook():
    """Receive and process a webhook event."""
    event = request.json
    event_type = request.headers.get("X-Webhook-Type")
    
    # Process based on event type
    if event_type == "order.created":
        process_new_order(event)
    elif event_type == "payment.received":
        process_payment(event)
    
    return jsonify({"status": "received"}), 200
```

## Best Practices

1. **Always use timeouts** - never hang forever
2. **Use sessions** for multiple requests
3. **Handle errors gracefully** - check status codes
4. **Validate responses** with pydantic
5. **Respect rate limits**
6. **Implement retries** with exponential backoff
7. **Use type hints** for return values
8. **Store secrets in environment variables**

## Exercises

1. Build a client for a public API (GitHub, OpenWeather, etc.)
2. Add retry logic with exponential backoff to an API client
3. Fetch data from paginated API and combine results
4. Create a Pydantic model to validate API responses
5. Build a CLI tool that searches and displays GitHub repositories

## Next Steps
Continue to [Module 7: Database Integration](07-databases.md)
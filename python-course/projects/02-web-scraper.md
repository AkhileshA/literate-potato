# Project 2: Web Scraper (Beginner/Intermediate)

## Overview
Build a web scraper that collects and analyzes data from websites.

**Level**: Beginner-Intermediate
**Skills**: HTTP requests, HTML parsing, error handling, concurrency

## Requirements

### Core Features
1. Fetch web pages with requests
2. Parse HTML with BeautifulSoup
3. Extract data (headlines, prices, links)
4. Handle pagination
5. Save results to CSV/JSON
6. Handle errors and retries

### Stretch Features
- Concurrent scraping with ThreadPoolExecutor
- Rate limiting
- Respect robots.txt
- Store results in SQLite
- Generate reports

## Setup

```bash
pip install requests beautifulsoup4 lxml
```

## Implementation Guide

### Step 1: Fetch Pages Safely

```python
# scraper.py
import time
import requests
from typing import Optional
from urllib.parse import urljoin


class Scraper:
    """Handles HTTP requests with retries and rate limiting."""
    
    def __init__(self, base_url: str, delay: float = 1.0):
        self.base_url = base_url
        self.session = requests.Session()
        self.session.headers.update({
            "User-Agent": "MyScraper/1.0 (educational purposes)",
            "Accept": "text/html",
        })
        self.delay = delay
    
    def fetch(self, path: str, retries: int = 3) -> Optional[str]:
        url = urljoin(self.base_url, path)
        for attempt in range(retries):
            try:
                response = self.session.get(url, timeout=10)
                response.raise_for_status()
                return response.text
            except requests.exceptions.HTTPError as e:
                if e.response.status_code == 404:
                    return None  # Not found - don't retry
                print(f"HTTP error: {e}")
            except requests.exceptions.RequestException as e:
                print(f"Request failed (attempt {attempt + 1}): {e}")
            
            if attempt < retries - 1:
                time.sleep(self.delay * (attempt + 1))
        
        return None
```

### Step 2: Parse HTML

```python
# parser.py
from bs4 import BeautifulSoup
from dataclasses import dataclass
from typing import List


@dataclass
class Article:
    title: str
    url: str
    author: str = ""
    date: str = ""
    summary: str = ""


class HTMLParser:
    """Extract structured data from HTML."""
    
    def parse_articles(self, html: str, base_url: str) -> List[Article]:
        soup = BeautifulSoup(html, "lxml")
        articles = []
        
        # Find article elements (adjust selectors for target site)
        for element in soup.select("article, .article, .post"):
            title_elem = element.select_one("h2 a, h3 a, .title a")
            if not title_elem:
                continue
            
            url = urljoin(base_url, title_elem.get("href", ""))
            articles.append(Article(
                title=title_elem.text.strip(),
                url=url,
                author=self._extract_author(element),
                date=self._extract_date(element),
                summary=self._extract_summary(element),
            ))
        
        return articles
    
    def _extract_author(self, element) -> str:
        author = element.select_one(".author, [rel='author']")
        return author.text.strip() if author else ""
    
    def _extract_date(self, element) -> str:
        date = element.select_one("time, .date")
        return date.get("datetime", date.text.strip()) if date else ""
    
    def _extract_summary(self, element) -> str:
        summary = element.select_one(".summary, .excerpt, p")
        return summary.text.strip() if summary else ""
    
    def get_next_page_url(self, html: str, base_url: str) -> str:
        soup = BeautifulSoup(html, "lxml")
        next_link = soup.select_one(".next, a[rel='next']")
        if next_link and next_link.get("href"):
            return urljoin(base_url, next_link["href"])
        return ""
```

### Step 3: The Scraper Pipeline

```python
# main.py
import csv
import json
import time
from pathlib import Path
from typing import List, Dict

from scraper import Scraper
from parser import HTMLParser, Article


def scrape_site(base_url: str, start_path: str, max_pages: int = 5) -> List[Article]:
    """Scrape multiple pages of a site."""
    scraper = Scraper(base_url, delay=0.5)
    parser = HTMLParser()
    all_articles = []
    
    current_path = start_path
    pages_scraped = 0
    
    while current_path and pages_scraped < max_pages:
        print(f"Scraping {current_path}...")
        html = scraper.fetch(current_path)
        
        if html is None:
            break
        
        articles = parser.parse_articles(html, base_url)
        all_articles.extend(articles)
        print(f"  Found {len(articles)} articles")
        
        current_path = parser.get_next_page_url(html, base_url)
        pages_scraped += 1
        time.sleep(0.5)
    
    return all_articles


def save_to_csv(articles: List[Article], filename: str = "articles.csv") -> None:
    """Save results to CSV."""
    with open(filename, "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=Article.__dataclass_fields__.keys())
        writer.writeheader()
        writer.writerows([a.__dict__ for a in articles])
    print(f"Saved {len(articles)} articles to {filename}")


def save_to_json(articles: List[Article], filename: str = "articles.json") -> None:
    """Save results to JSON."""
    with open(filename, "w", encoding="utf-8") as f:
        json.dump([a.__dict__ for a in articles], f, indent=2, ensure_ascii=False)
    print(f"Saved {len(articles)} articles to {filename}")
```

### Step 4: Concurrent Scraping

```python
# concurrent.py
from concurrent.futures import ThreadPoolExecutor, as_completed
from typing import List, Callable
import time


def scrape_concurrently(
    urls: List[str],
    scraper_fn: Callable,
    max_workers: int = 5,
) -> List:
    """Scrape multiple URLs concurrently."""
    results = []
    
    with ThreadPoolExecutor(max_workers=max_workers) as executor:
        future_to_url = {
            executor.submit(scraper_fn, url): url
            for url in urls
        }
        
        for future in as_completed(future_to_url):
            url = future_to_url[future]
            try:
                result = future.result()
                results.append(result)
                print(f"OK {url}")
            except Exception as e:
                print(f"FAIL {url}: {e}")
    
    return results


# Usage
def fetch_article_content(url: str) -> dict:
    """Fetch and extract a single article."""
    scraper = Scraper("", delay=0)
    html = scraper.fetch(url)
    if not html:
        return {"url": url, "error": "Failed to fetch"}
    
    # Parse article content
    from bs4 import BeautifulSoup
    soup = BeautifulSoup(html, "lxml")
    title = soup.select_one("h1")
    body = soup.select_one("article, .content, main")
    return {
        "url": url,
        "title": title.text.strip() if title else "Untitled",
        "content_length": len(body.text) if body else 0,
    }
```

### Step 5: Rate Limiting

```python
# ratelimit.py
import time
from threading import Lock


class RateLimiter:
    """Token bucket rate limiter."""
    
    def __init__(self, rate: float = 2.0, burst: int = 5):
        self.rate = rate        # Requests per second
        self.burst = burst      # Max burst
        self.tokens = burst
        self.last_refill = time.monotonic()
        self.lock = Lock()
    
    def acquire(self):
        with self.lock:
            now = time.monotonic()
            elapsed = now - self.last_refill
            self.tokens = min(self.burst, self.tokens + elapsed * self.rate)
            self.last_refill = now
            
            if self.tokens >= 1:
                self.tokens -= 1
                return
            
            # Wait for next token
            wait_time = (1 - self.tokens) / self.rate
            time.sleep(wait_time)
            self.tokens = 0
```

### Step 6: Robots.txt Compliance

```python
# robots.py
from urllib.robotparser import RobotFileParser
from urllib.parse import urlparse


class RobotsChecker:
    """Check robots.txt before scraping."""
    
    def __init__(self, base_url: str):
        self.parser = RobotFileParser()
        self.parser.set_url(f"{base_url}/robots.txt")
        try:
            self.parser.read()
        except Exception as e:
            print(f"Could not read robots.txt: {e}")
    
    def can_fetch(self, url: str, user_agent: str = "*") -> bool:
        """Check if we're allowed to fetch a URL."""
        return self.parser.can_fetch(user_agent, url)
```

## Testing

```python
# tests/test_parser.py
import pytest
from parser import HTMLParser


SAMPLE_HTML = """
<html>
<body>
<article>
    <h2><a href="/post/1">First Post</a></h2>
    <span class="author">Alice</span>
    <time datetime="2024-01-15">Jan 15</time>
    <p class="summary">A great first post.</p>
</article>
<article>
    <h2><a href="/post/2">Second Post</a></h2>
    <span class="author">Bob</span>
    <time datetime="2024-01-16">Jan 16</time>
    <p class="summary">Another interesting read.</p>
</article>
</body>
</html>
"""

def test_parse_articles():
    parser = HTMLParser()
    articles = parser.parse_articles(SAMPLE_HTML, "https://example.com")
    assert len(articles) == 2
    assert articles[0].title == "First Post"
    assert articles[0].url == "https://example.com/post/1"
    assert articles[0].author == "Alice"


def test_parse_empty():
    parser = HTMLParser()
    articles = parser.parse_articles("<html><body></body></html>", "https://example.com")
    assert articles == []


def test_next_page_url():
    parser = HTMLParser()
    html = '<html><body><a class="next" href="/page/2">Next</a></body></html>'
    url = parser.get_next_page_url(html, "https://example.com")
    assert url == "https://example.com/page/2"
```

## Legal & Ethical Considerations

```python
# WARNING: ALWAYS:
# 1. Check robots.txt
# 2. Read terms of service
# 3. Use a clear User-Agent
# 4. Add delays between requests
# 5. Only scrape public data
# 6. Don't overload servers
# 7. Credit the source of data

# Example delay calculation
def respectful_delay(urls_per_hour: int = 360) -> float:
    """Calculate delay to stay under rate limit."""
    return 3600 / urls_per_hour
```

## Acceptance Criteria

- [ ] Scrapes articles from at least 3 pages of a real site
- [ ] Handles missing elements gracefully (no crashes)
- [ ] Retries failed requests
- [ ] Saves to both CSV and JSON
- [ ] Concurrent version is 2-3x faster than sequential
- [ ] Respects rate limits
- [ ] Tests pass with `pytest`

## Showcase Tips
1. Add a CLI with `--pages`, `--output`, `--concurrency` options
2. Create visual reports with matplotlib
3. Build a notification system for new content
4. Add content analysis (word frequency, sentiment)

## Next Steps
Try [Project 3: REST API](03-rest-api.md) to build your own API.
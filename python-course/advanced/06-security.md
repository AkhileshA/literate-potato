# Module 6: Security Best Practices (Advanced)

## Learning Objectives
- Understand common Python security risks
- Prevent injection attacks
- Handle secrets safely
- Secure web applications
- Use security scanning tools

## Injection Attacks

### SQL Injection

```python
# DANGEROUS - vulnerable to SQL injection
def get_user(username: str):
    query = f"SELECT * FROM users WHERE name = '{username}'"
    return db.execute(query)
# Input: "'; DROP TABLE users; --"
# Executes: DELETE! DANGER!

# SAFE - parameterized queries
def get_user(username: str):
    query = "SELECT * FROM users WHERE name = ?"
    return db.execute(query, (username,))

# SQLAlchemy (always parameterized)
def get_user_orm(username: str):
    return session.query(User).filter(User.name == username).first()
```

### Command Injection

```python
import subprocess
import shlex

# DANGEROUS
def run_command(command: str):
    result = subprocess.run(
        f"git {command}",  # Shell injection risk
        shell=True,
        capture_output=True,
    )

# SAFE - no shell, argument list
def run_command_safe(args: list[str]):
    result = subprocess.run(
        ["git"] + args,  # No shell interpretation
        capture_output=True,
    )

# If shell is necessary, use shlex.quote
import shlex
def run_shell_safe(command: str):
    safe_cmd = shlex.quote(command)
    subprocess.run(f"echo {safe_cmd}", shell=True)
```

### Path Traversal

```python
from pathlib import Path

# DANGEROUS - user can escape directory
def read_file(filename: str):
    return Path(f"uploads/{filename}").read_text()
# Input: "../../etc/passwd" -> reads system file!

# SAFE - resolve and verify
UPLOAD_DIR = Path("uploads").resolve()

def read_file_safe(filename: str):
    path = (UPLOAD_DIR / filename).resolve()
    if UPLOAD_DIR not in path.parents and path != UPLOAD_DIR:
        raise ValueError("Invalid path")
    return path.read_text()

# Use os.path.basename to strip traversal
import os
def safe_filename(name: str) -> str:
    return os.path.basename(name)
```

## XSS (Cross-Site Scripting)

```python
# Web frameworks escape by default
# Jinja2: {{ user_input }} auto-escapes
# Only use |safe or Markup for trusted content

# Django template auto-escapes
# Avoid: mark_safe() on user input

# API responses: validate and sanitize
from html import escape

def safe_display(user_input: str) -> str:
    """Escape HTML in user content."""
    return escape(user_input)
```

## Secrets Management

### Never Hardcode Secrets

```python
# NEVER do this
API_KEY = "sk-1234abcd5678efgh"  # In git history forever!

# Use environment variables
import os
API_KEY = os.environ["API_KEY"]

# Or .env file (not committed)
from dotenv import load_dotenv
load_dotenv()
API_KEY = os.environ.get("API_KEY")
```

### Secret Rotation

```python
# Keys should be rotated periodically
# Use services: AWS Secrets Manager, Vault, Azure Key Vault
# Never log secrets

# NEVER
logger.info(f"API key: {api_key}")

# Log only masked
def mask_secret(secret: str) -> str:
    return secret[:4] + "****" + secret[-4:]
logger.info(f"API key: {mask_secret(api_key)}")
```

## Authentication & Authorization

### Password Hashing

```python
import hashlib
import hmac

# DANGEROUS - MD5/SHA1 are fast and crackable
def bad_hash(password: str) -> str:
    return hashlib.md5(password.encode()).hexdigest()

# Also bad - SHA256 without salt
def bad_hash2(password: str) -> str:
    return hashlib.sha256(password.encode()).hexdigest()

# Use bcrypt (slow, salted)
# pip install bcrypt
import bcrypt

def hash_password(password: str) -> bytes:
    salt = bcrypt.gensalt(rounds=12)
    return bcrypt.hashpw(password.encode(), salt)

def verify_password(password: str, hashed: bytes) -> bool:
    return bcrypt.checkpw(password.encode(), hashed)

# Or use werkzeug's pbkdf2
from werkzeug.security import generate_password_hash, check_password_hash
hashed = generate_password_hash("mypassword")  # pbkdf2:sha256
check_password_hash(hashed, "mypassword")  # True
```

### Timing Attack Prevention

```python
import hmac

# VULNERABLE - short-circuits on first mismatch
def verify(a: str, b: str) -> bool:
    return a == b  # Timing leaks info

# SAFE - constant-time comparison
def verify_safe(a: str, b: str) -> bool:
    return hmac.compare_digest(a, b)
```

### JWT Tokens

```python
# pip install pyjwt
import jwt
from datetime import datetime, timedelta

SECRET = os.environ["JWT_SECRET"]

def create_token(user_id: int) -> str:
    payload = {
        "sub": user_id,
        "iat": datetime.utcnow(),
        "exp": datetime.utcnow() + timedelta(hours=24),
    }
    return jwt.encode(payload, SECRET, algorithm="HS256")

def verify_token(token: str) -> int:
    try:
        payload = jwt.decode(token, SECRET, algorithms=["HS256"])
        return payload["sub"]
    except jwt.ExpiredSignatureError:
        raise AuthError("Token expired")
    except jwt.InvalidTokenError:
        raise AuthError("Invalid token")
```

## Input Validation

```python
from pydantic import BaseModel, EmailStr, Field, validator
from typing import Optional

class UserRegistration(BaseModel):
    """Pydantic validation - reject bad input early."""
    username: str = Field(min_length=3, max_length=30, pattern=r"^[a-zA-Z0-9_]+$")
    email: EmailStr
    age: int = Field(ge=0, le=150)
    password: str = Field(min_length=8)
    
    @validator("password")
    def password_strength(cls, v):
        if not any(c.isupper() for c in v):
            raise ValueError("Must contain uppercase")
        if not any(c.isdigit() for c in v):
            raise ValueError("Must contain digit")
        return v

# Fails validation with clear errors
# UserRegistration(username="ab", email="bad", age=999, password="weak")
```

## Denial of Service Prevention

```python
# 1. Limit request sizes
from fastapi import FastAPI, Request
app = FastAPI()

@app.middleware("http")
async def limit_body_size(request: Request, call_next):
    if request.headers.get("content-length"):
        if int(request.headers["content-length"]) > 1_000_000:
            return JSONResponse({"error": "Too large"}, status_code=413)
    return await call_next(request)

# 2. Rate limiting
# Use slowapi, limits, or custom:
from fastapi import HTTPException
from time import time

class RateLimiter:
    def __init__(self, max_requests: int, window: float):
        self.max_requests = max_requests
        self.window = window
        self.requests = {}
    
    def check(self, client_id: str) -> bool:
        now = time()
        timestamps = self.requests.get(client_id, [])
        timestamps = [t for t in timestamps if now - t < self.window]
        if len(timestamps) >= self.max_requests:
            return False
        timestamps.append(now)
        self.requests[client_id] = timestamps
        return True
```

## Dependency Security

```python
# 1. Audit dependencies
# pip install safety
# safety check

# 2. Bandit - static analysis
# pip install bandit
# bandit -r src/

# 3. pip-audit
# pip install pip-audit
# pip-audit

# 4. Dependabot / Renovate
# Automated dependency updates in CI

# 5. Pin versions in production
# Don't use unpinned installs
# requirements.lock or poetry.lock
```

## Safe Deserialization

```python
import pickle

# DANGEROUS - pickle can execute arbitrary code
def load_data(data):
    return pickle.loads(data)  # Malicious pickle = RCE

# SAFE - use JSON for untrusted data
import json
def load_data_safe(data):
    return json.loads(data)

# If you MUST use pickle: only unpickle trusted data
# Never pickle data from users/network
```

## Secure File Uploads

```python
import os
from pathlib import Path
import uuid

UPLOAD_DIR = Path("uploads")

def save_upload(file_content: bytes, filename: str) -> str:
    # 1. Generate random name (don't trust client filename)
    ext = Path(filename).suffix.lower()
    
    # 2. Whitelist extensions
    allowed = {".jpg", ".png", ".gif", ".pdf"}
    if ext not in allowed:
        raise ValueError("File type not allowed")
    
    # 3. Check size
    if len(file_content) > 5_000_000:  # 5MB
        raise ValueError("File too large")
    
    # 4. Random filename prevents path traversal
    random_name = f"{uuid.uuid4().hex}{ext}"
    path = UPLOAD_DIR / random_name
    
    path.write_bytes(file_content)
    return random_name
```

## Logging Best Practices

```python
import logging
import os

logger = logging.getLogger(__name__)

# NEVER log secrets, tokens, passwords, personal data
logger.info(f"User login: {user_id}")  # OK
logger.info(f"Password: {password}")   # DANGER!

# Log events, not sensitive data
logger.info("User login successful", extra={"user_id": user.id})

# Mask PII
def mask_email(email: str) -> str:
    local, domain = email.split("@")
    return f"{local[0]}***@{domain}"

# Production logging setup
logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s - %(levelname)s - %(message)s",
)
```

## Common Vulnerabilities Checklist

```
- [ ] SQL Injection (use parameterized queries)
- [ ] XSS (escape output, use frameworks' protection)
- [ ] Command Injection (no shell=True, use shlex)
- [ ] Path Traversal (validate and resolve paths)
- [ ] Hardcoded secrets (use env vars / secret managers)
- [ ] Weak password hashing (use bcrypt/pbkdf2)
- [ ] Unpickling untrusted data (use JSON)
- [ ] CSRF (use framework CSRF protection)
- [ ] Open redirects (validate redirect targets)
- [ ] IDOR (authorize every object access)
- [ ] Missing rate limiting (add throttling)
- [ ] Unvalidated uploads (whitelist + size limits)
- [ ] Verbose errors in production (hide stack traces)
- [ ] CORS misconfiguration (restrict origins)
```

## Security Headers

```python
# Web app security headers (FastAPI example)
from fastapi import FastAPI, Response
from starlette.middleware.base import BaseHTTPMiddleware

class SecurityHeadersMiddleware(BaseHTTPMiddleware):
    async def dispatch(self, request, call_next):
        response = await call_next(request)
        response.headers["X-Content-Type-Options"] = "nosniff"
        response.headers["X-Frame-Options"] = "DENY"
        response.headers["Content-Security-Policy"] = "default-src 'self'"
        response.headers["Strict-Transport-Security"] = "max-age=31536000"
        response.headers["X-XSS-Protection"] = "1; mode=block"
        response.headers["Referrer-Policy"] = "no-referrer"
        return response
```

## Continuous Security in CI

```yaml
# .github/workflows/security.yml
# name: Security
# on: [push, pull_request]
# jobs:
#   security:
#     runs-on: ubuntu-latest
#     steps:
#       - uses: actions/checkout@v3
#       - uses: actions/setup-python@v4
#         with:
#           python-version: "3.11"
#       - run: pip install bandit safety
#       - run: bandit -r src/ -q
#       - run: safety check
```

## Best Practices Summary

1. **Validate all input** - trust nothing from users
2. **Parameterize all SQL** - never build queries with f-strings
3. **Hash passwords** with bcrypt/pbkdf2 (never MD5/SHA1)
4. **Use HTTPS** everywhere
5. **Never hardcode secrets** - use env vars/secret managers
6. **Escape all output** - prevent XSS
7. **Scan dependencies** regularly
8. **Set security headers** in web apps
9. **Rate limit** endpoints
10. **Keep dependencies updated**

## Exercises

1. Find and fix 3 SQL injection vulnerabilities in a sample app
2. Implement secure password hashing and verification
3. Write a safe file upload handler with validation
4. Add security headers and rate limiting to a FastAPI app
5. Set up bandit and safety scanning in a project
6. Create a secure config loader that reads secrets from env

## Next Steps
Continue to [Module 7: Packaging & Distribution](07-packaging.md)
# Module 8: Production Deployment (Advanced)

## Learning Objectives
- Deploy Python applications
- Containerize with Docker
- Use process managers
- Set up CI/CD pipelines
- Implement monitoring and logging
- Handle environment configuration

## Deployment Overview

```
Options:
1. Bare metal / VPS + process manager
2. Docker containers
3. PaaS (Heroku, Railway, Render)
4. Serverless (AWS Lambda)
5. Kubernetes (large scale)

Choose based on:
- Team expertise
- Scale requirements
- Cost
- Maintenance overhead
```

## 1. Docker Containerization

### Dockerfile

```dockerfile
# Use multi-stage build for smaller images

# Build stage
FROM python:3.11-slim AS builder

WORKDIR /app
COPY pyproject.toml requirements.txt ./

# Install dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Runtime stage
FROM python:3.11-slim

RUN useradd --create-home appuser
WORKDIR /app

# Copy installed packages from builder
COPY --from=builder /usr/local/lib/python3.11/site-packages /usr/local/lib/python3.11/site-packages

# Copy application
COPY --chown=appuser:appuser . .

USER appuser

EXPOSE 8000
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
```

### docker-compose.yml

```yaml
version: "3.8"

services:
  app:
    build: .
    ports:
      - "8000:8000"
    environment:
      - DATABASE_URL=postgresql://postgres:postgres@db:5432/mydb
      - REDIS_URL=redis://redis:6379/0
    depends_on:
      - db
      - redis
    volumes:
      - ./logs:/app/logs
    restart: unless-stopped

  db:
    image: postgres:16
    environment:
      - POSTGRES_USER=postgres
      - POSTGRES_PASSWORD=postgres
      - POSTGRES_DB=mydb
    volumes:
      - postgres_data:/var/lib/postgresql/data
    ports:
      - "5432:5432"

  redis:
    image: redis:7
    ports:
      - "6379:6379"

  nginx:
    image: nginx:alpine
    ports:
      - "80:80"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf
    depends_on:
      - app

volumes:
  postgres_data:
```

### docker-compose for Production

```yaml
version: "3.8"

services:
  app:
    build: .
    ports:
      - "8000:8000"
    env_file: .env  # Secrets from .env
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8000/health"]
      interval: 30s
      timeout: 5s
      retries: 3
    restart: always
    logging:
      driver: json-file
      options:
        max-size: "10m"
        max-file: "5"
```

## 2. Process Managers

### Gunicorn (production WSGI server)

```bash
# Install
pip install gunicorn

# Run
gunicorn -w 4 -b 0.0.0.0:8000 app.main:app

# With workers tuned to CPU cores
gunicorn --workers $(nproc) --worker-class sync \
         --timeout 30 \
         --max-requests 1000 \
         app.main:app

# gunicorn.conf.py
workers = 4
worker_class = "sync"
timeout = 30
keepalive = 5
graceful_timeout = 30
accesslog = "-"
errorlog = "-"
```

### Uvicorn (ASGI server for async)

```bash
# Install
pip install uvicorn

# Run (single worker for dev)
uvicorn app.main:app --reload

# Production with workers
uvicorn app.main:app --workers 4 --host 0.0.0.0 --port 8000

# With Gunicorn as manager + Uvicorn workers
gunicorn app.main:app -w 4 -k uvicorn.workers.UvicornWorker
```

### systemd (Linux service)

```ini
# /etc/systemd/system/myapp.service
[Unit]
Description=My Python Application
After=network.target

[Service]
User=appuser
WorkingDirectory=/opt/myapp
ExecStart=/opt/myapp/venv/bin/gunicorn -w 4 -b 0.0.0.0:8000 app.main:app
Restart=always
RestartSec=5
EnvironmentFile=/etc/myapp.env

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable myapp
sudo systemctl start myapp
sudo systemctl status myapp
journalctl -u myapp -f  # View logs
```

## 3. Environment Configuration

### 12-Factor Configuration

```python
import os
from functools import lru_cache
from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    """Centralized, validated configuration."""
    # All config from environment variables
    app_name: str = "MyApp"
    debug: bool = False
    database_url: str = "sqlite:///./dev.db"
    redis_url: str = "redis://localhost:6379/0"
    secret_key: str
    allowed_hosts: list[str] = ["localhost"]
    log_level: str = "INFO"
    
    class Config:
        env_file = ".env"
        env_prefix = "MYAPP_"  # Reads MYAPP_DEBUG, etc.

@lru_cache
def get_settings() -> Settings:
    return Settings()

# Usage
settings = get_settings()
print(settings.database_url)
```

### Configuration Best Practices

```python
# Environment-specific config files
# .env.development, .env.production (never commit!)

# Consistent naming: APP_VAR
# Secrets NEVER in code
# Defaults only for non-sensitive values
# Validate config at startup (fail fast!)
```

## 4. Logging in Production

```python
import logging
import logging.handlers
import json
import sys

LOGGING_CONFIG = {
    "version": 1,
    "disable_existing_loggers": False,
    "formatters": {
        "default": {
            "format": "%(asctime)s - %(name)s - %(levelname)s - %(message)s",
        },
        "json": {
            "()": "app.logging.JsonFormatter",
        },
    },
    "handlers": {
        "console": {
            "class": "logging.StreamHandler",
            "formatter": "default",
            "level": "INFO",
        },
        "file": {
            "class": "logging.handlers.RotatingFileHandler",
            "filename": "logs/app.log",
            "maxBytes": 10_000_000,   # 10MB
            "backupCount": 5,         # Keep 5 rotated files
            "formatter": "default",
        },
    },
    "root": {
        "handlers": ["console", "file"],
        "level": "INFO",
    },
}
```

### JSON Logging (for structured logs)

```python
import logging
import json
from datetime import datetime


class JsonFormatter(logging.Formatter):
    def format(self, record):
        log_data = {
            "timestamp": datetime.utcnow().isoformat(),
            "level": record.levelname,
            "logger": record.name,
            "message": record.getMessage(),
            "module": record.module,
            "line": record.lineno,
        }
        if hasattr(record, "extra_data"):
            log_data.update(record.extra_data)
        return json.dumps(log_data)


logger = logging.getLogger("app")
handler = logging.StreamHandler()
handler.setFormatter(JsonFormatter())
logger.addHandler(handler)
logger.info("Payment processed", extra={"extra_data": {"order_id": 123, "amount": 99.99}})
```

## 5. Health Checks

```python
# FastAPI health endpoint
from fastapi import FastAPI
from fastapi.responses import JSONResponse
import redis
from sqlalchemy import text

app = FastAPI()

@app.get("/health")
def health_check():
    """Health check for orchestrators/load balancers."""
    checks = {
        "app": "ok",
        "database": check_database(),
        "redis": check_redis(),
    }
    status = 200 if all(v == "ok" for v in checks.values()) else 503
    return JSONResponse(checks, status_code=status)


def check_database() -> str:
    try:
        with db_session() as session:
            session.execute(text("SELECT 1"))
        return "ok"
    except Exception as e:
        return f"error: {e}"


def check_redis() -> str:
    try:
        r = redis.Redis(decode_responses=True)
        r.ping()
        return "ok"
    except Exception as e:
        return f"error: {e}"
```

## 6. CI/CD Pipeline

### GitHub Actions (Full Pipeline)

```yaml
# .github/workflows/ci.yml
name: CI/CD

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  test:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        python-version: ["3.10", "3.11", "3.12"]
    
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-python@v4
        with:
          python-version: ${{ matrix.python-version }}
      
      - name: Install dependencies
        run: |
          pip install -e .[dev]
      
      - name: Lint
        run: ruff check src/ tests/
      
      - name: Type check
        run: mypy src/
      
      - name: Security scan
        run: |
          bandit -r src/ -q
          safety check
      
      - name: Test with coverage
        run: pytest --cov=src --cov-report=xml
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3

  build:
    needs: test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Build Docker image
        run: |
          docker build -t myapp:${{ github.sha }} .
          docker tag myapp:${{ github.sha }} myapp:latest
      
      - name: Push to registry
        if: github.ref == 'refs/heads/main'
        run: |
          docker login -u ${{ secrets.DOCKER_USER }} -p ${{ secrets.DOCKER_PASSWORD }}
          docker push myapp:latest
```

## 7. Deployment Platforms

### PaaS (Render/Railway/Fly.io)

```yaml
# render.yaml
services:
  - type: web
    name: myapp
    env: python
    buildCommand: pip install -r requirements.txt
    startCommand: gunicorn app.main:app -w 4 -b 0.0.0.0:$PORT
    envVars:
      - key: DATABASE_URL
        sync: false  # Set manually
```

### Serverless (AWS Lambda)

```python
# Lambda handler
import json

def handler(event, context):
    """AWS Lambda entry point."""
    body = json.loads(event.get("body", "{}"))
    name = body.get("name", "World")
    
    return {
        "statusCode": 200,
        "body": json.dumps({"message": f"Hello, {name}!"}),
        "headers": {"Content-Type": "application/json"},
    }

# Deploy with SAM / Serverless Framework / Zappa
```

### Kubernetes (Large Scale)

```yaml
# deployment.yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: myapp
spec:
  replicas: 3
  selector:
    matchLabels:
      app: myapp
  template:
    metadata:
      labels:
        app: myapp
    spec:
      containers:
        - name: myapp
          image: registry.example.com/myapp:1.0.0
          ports:
            - containerPort: 8000
          envFrom:
            - secretRef:
                name: myapp-secrets
          resources:
            requests:
              cpu: 250m
              memory: 512Mi
            limits:
              cpu: "1"
              memory: 1Gi
          livenessProbe:
            httpGet:
              path: /health
              port: 8000
            initialDelaySeconds: 10
          readinessProbe:
            httpGet:
              path: /health
              port: 8000
          env:
            - name: DATABASE_URL
              valueFrom:
                secretKeyRef:
                  name: myapp-secrets
                  key: database-url
```

## 8. Database Migrations in Production

```bash
# Run migrations as part of deployment
# Never run migrations manually in production

# Deployment order:
# 1. Backup database
# 2. Run migrations (alembic upgrade head)
# 3. Deploy new code
# 4. Rollback if needed (alembic downgrade)

# Kubernetes initContainer pattern
apiVersion: apps/v1
kind: Deployment
# ...
#     spec:
#       initContainers:
#         - name: migrate
#           image: registry.example.com/myapp:1.0.0
#           command: ["alembic", "upgrade", "head"]
```

## 9. Monitoring & Alerting

### Prometheus Metrics

```python
# pip install prometheus-client
from prometheus_client import Counter, Histogram, generate_latest
from fastapi import FastAPI, Response

app = FastAPI()

REQUESTS = Counter("http_requests_total", "Total HTTP requests", ["method", "endpoint"])
REQUEST_TIME = Histogram(
    "http_request_duration_seconds",
    "HTTP request duration",
    ["method", "endpoint"],
)

@app.middleware("http")
async def metrics_middleware(request, call_next):
    REQUESTS.labels(request.method, request.url.path).inc()
    with REQUEST_TIME.labels(request.method, request.url.path).time():
        return await call_next(request)

@app.get("/metrics")
def metrics():
    return Response(generate_latest(), media_type="text/plain")
```

### Sentry for Error Tracking

```python
# pip install sentry-sdk
import sentry_sdk

sentry_sdk.init(
    dsn=os.environ["SENTRY_DSN"],
    environment=os.environ.get("ENV", "development"),
    traces_sample_rate=1.0,  # Performance monitoring
)

# Errors auto-captured. Add context:
import sentry_sdk

def process_order(order_id: int):
    with sentry_sdk.push_scope() as scope:
        scope.set_tag("order_id", order_id)
        scope.set_user({"id": user.id, "email": user.email})
        try:
            # Risky code
            pass
        except Exception:
            sentry_sdk.capture_exception()  # Captures with context
```

## 10. Backup & Recovery

```bash
# Database backups
pg_dump mydb > backup.sql                     # Full backup
pg_dump --format=custom mydb > backup.dump    # Compressed

# Automated with cron
# 0 2 * * * pg_dump -U postgres mydb | gzip > /backups/mydb_$(date +%Y%m%d).sql.gz

# Restore
gunzip -c backup.sql.gz | psql mydb

# Application backups
tar -czf app_backup.tar.gz /opt/myapp
```

## Deployment Checklist

```
- [ ] Secrets in env vars / secret manager
- [ ] HTTPS enabled (TLS)
- [ ] Health checks configured
- [ ] Logging to stdout (for container platforms)
- [ ] Error tracking (Sentry)
- [ ] Metrics (Prometheus)
- [ ] Database backed up
- [ ] Migrations automated
- [ ] Reverse proxy configured
- [ ] Resource limits set
- [ ] Auto-restart enabled
- [ ] Rollback plan documented
- [ ] Load testing done
- [ ] Security headers set
- [ ] CI/CD pipeline working
- [ ] Monitoring alerts configured
```

## Best Practices

1. **Deploy small, frequently** - reduces risk
2. **Blue-green / rolling deployments** - zero downtime
3. **Automate everything** - no manual steps
4. **Test in staging first** - match production
5. **Immutable infrastructure** - never patch, rebuild
6. **Centralize logs** - for debugging
7. **Alert on symptoms** - not causes
8. **Have a rollback plan** - always
9. **Document the runbook** - how to operate
10. **Disaster recovery drills** - practice restores

## Exercises

1. Containerize a FastAPI app with Docker and run with docker-compose
2. Set up Gunicorn with 4 workers and test load
3. Write a health check endpoint for an app
4. Configure JSON logging and test with a real failure
5. Set up a GitHub Actions pipeline with lint, test, and build
6. Deploy an app to a PaaS (Render/Railway) with env config

## Course Conclusion

 **Congratulations! You've completed the Python Course!**

### Where to go next:
- Build the [projects](../projects/README.md) to practice
- Contribute to open source
- Join Python communities
- Read the Python docs deeply
- Teach others (best way to learn!)

### Keep learning:
- [Real Python](https://realpython.com/)
- [Python Docs](https://docs.python.org/3/)
- [PyCon talks](https://pyvideo.org/)
- [PEP 8](https://peps.python.org/pep-0008/)
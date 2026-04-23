# api-integrasi-meta

> **Production-ready Rust REST API — wrapper for Meta WhatsApp Cloud API**

A clean, high-performance backend service that wraps the Meta WhatsApp Cloud API, stores all message history locally (since Meta provides no history API), tracks costs transparently, and exposes a developer-friendly internal REST API.

---

## ✨ Features

| Feature | Details |
|---|---|
| **Message Sending** | Text, Template, Image, Video, Audio, Document |
| **Webhook Processing** | Incoming messages + status updates (sent/delivered/read) |
| **Message History** | All messages stored in PostgreSQL |
| **Contact Management** | Auto-upsert from webhook + manual CRUD |
| **Cost Tracking** | Per-message cost logging with configurable pricing table |
| **Cost Reports** | Daily/monthly summaries with category breakdown |
| **API Key Auth** | `X-API-Key` or `Authorization: Bearer` |
| **Rate Limiting** | Redis sliding-window, per API key |
| **Retry Queue** | Failed messages queued in Redis for retry |
| **Raw Payload Audit** | All webhook payloads stored verbatim in MongoDB |
| **Structured Logging** | JSON logs via `tracing` |
| **Docker** | Multi-stage Dockerfile + Docker Compose |

---

## 🏗 Architecture

```
src/
├── main.rs                         # Entry point, server setup, graceful shutdown
├── config/                         # Config structs, env loading, pricing table
├── errors/                         # Unified AppError → HTTP response mapping
│
├── domain/                         # Pure business types (no framework deps)
│   ├── message.rs
│   ├── contact.rs
│   ├── cost.rs
│   └── webhook.rs
│
├── application/                    # Use-case / service layer
│   ├── message_service.rs          # Send + query messages
│   ├── contact_service.rs          # Contact CRUD
│   ├── cost_service.rs             # Cost recording + aggregation
│   ├── webhook_service.rs          # Webhook processing pipeline
│   └── meta_client.rs              # HTTP wrapper for Meta Cloud API
│
├── infrastructure/                 # All external I/O adapters
│   ├── database/
│   │   ├── postgres/               # SQLx connection pool + repositories
│   │   │   └── repositories/
│   │   │       ├── message_repo.rs
│   │   │       ├── contact_repo.rs
│   │   │       └── cost_repo.rs
│   │   └── mongo/                  # MongoDB connection + repositories
│   │       └── repositories/
│   │           ├── webhook_repo.rs
│   │           └── error_log_repo.rs
│   ├── cache/
│   │   └── redis/                  # Connection manager, queue, rate limiter
│   └── logging/                    # tracing-subscriber init
│
├── handlers/                       # Axum request handlers (thin layer)
│   ├── router.rs                   # Route registration + middleware layering
│   ├── messages.rs                 # POST /messages/send, GET /messages
│   ├── contacts.rs                 # GET/POST /contacts
│   ├── webhook.rs                  # GET/POST /webhook/meta
│   ├── costs.rs                    # GET /costs/summary|messages
│   └── health.rs                   # GET /health
│
└── middleware/
    ├── api_key.rs                  # API key authentication
    └── rate_limit.rs               # Redis sliding-window rate limit
```

### Request Flow

```
Client
  │
  ▼
Axum Router
  │  (middleware: auth → rate_limit)
  ▼
Handler (thin: parse request, call service, format response)
  │
  ▼
Application Service (orchestration, business rules)
  │
  ├──► MetaApiClient (reqwest → Meta Cloud API)
  ├──► PostgreSQL Repository (SQLx)
  ├──► MongoDB Repository (raw logs)
  └──► Redis (rate limit / queue)

Meta Webhook
  │
  ▼
POST /webhook/meta
  │  (no auth — public endpoint)
  ▼
WebhookService
  ├──► MongoDB: raw payload stored immediately
  ├──► PostgreSQL: normalize & store messages/status updates
  └──► CostService: update category from pricing metadata
```

---

## 🚀 Quick Start

### Prerequisites

- Rust 1.78+
- PostgreSQL 15+
- MongoDB 7+
- Redis 7+

Or just Docker + Docker Compose.

---

### Option A — Docker Compose (Recommended)

```bash
# 1. Clone and enter the project
git clone <repo> && cd api-integrasi-meta

# 2. Configure environment
cp .env.example .env
# Edit .env with your Meta credentials and API key

# 3. Launch all services
docker compose up -d

# 4. Check health
curl http://localhost:8080/health
```

---

### Option B — Local Development

```bash
# 1. Install sqlx-cli
cargo install sqlx-cli --no-default-features --features postgres

# 2. Copy and edit .env
cp .env.example .env

# 3. Create database and run migrations
sqlx database create
sqlx migrate run

# 4. Run the server
cargo run

# Or with live reloading:
cargo install cargo-watch
cargo watch -x run
```

---

## 📡 API Reference

All protected endpoints require:
```
X-API-Key: <your_api_key>
```

### Health

```
GET /health
```

---

### Messages

#### Send a Message

```
POST /api/v1/messages/send
Content-Type: application/json
X-API-Key: <key>
```

**Text message:**
```json
{
  "to": "628123456789",
  "type": "text",
  "content": { "body": "Hello from api-integrasi-meta!" },
  "category": "utility"
}
```

**Template message:**
```json
{
  "to": "628123456789",
  "type": "template",
  "template_name": "hello_world",
  "content": {
    "language": { "code": "en_US" },
    "components": []
  },
  "category": "marketing"
}
```

**Media (image) message:**
```json
{
  "to": "628123456789",
  "type": "image",
  "content": {
    "link": "https://example.com/image.jpg",
    "caption": "Check this out!"
  }
}
```

**Response (201):**
```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "wa_message_id": "wamid.xxx",
    "phone_number": "628123456789",
    "direction": "outbound",
    "status": "sent",
    ...
  }
}
```

---

#### List Messages

```
GET /api/v1/messages?phone_number=628123456789&status=delivered&page=1&per_page=20
```

Query params: `phone_number`, `status`, `direction`, `from_date`, `to_date`, `page`, `per_page`

---

#### Get Message

```
GET /api/v1/messages/:id
```

---

### Contacts

```
GET  /api/v1/contacts?page=1&per_page=20
POST /api/v1/contacts
GET  /api/v1/contacts/:id
```

**Create contact body:**
```json
{
  "phone_number": "628123456789",
  "name": "John Doe",
  "metadata": { "source": "crm" }
}
```

---

### Cost Tracking

#### Daily / Monthly Summary

```
GET /api/v1/costs/summary?period=monthly&from_date=2024-01-01T00:00:00Z
```

**Response:**
```json
{
  "success": true,
  "data": {
    "period": "monthly",
    "total_messages": 1250,
    "total_cost_usd": "68.750000",
    "breakdown": [
      { "category": "marketing", "message_count": 800, "cost_usd": "44.000000" },
      { "category": "utility",   "message_count": 450, "cost_usd": "6.300000" }
    ]
  }
}
```

#### Per-Message Cost List

```
GET /api/v1/costs/messages?category=marketing&page=1&per_page=50
```

---

### Webhook (Meta → Our Server)

**Verification (GET):**
```
GET /webhook/meta?hub.mode=subscribe&hub.verify_token=<token>&hub.challenge=<challenge>
```
Set your webhook URL in the Meta Developer Console pointing to `https://your-domain.com/webhook/meta`.

**Inbound (POST):**
Meta calls this automatically. Returns `200 OK` immediately; processing is async.

---

## ⚙️ Configuration Reference

All config uses the `APP__`, `DATABASE__`, `CACHE__`, `META__`, `PRICING__` prefixes.

| Variable | Default | Description |
|---|---|---|
| `APP__PORT` | `8080` | Server port |
| `APP__API_KEY` | _(required)_ | Internal API authentication key |
| `DATABASE__POSTGRES_URL` | _(required)_ | PostgreSQL connection string |
| `DATABASE__MONGO_URI` | _(required)_ | MongoDB connection URI |
| `DATABASE__MONGO_DB_NAME` | _(required)_ | MongoDB database name |
| `CACHE__REDIS_URL` | _(required)_ | Redis connection URL |
| `CACHE__RATE_LIMIT_MAX` | `100` | Max requests per window |
| `CACHE__RATE_LIMIT_WINDOW_SECS` | `60` | Rate limit window in seconds |
| `META__ACCESS_TOKEN` | _(required)_ | Meta Graph API access token |
| `META__PHONE_NUMBER_ID` | _(required)_ | WhatsApp Phone Number ID |
| `META__WEBHOOK_VERIFY_TOKEN` | _(required)_ | Webhook verification token |
| `META__API_VERSION` | `v19.0` | Meta API version |
| `PRICING__MARKETING` | `0.055` | Marketing conversation cost (USD) |
| `PRICING__UTILITY` | `0.014` | Utility conversation cost (USD) |
| `PRICING__AUTHENTICATION` | `0.035` | Authentication conversation cost (USD) |
| `PRICING__SERVICE` | `0.000` | Service conversation cost (USD) |

---

## 🗄 Database Schema

### PostgreSQL Tables

| Table | Purpose |
|---|---|
| `contacts` | WhatsApp contacts with phone, wa_id, profile |
| `messages` | All inbound + outbound messages |
| `message_status_history` | Immutable status transition log |
| `cost_logs` | Per-message cost records |
| `api_keys` | Future multi-key support |

### MongoDB Collections

| Collection | Purpose |
|---|---|
| `webhook_logs` | Raw Meta webhook payloads (verbatim) |
| `error_logs` | Application error logs |

---

## 🔄 Retry Queue

Failed outbound messages are pushed to a Redis list `failed_messages_queue`.
To consume and retry, run the retry worker (coming soon — can be a separate binary or tokio task):

```bash
# Check queue depth
redis-cli LLEN failed_messages_queue

# Inspect next item without removing
redis-cli LRANGE failed_messages_queue -1 -1
```

---

## 📦 Tech Stack

| Layer | Technology |
|---|---|
| Language | Rust 1.78+ |
| Web Framework | Axum 0.7 |
| Async Runtime | Tokio |
| PostgreSQL ORM | SQLx 0.7 |
| MongoDB Driver | mongodb 2 |
| Cache / Queue | Redis 7 |
| HTTP Client | reqwest 0.12 |
| Logging | tracing + tracing-subscriber (JSON) |
| Config | config crate (env vars) |
| Decimal Math | rust_decimal |

---

## 🛠 Development Commands

```bash
# Run tests
cargo test

# Check for compilation errors without linking
cargo check

# Run with verbose logging
RUST_LOG=debug cargo run

# Apply migrations manually
sqlx migrate run

# Revert last migration
sqlx migrate revert

# Prepare SQLx offline cache (needed for CI / Docker builds without live DB)
cargo sqlx prepare
```

---

## 🔒 Security Notes

- The API key is compared in constant time against the configured `APP__API_KEY`
- The webhook endpoint (`/webhook/meta`) is intentionally public — Meta requires it
- Never commit `.env` to version control
- Rotate your `META__ACCESS_TOKEN` regularly via Meta Developer Console
- For production, use a secrets manager (Vault, AWS Secrets Manager, etc.)

---

## 🗺 Roadmap / Extension Points

- [ ] Retry worker as a background Tokio task
- [ ] OpenAPI / Swagger UI (utoipa already in Cargo.toml)
- [ ] Template management CRUD
- [ ] Media upload proxy endpoint
- [ ] Webhook signature verification (X-Hub-Signature-256)
- [ ] Multi-key API auth (using `api_keys` table)
- [ ] Prometheus metrics endpoint

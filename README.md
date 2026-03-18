# task-api

Minimal Task Management REST API built with Rust, Axum, and SurrealDB.

## Features

- Health check endpoint
- CRUD operations for tasks
- SurrealDB persistence
- Simple service-layer validation (`title` must not be empty)

## Tech Stack

- Rust (edition 2024)
- [Axum](https://github.com/tokio-rs/axum)
- [Tokio](https://tokio.rs/)
- [SurrealDB](https://surrealdb.com/)

## Project Structure

```text
src/
  main.rs                 # HTTP routes and handlers
  db/
    connection.rs         # SurrealDB connection from env/defaults
    repository/           # Data access layer
  models/                 # API payloads and task domain types
  service/                # Business logic and error mapping
request.http              # Ready-to-run HTTP examples
Makefile                  # Local development commands
docker-compose.yml        # SurrealDB service
```

## Prerequisites

- Rust toolchain (stable)
- Docker + Docker Compose

## Quick Start

1. Start SurrealDB:

```bash
make db-up
```

2. Run the API:

```bash
make run
```

3. Verify health:

```bash
curl http://127.0.0.1:3000/health
```

The API listens on `127.0.0.1:3000`.

## Make Targets

```bash
make help     # list available targets
make run      # run API
make dev      # start DB, then run API
make db-up    # start SurrealDB
make db-down  # stop SurrealDB
make db-logs  # follow SurrealDB logs
make db-ps    # show compose service status
```

## Environment Variables

The app uses these variables (defaults shown):

```bash
SURREALDB_URL=127.0.0.1:8000
SURREALDB_NS=main
SURREALDB_DB=main
SURREALDB_USER=root
SURREALDB_PASS=root
```

If unset, defaults are used automatically.

## API Endpoints

### Health

- `GET /health` -> `200 OK` with plain text `"OK"`

### Tasks

- `POST /tasks` -> create task (`201 Created`)
- `GET /tasks` -> list tasks (`200 OK`)
- `GET /tasks/{id}` -> fetch one task (`200 OK`, `404 Not Found`)
- `PUT /tasks/{id}` -> replace task (`200 OK`, `404 Not Found`)
- `DELETE /tasks/{id}` -> delete task (`204 No Content`, `404 Not Found`)

`{id}` can be provided as `tasks:<key>` (as returned by the API) or just `<key>`.

### Task JSON Shape

```json
{
  "id": "tasks:abc123",
  "title": "Prepare API release checklist",
  "description": "Finalize docs and smoke test before deploy.",
  "priority": "high",
  "tags": ["release", "ops"],
  "due_date": "2026-03-20",
  "estimate_minutes": 45,
  "completed": false
}
```

`priority` supports: `low`, `medium`, `high`.

## Example Requests

Use `request.http` directly in JetBrains HTTP Client, or use curl:

```bash
curl -X POST http://127.0.0.1:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{
    "title":"Prepare API release checklist",
    "description":"Finalize docs and smoke test before deploy.",
    "priority":"high",
    "tags":["release","ops"],
    "due_date":"2026-03-20",
    "estimate_minutes":45
  }'
```

## Notes

- Validation currently checks only non-empty `title`.
- Unexpected DB errors return `500` with a contextual message like `database error while trying to list tasks`.

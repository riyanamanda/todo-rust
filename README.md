# Todo API

A REST API for todos grouped into categories, written in Rust with
[axum](https://github.com/tokio-rs/axum), [sqlx](https://github.com/launchbadge/sqlx)
and PostgreSQL.

- CRUD for categories and todos, with each todo returning its category
- Filtering and offset pagination on the todo list
- Input validation and consistent JSON responses for success and error
- SQL checked against the database at compile time, with an offline cache for builds without one
- Migrations embedded in the binary and applied on startup
- Graceful shutdown on Ctrl+C and SIGTERM
- A 30-second limit on every request and every database query
- Structured logs (JSON in Docker) with a request ID on every line
- A small Docker image (distroless, non-root)

## Try it

You need [Docker](https://docs.docker.com/get-docker/) and GNU Make
(on Windows: `winget install ezwinports.make`).

**1. Start PostgreSQL**

```sh
docker run -d --name todo-postgres -p 5432:5432 \
  -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=todo_db postgres:17
```

**2. Build and run the API**

```sh
make docker-build
make docker-run
```

The API listens on `http://localhost:8080` and creates its tables on first start.
Stop it with `make docker-stop` from another terminal.

> On Linux, `host.docker.internal` (which the container uses to reach PostgreSQL
> on your machine) is not defined by default. Add
> `--add-host=host.docker.internal:host-gateway` to the `docker run` line of the
> `docker-run` target in the [Makefile](Makefile).

**3. Send requests**

Open [api.http](api.http) and send the requests from top to bottom, with the
[REST Client](https://marketplace.visualstudio.com/items?itemName=humao.rest-client)
extension for VS Code or directly in a JetBrains IDE. Each request title ends with
the status code it should return. Or use curl:

```sh
curl -X POST localhost:8080/api/v1/categories \
  -H "Content-Type: application/json" -d '{"name":"Work"}'
```

## API

| Method   | Path                      | Description                                                |
| -------- | ------------------------- | ---------------------------------------------------------- |
| `GET`    | `/health`                 | `200` when the database is reachable, `503` when it is not |
| `GET`    | `/api/v1/categories`      | List all categories                                        |
| `POST`   | `/api/v1/categories`      | Create a category                                          |
| `GET`    | `/api/v1/categories/{id}` | Get a category                                             |
| `PATCH`  | `/api/v1/categories/{id}` | Rename a category                                          |
| `DELETE` | `/api/v1/categories/{id}` | Delete a category that no todo uses                        |
| `GET`    | `/api/v1/todos`           | List todos, filtered and paginated                         |
| `POST`   | `/api/v1/todos`           | Create a todo                                              |
| `GET`    | `/api/v1/todos/{id}`      | Get a todo                                                 |
| `PATCH`  | `/api/v1/todos/{id}`      | Update the fields sent, leave the others as they are       |
| `DELETE` | `/api/v1/todos/{id}`      | Delete a todo                                              |

### Request bodies

| Body        | Fields                                                                        |
| ----------- | ----------------------------------------------------------------------------- |
| Category    | `name`: 1–50 characters after trimming, unique                                |
| New todo    | `title`: 1–200 characters after trimming; `category_id`: an existing category |
| Todo update | Any of `title`, `completed`, `category_id`; any other field is rejected       |

A missing or misspelled field in a category or new todo is reported as `required`
(see the validation error under [Responses](#responses)).

### Query parameters for `GET /api/v1/todos`

| Parameter     | Values            | Default        |
| ------------- | ----------------- | -------------- |
| `category_id` | a category id     | all categories |
| `completed`   | `true` or `false` | both           |
| `page`        | 1 or more         | `1`            |
| `per_page`    | 1 to 100          | `20`           |

Todos are ordered by id. Example: `/api/v1/todos?category_id=1&completed=false&page=2&per_page=10`.

### Responses

A single resource is wrapped in `data`:

```json
{
  "data": {
    "id": 1,
    "title": "Learn Rust",
    "completed": false,
    "category": { "id": 1, "name": "Work" },
    "created_at": "2026-12-14T09:30:00.123456Z",
    "updated_at": "2026-12-14T09:30:00.123456Z"
  }
}
```

The todo list adds `meta`:

```json
{
  "data": [ ... ],
  "meta": { "page": 1, "per_page": 20, "total": 42, "total_pages": 3 }
}
```

The category list returns `{"data": [...]}` without `meta`, as it is not paginated.
`DELETE` returns `204` with no body.

Every error has the same shape:

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "todo 99 not found"
  }
}
```

- `code` is the contract: it never changes for the same kind of error. Branch on it,
  and translate it for your users.
- `message` is for developers and always in English. It may change at any time, so do
  not show it to users or parse it.

A validation error adds `details`: for each field that broke a rule, the first rule it
broke. `params` holds the rule's settings, never the value that was sent.

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "validation failed",
    "details": {
      "category_id": { "code": "required", "params": {} },
      "title": { "code": "length", "params": { "max": 200, "min": 1 } }
    }
  }
}
```

| Rule `code` | `params`     | Used by                                                 |
| ----------- | ------------ | ------------------------------------------------------- |
| `required`  | none         | A missing or misspelled field                           |
| `length`    | `min`, `max` | `name`, `title` (counted in characters, after trimming) |
| `range`     | `min`, `max` | `page`, `per_page`                                      |
| `not_found` | none         | A todo's `category_id` that does not exist              |

| Status | `code`                   | When                                                                          |
| ------ | ------------------------ | ----------------------------------------------------------------------------- |
| `400`  | `VALIDATION_ERROR`       | A field is missing or breaks a rule, or a todo's `category_id` does not exist |
| `400`  | `BAD_REQUEST`            | Malformed JSON, or an invalid id or query parameter                           |
| `404`  | `NOT_FOUND`              | The resource or route does not exist                                          |
| `405`  | `METHOD_NOT_ALLOWED`     | The route exists but not with this method                                     |
| `409`  | `CONFLICT`               | Duplicate category name, or deleting a category that todos still use          |
| `413`  | `PAYLOAD_TOO_LARGE`      | The body is larger than 2 MB                                                  |
| `415`  | `UNSUPPORTED_MEDIA_TYPE` | The body is not sent as `Content-Type: application/json`                      |
| `422`  | `INVALID_BODY`           | The JSON is valid but does not fit: a wrong type, an unknown field on update  |
| `500`  | `INTERNAL_ERROR`         | Unexpected database error (details go to the server log, not the response)    |
| `503`  | `TIMEOUT`                | The request took longer than 30 seconds                                       |

## Local development

Requirements:

- Rust (stable, edition 2024)
- PostgreSQL, for example the container from [Try it](#try-it)
- sqlx-cli: `cargo install sqlx-cli --no-default-features --features postgres,rustls`
- GNU Make

```sh
cp .env.example .env   # local settings; the defaults match the container above
make migrate           # create the tables (see the note below)
make run
```

The `query!` and `query_as!` macros check every SQL query against `DATABASE_URL`
while compiling, so the database needs its tables before the first build. That is
why `make migrate` comes before `make run`. After that, the app applies any new
migration itself on startup.

### Make commands

Run `make` to print this list.

| Command              | What it does                                                 |
| -------------------- | ------------------------------------------------------------ |
| `make run`           | Start the server                                             |
| `make test`          | Run all tests; each API test gets its own temporary database |
| `make fmt`           | Format the code                                              |
| `make lint`          | Check formatting and clippy warnings                         |
| `make doc`           | Build the docs and open them in a browser                    |
| `make doc-check`     | Fail if the docs have a broken link or other warning         |
| `make migrate`       | Apply new migrations with sqlx-cli                           |
| `make prepare`       | Refresh `.sqlx/` after changing a query                      |
| `make prepare-check` | Fail if `.sqlx/` is out of date                              |
| `make offline-check` | Compile without a database, as the Docker build does         |
| `make ci`            | `lint`, `doc-check`, `test`, `prepare-check` before pushing  |
| `make docker-build`  | Build the Docker image                                       |
| `make docker-run`    | Run the image in the foreground                              |
| `make docker-stop`   | Stop it with SIGTERM                                         |

### Configuration

Settings come from environment variables, read from `.env` when that file exists.

| Variable         | Required  | Default                  | Description                                                                    |
| ---------------- | --------- | ------------------------ | ------------------------------------------------------------------------------ |
| `APP_HOST`       | yes       | `0.0.0.0` in Docker      | Address to listen on                                                           |
| `APP_PORT`       | yes       | `8080` in Docker         | Port to listen on                                                              |
| `APP_LOG`        | no        | `info`                   | Log filter, e.g. `debug` or `todo_app=debug,tower_http=info`                   |
| `APP_LOG_FORMAT` | no        | `text`, `json` in Docker | `text` for a terminal, `json` for log collectors; any other value means `text` |
| `DB_HOST`        | yes       |                          | PostgreSQL host                                                                |
| `DB_PORT`        | yes       |                          | PostgreSQL port                                                                |
| `DB_USERNAME`    | yes       |                          | PostgreSQL user                                                                |
| `DB_PASSWORD`    | yes       |                          | PostgreSQL password                                                            |
| `DB_NAME`        | yes       |                          | Database name                                                                  |
| `DB_MAX_CONNS`   | no        | `10`                     | Size of the connection pool                                                    |
| `DATABASE_URL`   | for tools |                          | Used by sqlx-cli, the query macros and the tests, never by the running app     |

### Logs

Each request writes one log line when it finishes, with its method, route, uri,
request ID, status and latency, plus the error message when it failed. The
request ID comes from the `x-request-id` header, is generated when missing, and
is sent back in the response, so a client can quote it in a bug report. Every
log written while handling that request, such as a database error, carries the
same ID.

### Working rules

- **Changed a SQL query?** Run `make prepare` and commit `.sqlx/` with it.
  The Docker build has no database and compiles from that cache.
- **New migration:** `sqlx migrate add -r <name>`. Never edit a migration that has
  already run: the app refuses to start when an applied migration's checksum changes.
  Create a new one instead.
- Migration files stay LF on every OS (see [.gitattributes](.gitattributes)),
  since a CRLF checkout would change their checksum.

## Project layout

Each domain has its own folder under `src/domain/` with three layers: the
**handler** speaks HTTP, the **service** holds the rules and validation, the
**repository** runs SQL. `src/http/` holds helpers that only handlers use; the
files directly in `src/` are shared by every layer.

Each service reaches its repository through a trait, so the unit tests in
`service/tests.rs` swap Postgres for an in-memory fake and run without a
database. The repository also turns database errors into its own error enum
(for example `CategoryRepoError::NameTaken`), so services never see Postgres
error codes.

```
src/
├── main.rs          startup: config, logging, database, migrations, server
├── lib.rs           module list, shared by main.rs and the API tests
├── app.rs           router, request ID and logging, 404 and 405 fallbacks
├── config.rs        environment variables
├── db.rs            connection pool, migrations, constraint error helpers
├── error.rs         AppError and its JSON error response
├── pagination.rs    page and per_page parameters, paginated response
├── health.rs        GET /health
├── logging.rs       tracing setup
├── shutdown.rs      Ctrl+C and SIGTERM handling
├── state.rs         state shared by all handlers
├── http/            helpers that only handlers use
│   ├── extract.rs   JSON, path and query extractors that return JSON errors
│   └── response.rs  the {"data": ...} wrapper
└── domain/          one folder per domain
    ├── category/    handler, service (+ service/tests.rs), repository, model
    └── todo/        handler, service (+ service/tests.rs), repository, model
migrations/          SQL migrations, embedded into the binary
build.rs             rebuilds the app when a migration changes
tests/api/           HTTP tests against a real database
.sqlx/               cached query metadata for offline builds
api.http             example requests
```

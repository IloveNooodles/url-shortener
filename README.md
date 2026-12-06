# URL Shortener

<table>
  <tr>
    <td> 
      <img width="1360" height="806" alt="image" src="https://github.com/user-attachments/assets/1e331d01-0ac9-40ce-8a78-3b9639dada41" />
    </td>
    <td>
        <img width="1337" height="815" alt="image" src="https://github.com/user-attachments/assets/18a0cd8d-81d9-40ef-a5d9-238b331ff47d" />
      </td>
   </tr> 
</table>


A URL shortener with a Rust API and a Yew frontend and Web Assembly. The backend uses Axum, Diesel, and SQLite. The frontend compiles to WebAssembly with Trunk and uses Tailwind CSS.

## Run locally

### Prerequisites

- Rust and Cargo with support for the project's Rust 2024 edition and dependencies.
- The `wasm32-unknown-unknown` target.
- Trunk and Diesel CLI with SQLite support.
- SQLite development libraries and a native C toolchain.

With a rustup-managed toolchain:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cargo install diesel_cli --no-default-features --features sqlite --locked
```

Install SQLite development libraries through your operating system's package manager, for example `libsqlite3-dev` and `pkg-config` on Debian/Ubuntu, or `sqlite3` with Homebrew on macOS.

### Start the backend

From the repository root:

```sh
cd backend
cp .env.example .env
diesel migration run
cargo run -p url-shortener
```

The API listens at <http://localhost:3001>. Check it with:

```sh
curl http://localhost:3001/health
```

The response is `Healthy`. SQLite data is stored in `backend/url_shortener.db` with the example configuration. Run migrations before starting the backend; the native application does not apply them automatically.

### Start the frontend

In a second terminal, from the repository root:

```sh
cd frontend
BACKEND_URL=http://localhost:3001 \
FRONTEND_BASE_URL=http://localhost:3001 \
trunk serve
```

Open <http://localhost:3000>.

Trunk proxies `/api/` requests to the backend on port 3001. It does not proxy short-code paths, so `FRONTEND_BASE_URL` points to the backend during local development. Despite its name, this variable is the public base URL used to build short links.

Frontend variables are read at compile time. Restart Trunk after changing them. Alternatively, copy `frontend/.env.example` to `frontend/.env`, adjust its URLs as above, and use `just frontend serve`; that recipe loads the environment file.

### Cranelift users

If your global Cargo configuration selects Cranelift for development builds, use LLVM for the WebAssembly build:

```sh
cd frontend
CARGO_PROFILE_DEV_CODEGEN_BACKEND=llvm \
BACKEND_URL=http://localhost:3001 \
FRONTEND_BASE_URL=http://localhost:3001 \
trunk serve
```

This command scopes the override to the frontend process and leaves separate backend builds on their configured backend. It requires a nightly toolchain with Cargo's codegen-backend feature enabled. Skip the override when using the default LLVM toolchain.

## Run with Docker Compose

With Docker and Docker Compose installed, run from the repository root:

```sh
docker compose up --build
```

- Frontend: <http://localhost:3000>
- Backend health check: <http://localhost:3001/health>
- Database: `./data/url_shortener.db`, persisted through a bind mount.

The backend container runs migrations on startup. Nginx serves the frontend and proxies both `/api/` and short-code paths to the backend, so Compose uses `http://localhost:3000` as the short-link base URL.

The backend runs as UID 10001. Ensure the `data` directory is writable by that user if startup reports a database permission error.

To stop the containers:

```sh
docker compose down
```

Change the frontend build arguments in `compose.yml` when using another public URL, then rebuild the frontend image.

## Configuration

Backend settings are loaded from the environment or a `.env` file in the working directory.

| Variable | Example | Purpose |
| --- | --- | --- |
| `APP_HOST` | `0.0.0.0` | Backend bind address |
| `APP_PORT` | `3001` | Backend port |
| `DATABASE_URL` | `./url_shortener.db` | SQLite database path, relative to the working directory |
| `RUST_LOG` | `debug` | Logging filter |

Frontend settings are embedded in the compiled application.

| Variable | Default | Purpose |
| --- | --- | --- |
| `BACKEND_URL` | `http://localhost:3001` | Hostname shown beside the custom short-code field |
| `FRONTEND_BASE_URL` | `http://localhost:3000` | Public base URL used for short-link destinations |

API requests use relative `/api/v1/shorten` URLs. Changing `BACKEND_URL` does not change the API proxy; configure Trunk or Nginx for that.

## API

| Method | Path | Behavior |
| --- | --- | --- |
| `GET` | `/health` | Returns `Healthy` |
| `POST` | `/api/v1/shorten` | Creates and returns a link |
| `GET` | `/api/v1/shorten` | Returns all links as a JSON array |
| `GET` | `/{short_code}` | Increments the click count and returns a temporary redirect (`307`) |

Create a link:

```sh
curl -X POST http://localhost:3001/api/v1/shorten \
  -H 'Content-Type: application/json' \
  -d '{"long_url":"https://example.com","short_url":"example","title":"Example"}'
```

`long_url` must be an absolute HTTP or HTTPS URL, and `title` must contain non-whitespace text. Omit `short_url`, set it to `null`, or leave it blank to generate a seven-character alphanumeric code. Custom codes must be unique. Use letters, numbers, hyphens, and underscores, up to 40 characters, to match the frontend and Nginx routing.

Link responses include `id`, `short_url`, `long_url`, `title`, `click`, `created_at`, and `updated_at`. Opening a short link increments `click` and updates `updated_at`.

Application errors use `{"error":"message"}` with status `400` for invalid URLs, empty titles, or duplicate codes; `404` for unknown codes; and `500` for internal failures.

A Postman collection is available at [backend/url-shortener.postman_collection.json](backend/url-shortener.postman_collection.json).

## Development

Run these commands from the repository root unless otherwise shown:

```sh
cargo test -p url-shortener
cargo check --workspace
cargo fmt --all -- --check
cargo build --release -p url-shortener
```

Build the frontend separately with Trunk:

```sh
cd frontend
trunk build --release
```

Trunk writes the frontend bundle to `frontend/dist/`. A plain Cargo build does not produce the complete browser bundle.

Optional `just` recipes include `just backend run` (migrates, builds, and starts the backend), `just frontend serve`, `just build-docker-backend`, and `just build-docker-frontend`.

## Project structure

```text
backend/
  migrations/       SQLite schema migrations
  src/handler/      HTTP request handlers
  src/usecase/      URL validation, code generation, and link operations
  src/repository/   Storage interface
  src/database/     SQLite implementation and in-memory test store
frontend/
  src/              Yew pages, link cards, and shared PageLayout
  styles/           Tailwind entry point and application styles
  trunk.toml        Development server and API proxy
  nginx.conf        Container routing
compose.yml         Frontend and backend services with persistent SQLite storage
```

## Current limits

There is no authentication or per-user isolation: the list endpoint returns all saved links. Editing, deleting, and expiring links are not implemented.

The create form currently labels the link name optional, but the backend requires it. Enter a name when creating a link.

## License

[MIT](LICENSE.md).

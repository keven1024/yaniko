<div align="center"><a name="readme-top"></a>

# Yaniko

Yaniko is a self-hosted API mocking and debugging workspace. Compose commands in the request path to shape HTTP, SSE and chunked streaming responses, or replay message flows over WebSocket path commands. The frontend ships an HTTP workbench and a request log panel so you can debug and inspect results in one place.

It pairs a React 19 + Vite frontend with a Rust + Axum backend, persists data to SQLite by default, and runs without any extra database or queue service.

English | [中文](README-zh.md)

</div>

## 🌟 Features

### Core functionality

- 🧩 **Path-based response commands** - Combine status code, headers, body and delays in the URL path, no backend code required
- 🗜️ **Response compression** - gzip, deflate, Brotli and Zstandard, with `Content-Encoding` set automatically
- 🧠 **JavaScript response scripts** - Embedded Boa engine; scripts read the request context and return dynamic responses, reusable by script ID
- 📡 **SSE and streaming** - `sse` / `stream` commands emit body chunks in order, with a configurable SSE keep-alive (default 15 seconds)
- 🔌 **WebSocket mocking** - `/ws/{*path}` accepts path commands and replays messages with delays, covering text, binary, ping/pong and close frames
- 🖥️ **Modern workbench** - Responsive React 19 + Tailwind CSS 4 + Base UI interface with Monaco editor and Shiki highlighting

### Protocol and data handling

- 📥 **Request body parsing** - JSON, text/HTML, forms, multipart, binary MIME sniffing and gRPC/protobuf
- 🧾 **Request echo** - Without a body command, the server returns method, URL, path, query params, headers, IP and duration as JSON
- 📋 **Request logs** - Persist protocol, status, outcome, duration, IP, headers and bodies
- 🧷 **Log details** - Drawer view of request and response chunks with per-field copy and refresh
- 🌐 **gRPC awareness** - Detects `application/grpc` requests and decodes the message payload

### Advanced features

- 🔐 **Session isolation** - Signed `yaniko_session` cookie isolates logs, scripts and prefixes per visitor
- 🗺️ **IP geolocation** - Embedded GeoLite2-City database resolves country, city and coordinates offline
- 🗃️ **Script and prefix APIs** - `/script` and `/prefix` support per-session creation and listing
- 💾 **Persistence with auto schema sync** - SeaORM with SQLite by default, switchable to PostgreSQL
- 🛡️ **Robustness** - Body size limits, script runtime limits, panic catching and graceful shutdown
- 🔎 **Log search** - Filter by method, protocol, status, keyword, IP and time range, with sorting and pagination

## 📸 Screenshots

> Screenshots are being prepared. Pull requests are welcome.

Planned: HTTP workbench, request builder, response list, log list, log details, WebSocket workbench.

## 🚀 Quick Start

### Prerequisites

- [Node.js](https://nodejs.org/) (20+) and [pnpm](https://pnpm.io/) 12
- Rust stable toolchain and Cargo (backend uses edition 2024)
- [bacon](https://github.com/Canop/bacon) (required by `pnpm dev:backend`; install with `cargo install bacon`)

Local development needs neither Redis nor Docker. Data is stored in `backend/data.db` (SQLite) by default.

### Run locally

```bash
# 1. Prepare the config
cp backend/config.example.yaml backend/config.yaml

# 2. Edit backend/config.yaml: replace token with a random string of 32+ chars
#    and make sure url matches the address you actually use

# 3. Install dependencies and start the full stack
pnpm install
pnpm dev
```

Open <http://localhost:5100>. The API server listens on `http://localhost:5101`. The frontend dev server proxies non-static requests (including WebSocket) to the backend.

You can also start each side separately:

```bash
pnpm dev:front     # frontend only
pnpm dev:backend   # backend only (bacon hot reload)
# Without bacon:
cd backend && cargo run
```

### Configuration

The backend loads `config.yaml`, then `.env`, then environment variables (`_` separates levels, e.g. `DATABASE_URL` maps to `database.url`).

| Key | Description | Default or example |
| --- | --- | --- |
| `host` | Listen address | `127.0.0.1` |
| `port` | Listen port | `5101` |
| `url` | Public URL, included in request echoes | `http://localhost:5101` |
| `max_body_size` | Maximum request body size in bytes | `10485760` |
| `token` | Cookie signing secret, at least 32 chars | Set your own |
| `database.url` | Database connection URL | `sqlite://data.db?mode=rwc` |

### Command reference

Commands live in the request URL path as `/command:argument/command:argument` and can be combined freely.

| Command | Description | Example |
| --- | --- | --- |
| `c` or `code` | HTTP status code (200–599) | `c:201` |
| `h` or `header` | Response header name and value | `h:content-type:application/json` |
| `b` or `body` | Response body; repeatable | `b:hello` |
| `d` or `delay` | Delay in seconds (0–120 per value) | `d:0.5` |
| `a` or `abort` | Abort immediately or after 0–120 seconds. Responses that finish earlier, including the default echo, are unaffected. | `/d:5/a:3`, `/stream/b:a:b:c/d:1/a:2.5` |
| `e` or `encoding` | Response encoding: `gzip`, `deflate`, `br`, `zstd`, `identity` or `none` | `e:gzip` |
| `s` or `script` | Reference a saved script | `s:<script-id>` |
| `sse` | Respond with Server-Sent Events | `/sse` |
| `ka` or `keepalive` | SSE only. Send a keep-alive comment after each idle interval (0–120 seconds, default 15). Set to 0 to disable. | `/sse/ka:5/d:12/b:hello`, `/sse/ka:0` |
| `stream` | Respond with a chunked stream | `/stream` |

For example:

```text
http://localhost:5100/users/c:201/h:content-type:application/json/b:hello/d:0.5
```

This returns status `201`, sets `Content-Type`, responds with the JSON string `"hello"`, and adds a delay of about 0.5 seconds.

Notes:

- Regular HTTP responses choose the body (`b`) and delay (`d`) independently at random, even when both lists have the same length.
- `sse` and `stream` send all chunks in order. If there is one delay per chunk, each chunk uses the corresponding `d` value before sending. Otherwise, a delay is chosen at random from the supplied `d` values before each chunk.
- `/` and `:` are separators. Escape them with a backslash when they appear inside an argument.
- Without `b`, the server returns JSON built from the request information.

### JavaScript scripts

Export a function as the default export. It receives the request data and returns an object with `status`, `headers`, `body`, `delay`, `encoding` and related fields. Returned `body`, `delay`, `status` (200–599) and `headers` override the path commands only when non-empty; `encoding` always follows the script result and defaults to `identity` (no compression).

```js
export default function (data) {
  return {
    status: 200,
    headers: { "content-type": "application/json" },
    body: [JSON.stringify({ path: data.path, query: data.params })],
  };
}
```

`data` contains the request context: `method`, `url`, `path`, `params`, `headers`, `ip`, `duration` and the parsed `body`. Saving a script returns its ID, which you reference with `s:<script-id>`:

```bash
curl -X POST --data-binary @script.js http://localhost:5101/script
# => {"success":true,"data":{"id":"..."}}
```

Generator scripts default to SSE. Each `yield` sends one event. An object with exactly two fields, `event` and `data`, sends a named event with `data` as its payload if `event` is a string without carriage returns or line feeds. Otherwise, Yaniko sends the entire value as the payload. Strings are sent as plain text and other payloads as JSON.

```js
export default function* () {
  yield { event: "message_start", data: { type: "message_start" } };
  yield { event: "delta", data: "hello" };
  yield "[DONE]";
}
```

## 🏗️ Technical Architecture

### Frontend stack

- **React 19** - UI framework with React Compiler enabled
- **Vite** - Dev server and build tool
- **TypeScript** - Full type safety
- **Tailwind CSS 4** - Utility-first styling
- **Base UI + shadcn-style components** - Accessible primitives and UI composition
- **TanStack Table** - Log table sorting and pagination
- **SWR** - Data fetching and caching
- **Zustand** - Lightweight state management
- **React Hook Form** - Form state management
- **Monaco Editor / Shiki** - Code editing and syntax highlighting

### Backend stack

- **Rust 2024** - High-performance, memory-safe language
- **Axum 0.8** - HTTP and WebSocket framework
- **Tokio** - Async runtime
- **SeaORM 2** - Async ORM with SQLite by default and PostgreSQL support
- **Boa** - Pure-Rust JavaScript engine for dynamic response scripts
- **tower-http** - Middleware and panic catching
- **maxminddb** - Embedded GeoLite2 IP geolocation
- **garde** - Config and query parameter validation
- **tracing** - Structured logging

### Build and tooling

- **Node.js** - Frontend runtime
- **pnpm** - Package manager and workspace
- **Lefthook** - Git hooks management
- **Prettier / rustfmt** - Code formatting
- **oxlint / clippy** - Static analysis for frontend and backend
- **bacon** - Backend hot reload during development

### Storage

- **SQLite (default)** - Request logs, scripts and prefixes; schema syncs on startup
- **PostgreSQL (optional)** - Switch via SeaORM for larger deployments
- **Embedded GeoLite2** - Bundled with the binary for offline IP geolocation

## 📁 Project Structure

```text
fakeapi/
├── front/                        # Frontend (React 19 + Vite)
│   └── src/
│       ├── pages/                # Overview, HTTP workbench, logs and dev tools
│       ├── components/           # UI, form fields, command editor, Monaco wrapper
│       ├── hooks/                # Custom hooks
│       ├── lib/                  # Highlighting and shared helpers
│       └── utils/                # URL, command and formatting utilities
├── backend/                      # API service (Rust + Axum)
│   ├── assets/                   # Embedded GeoLite2-City database
│   ├── config.example.yaml       # Example configuration
│   └── src/
│       ├── handler/              # HTTP / WebSocket / script / prefix / log entry points
│       ├── service/              # Command parsing, response rendering, script execution
│       ├── domain/               # Domain models and conversions
│       ├── repo/                 # SeaORM data access
│       ├── schema/               # Table definitions
│       ├── middleware/           # Session cookie, client IP and logging middleware
│       └── utils/                # Compression, script runtime, database helpers
├── pnpm-workspace.yaml           # pnpm workspace configuration
├── lefthook.yml                  # Git hooks (Prettier / rustfmt)
└── package.json                  # Root scripts (dev / test / fmt)
```

## 🔧 Development Guide

### Common commands

```bash
pnpm dev                # start frontend and backend together
pnpm dev:front          # frontend only
pnpm dev:backend        # backend only (bacon)
pnpm test               # run backend tests
pnpm fmt                # format staged files via Lefthook and re-stage
pnpm --dir front lint   # run oxlint
```

### Linting and builds

```bash
pnpm --dir front build                   # frontend type check and build
cd backend && cargo clippy --all-targets # backend static analysis (used in CI)
cd backend && cargo build --release      # backend release build
```

The frontend build output lives in `front/dist/` and can be served by any static server, with API requests proxied to the backend. CI runs oxlint when the frontend changes and clippy when the backend changes.

Lefthook formats staged files on commit: Prettier for the frontend and rustfmt for the backend.

### HTTP benchmark before log write optimization

Both runs scheduled 108,299 iterations. All requests returned HTTP 200. The run with synchronous log writes dropped 7,421 iterations before sending a request, so they did not count toward the HTTP failure rate. The health check completed every iteration. Comparing different endpoints cannot isolate the cost of log writes.

| Metric | Health check (`/health`) | Synchronous log writes |
| --- | ---: | ---: |
| P95 latency | 1.17 ms | 1,250 ms |
| Dropped iterations (`dropped_iterations`) | 0 | 7,421 |
| HTTP request failure rate | 0.00% | 0.00% |
| HTTP 200 check pass rate | 100.00% | 100.00% |
| Total requests | 108,299 | 100,878 |
| Average throughput over the full run | 601.65 req/s | 560.42 req/s |
| Mean latency | 524.27 µs | 642.32 ms |
| P50 latency | 315 µs | 846.18 ms |
| P90 latency | 888 µs | 1,180 ms |
| Maximum latency | 198.59 ms | 1,940 ms |
| Peak virtual users | 21 | 1,000 |

Run `k6 run perf/http.js` from the repository root. The script defaults to `GET http://127.0.0.1:5101/hi`. Override the target with `BASE_URL` and `ENDPOINT`. Each iteration sends one request. The target rate starts at 20 iterations/s and ramps to 100, 500, and 1,000 in successive 30-second stages. It holds at 1,000 for 60 seconds, then ramps down to zero over 30 seconds. The table covers the full three minutes.

Run `k6 run -e ENDPOINT=/health perf/http.js` to repeat the health check.

After optimizing log writes, repeat the test with the same environment, endpoint, and load profile. Add an “After” column and compare P95 latency and dropped iterations first.

## 📝 Roadmap

### Completed ✅

- Path-command HTTP responses (status, headers, body, delay)
- gzip / deflate / Brotli / Zstandard response compression
- JavaScript dynamic responses with reusable script IDs
- SSE and chunked streaming responses
- WebSocket path-command message replay
- JSON / form / multipart / binary / gRPC body parsing
- Request logs and details (request and response chunks)
- Log filtering, sorting, pagination and time-range queries
- Session isolation via signed cookies
- IP geolocation with embedded GeoLite2

### Planned 🚧

- WebSocket workbench UI
- Script editor and debugging panel
- Request collections, history replay and environment variables
- Docker / Docker Compose deployment
- Multi-language UI
- Log export (HAR / cURL)

## 🤝 Contributing

Issues and pull requests are welcome. Please run `pnpm fmt` and `pnpm test` before submitting.

## 📄 License

Licensed under the [GNU AGPL v3](LICENSE).

## 🔗 Related Links

- [React documentation](https://react.dev/)
- [Vite documentation](https://vite.dev/)
- [Tailwind CSS documentation](https://tailwindcss.com/)
- [Axum documentation](https://docs.rs/axum)
- [SeaORM documentation](https://www.sea-ql.org/SeaORM/)
- [Boa engine](https://github.com/boa-dev/boa)

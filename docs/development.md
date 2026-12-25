# Development Guide

## Local Startup

Prepare Node.js, pnpm 12, Rust, and Cargo, then configure `backend/config.yaml` according to [Quick Start](quick-start.md). Run the following commands from the repository root.

```bash
cargo install bacon  # Install the backend hot-reload tool once
pnpm install
pnpm dev
```

After startup, open <http://localhost:5100>. By default, the frontend development server proxies API requests to `http://127.0.0.1:5101`.

## pnpm Commands

| Command | Purpose |
| --- | --- |
| `pnpm install` | Install workspace dependencies and run `prepare` to install Git hooks |
| `pnpm dev` | Start the frontend and backend together |
| `pnpm dev:front` or `pnpm --dir front dev` | Start only the Vite frontend development server |
| `pnpm dev:backend` | Start only the backend; bacon watches code changes and restarts the service |
| `pnpm lint` | Lint the frontend and backend in parallel |
| `pnpm lint:front` | Lint frontend code with Oxlint |
| `pnpm lint:backend` | Lint all backend build targets, including tests and examples, with Clippy |
| `pnpm test` | Run project tests (currently backend tests only) |
| `pnpm test:backend` | Run `cargo test` in `backend/` |
| `pnpm perf:http` | Run [HTTP load tests](benchmark.md) with the web dashboard; requires k6 |
| `pnpm run prepare` | Manually install Lefthook Git hooks |

## Project Structure

```text
.
├── backend/                  # Backend service (Rust + Axum)
│   ├── assets/               # GeoLite2 IP geolocation database
│   ├── config.example.yaml   # Configuration template
│   ├── config.yaml           # Local configuration, copied from template before first run
│   └── src/
│       ├── main.rs           # Service entry point
│       ├── config.rs         # Configuration loading and validation
│       ├── route.rs          # Route definitions
│       ├── handler/          # HTTP, WebSocket, and other request handlers
│       ├── middleware/       # Session, client IP, and request log middleware
│       ├── service/          # Command parsing, response generation, and script execution
│       ├── repo/             # Data access
│       └── schema/           # Table definitions
├── front/                    # Frontend application (React + Vite)
│   └── src/
│       ├── main.tsx          # Application entry point
│       ├── pages/            # Workbench, logs, library, and other pages
│       ├── components/       # Shared components
│       └── hooks/            # Custom React hooks
├── docs/                     # Quick start, guides, and benchmark results
├── perf/                     # HTTP, SSE, and WebSocket load test scripts
├── package.json              # Development, test, and format commands
└── pnpm-workspace.yaml       # pnpm workspace configuration
```

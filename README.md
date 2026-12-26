<div align="center"><a name="readme-top"></a>

<img src="image/logo.png" alt="Yaniko Logo" width="128" style="border-radius: 12px;" />

# Yaniko

**A next-generation httpbin for API developers and teams debugging upstream providers in LLM gateways.**

Yaniko is a self-hosted workbench for mocking and debugging APIs. Combine commands in the URL path or write JavaScript to generate responses based on incoming requests. Simulate protocol behavior and failure scenarios over HTTP, SSE, and WebSocket.

When testing an LLM gateway, you can make a mock provider stream a reply one word at a time, delay the first token by a few seconds, or return HTTP 429 to see how the gateway handles rate limits.

The project is named after [Yaniko Satou](https://chainsmoker-cat.fandom.com/wiki/Yaniko_Satou).

The project consists of a React 19 + Vite frontend and a Rust + Axum backend. It uses SQLite for persistence by default, so it runs without any additional database or queue service.

English | [中文](README-zh.md)

</div>

## 🌟 Core Features

### Core Capabilities

- 🧩 **Path-command responses** - Combine status codes, response headers, response bodies, and delays in the URL path without writing backend code
- 🗜️ **Multiple response encodings** - Supports gzip, deflate, Brotli, and Zstandard, and automatically sets `Content-Encoding`
- 🧠 **JavaScript script responses** - Built-in Boa engine; scripts can read the request context and return responses dynamically, and can be reused by script ID after saving
- 📡 **SSE and streaming responses** - `sse` / `stream` commands push chunks in order; the SSE heartbeat interval is configurable and defaults to 15 seconds
- 🔌 **WebSocket mock** - `/ws/{*path}` supports path commands and replays messages one by one with delays, compatible with text, binary, ping/pong, and close frames
- 🖥️ **Modern workbench** - Responsive UI built with React 19 + Tailwind CSS 4 + Base UI, with an integrated Monaco editor and Shiki highlighting

### Protocols and Data Handling

- 📥 **Multi-type request body parsing** - Supports JSON, text/HTML, forms, multipart, binary MIME sniffing, and gRPC/protobuf
- 🧾 **Request echo** - When no response body is specified, returns JSON data describing the method, URL, path, query parameters, headers, IP, and duration
- 📋 **Request logs** - Records protocol, status code, result, duration, IP, request/response headers, and bodies
- 🧷 **Log details** - View request and response chunks in a drawer, with per-item copy and one-click refresh
- 🌐 **gRPC request detection** - Automatically detects `application/grpc` requests and decodes message contents

### Advanced Features

- 🔐 **Session isolation** - Distinguishes visitors with the signed cookie `yaniko_session`; logs, scripts, and prefixes are isolated per session
- 🗺️ **IP geolocation** - Embedded GeoLite2-City database resolves client IP country, city, and coordinates offline
- 🗃️ **Script and prefix management** - `/script` and `/prefix` support per-session saving and listing
- 💾 **Persistence and automatic schema sync** - Powered by SeaORM; uses SQLite by default and can switch to PostgreSQL, syncing table schemas automatically at startup
- 🛡️ **Stability safeguards** - Request body size limits, script runtime resource limits, panic fallback, and graceful shutdown
- 🔎 **Log search** - Filter by method, protocol, status code, keyword, IP, and time range, with sorting and pagination

## 📚 Documentation

- [Quick Start](docs/quick-start.md) — Configuration and startup
- [Guides](docs/guides.md) — Path commands, WebSocket, and JavaScript scripts
- [Development Guide](docs/development.md) — Project structure, development commands, and tests
- [Benchmark](docs/benchmark.md) — HTTP and script load test methods and results

## 📸 Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <b>Home</b><br>
      <img src="image/home.png" alt="Home"><br>
      Home entry points and feature examples
    </td>
    <td width="50%" align="center">
      <b>HTTP Workbench</b><br>
      <img src="image/http.png" alt="HTTP Workbench"><br>
      Compose path commands in the request URL and view the run list on the right after sending
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>Library</b><br>
      <img src="image/library.png" alt="Library"><br>
      Manage prefixes and scripts for the current session
    </td>
    <td width="50%" align="center">
      <b>Request Logs</b><br>
      <img src="image/log.png" alt="Request Logs"><br>
      Filter request records by time, method, status code, and protocol
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>Log Details</b><br>
      <img src="image/log-detail.png" alt="Log Details"><br>
      Inspect request and response headers, bodies, and interaction chunks in a drawer
    </td>
    <td width="50%" align="center">
      <b>Create Script</b><br>
      <img src="image/script-new.png" alt="Create Script"><br>
      Quickly write JavaScript response scripts using built-in examples
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>Edit and Debug Scripts</b><br>
      <img src="image/script-edit.png" alt="Edit and Debug Scripts"><br>
      Continue editing after saving and send requests on the right to verify responses
    </td>
    <td width="50%"></td>
  </tr>
</table>

## 📝 Roadmap

### Completed ✅

- Path commands for building HTTP responses (status code, headers, body, delay)
- gzip / deflate / Brotli / Zstandard response compression
- JavaScript script dynamic responses and script ID reuse
- SSE and chunked streaming responses
- WebSocket path-command message replay
- JSON / form / multipart / binary / gRPC request body parsing
- Request logs and detail view (including request and response chunks)
- Log filtering, sorting, pagination, and time-range queries
- Signed-cookie session isolation
- IP geolocation with embedded GeoLite2

### Planned 🚧

- WebSocket workbench UI
- Script editor and debugging panel
- One-click deployment with Docker / Docker Compose
- UI internationalization

## 🤝 Contributing

Issues and pull requests are welcome. Please run `pnpm test` before submitting.

## 📄 License

Licensed under [GNU AGPL v3](LICENSE).

## 🔗 Links

- [React Documentation](https://react.dev/)
- [Vite Documentation](https://vite.dev/)
- [Tailwind CSS Documentation](https://tailwindcss.com/)
- [Axum Documentation](https://docs.rs/axum)
- [SeaORM Documentation](https://www.sea-ql.org/SeaORM/)
- [Boa Engine](https://github.com/boa-dev/boa)

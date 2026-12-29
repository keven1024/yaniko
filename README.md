<div align="center"><a name="readme-top"></a>

<img src="image/logo.png" alt="Yaniko Logo" width="128" style="border-radius: 12px;" />

# Yaniko

**A self-hosted workbench for mocking and debugging HTTP, SSE, and WebSocket APIs.**

Combine commands in a URL to simulate rate limits, delays, and dropped connections. To test an LLM gateway, start with a built-in OpenAI, Anthropic, or Gemini script, delay the first token, and see how the gateway handles a timeout.

English | [中文](README-zh.md)

</div>

![Testing an OpenAI Chat Completions script alongside its JSON response](image/script-edit.png)

## 🚀 Try three requests

Follow the [Quick Start](docs/quick-start.md) to run Yaniko with Docker. Choose an example on the [home page](http://localhost:5100) to open its URL in **API Client**, or run these commands in a terminal.

```sh
# Simulate a rate limit with HTTP 429 and Retry-After: 5
curl -i http://localhost:5100/c:429/h:Retry-After:5/b:busy

# Send one immediately and two a second later
curl -N http://localhost:5100/sse/b:one:two/d:0:1/ka:15
```

For WebSocket, open the **WebSocket** example on the home page and click **Connect**. After receiving `one` and `two`, send `/b:queued:processing:complete/d:0.25` in **Message**. The server sends three progress updates, 250 ms apart.

## 🌟 Features

- **Mock responses** · Set status codes, headers, bodies, and delays. Control SSE heartbeats, interrupt a stream, or test gzip, deflate, Brotli, and Zstandard compression.
- **Debug requests** · Inspect the response body, headers, timing, and size in API Client or the script editor. SSE and WebSocket views retain the latest 1,000 events with expandable payloads and millisecond timestamps.
- **Reuse scripts** · Generate responses from request data in JavaScript and call saved scripts via `/s:<script-id>`. Manage scripts and shareable URL prefixes in Library.
- **Trace exchanges** · Switch to Logs to inspect a request, or filter the Log page by time, method, protocol, and status. Open a record to review individual chunks and WebSocket messages.

Yaniko uses React 19, Vite, Rust, and Axum. SQLite is the default database, with PostgreSQL also supported. Each session has its own logs, prefixes, and scripts. The default retention periods are **3, 7, and 30 days** respectively. Cleanup runs daily at 03:00 server time. See the [configuration guide](docs/quick-start.md) to adjust retention.

## 📚 Documentation

- [Quick Start](docs/quick-start.md) — Configuration and startup
- [Guides](docs/guides.md) — Path commands, WebSocket, and JavaScript scripts
- [Development Guide](docs/development.md) — Project structure, development commands, and tests
- [Benchmark](docs/benchmark.md) — HTTP and script load test methods and results

## 📸 Screenshots

<table>
  <tr>
    <td width="50%" align="center"><b>Home page examples</b><br><img src="image/home.png" alt="Home page examples"></td>
    <td width="50%" align="center"><b>HTTP 201 response in API Client</b><br><img src="image/http.png" alt="HTTP 201 response in API Client"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>SSE events and timestamps</b><br><img src="image/sse.png" alt="SSE events and timestamps"></td>
    <td width="50%" align="center"><b>WebSocket messages in both directions</b><br><img src="image/websocket.png" alt="WebSocket messages in both directions"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>Script examples</b><br><img src="image/script-new.png" alt="Script examples"></td>
    <td width="50%" align="center"><b>Prefix and script library</b><br><img src="image/library.png" alt="Prefix and script library"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>Request logs</b><br><img src="image/log.png" alt="Request logs"></td>
    <td width="50%" align="center"><b>WebSocket interaction details</b><br><img src="image/log-detail.png" alt="WebSocket interaction details"></td>
  </tr>
</table>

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

The project is named after [Yaniko Satou](https://chainsmoker-cat.fandom.com/wiki/Yaniko_Satou).

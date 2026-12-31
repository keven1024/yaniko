# Guides

## HTTP Path Commands

Commands are placed in the request URL path using the format `/command:argument/command:argument`, and can be combined freely.

| Command | Description | Example |
| --- | --- | --- |
| `c` or `code` | HTTP status code (200–599) | `c:201` |
| `h` or `header` | Response header name and value | `h:content-type:application%5C%2Fjson` |
| `b` or `body` | Multiple response bodies separated by `:` | `b:hello:world` |
| `d` or `delay` | Delay in seconds, each value from 0–120 seconds | `d:0.5` |
| `a` or `abort` | Abort abnormally immediately or after 0–120 seconds. Default echo and other responses will not be aborted if they complete earlier. | `/d:5/a:3`, `/stream/b:a:b:c/d:1/a:2.5` |
| `e` or `encoding` | Response encoding: `gzip`, `deflate`, `br`, `zstd`, `identity`, or `none` | `e:gzip` |
| `s` or `script` | Reference a saved script | `s:<script-id>` |
| `sse` | Return as Server-Sent Events | `/sse` |
| `ka` or `keepalive` | Applies only to SSE. Sends a heartbeat comment when idle for the specified interval, from 0–120 seconds, defaulting to 15 seconds; set to 0 to disable. | `/sse/ka:5/d:12/b:hello`, `/sse/ka:0` |
| `stream` | Return as a chunked streaming response | `/stream` |

For example:

```text
http://localhost:5101/users/c:201/h:content-type:application%5C%2Fjson/b:hello/d:0.5
```

This request returns status `201`, sets `Content-Type`, responds with the JSON string `"hello"`, and delays for about 0.5 seconds.

Notes:

- Regular HTTP responses pick body and delay independently at random from `b` and `d`, even when the two have the same number of items.
- `sse` and `stream` send all chunks in order. When the number of delay values equals the number of chunks, each corresponding `d` value is used in order before each chunk. When the counts differ, a random `d` value is chosen before each send.
- `/` and `:` are command separators; escape them with a backslash when they appear in arguments.
- When `b` is not specified, the backend returns JSON data built from the request information.

## WebSocket

Connect with a WebSocket client to `/ws/`. You can specify commands in the handshake path or send text commands after connecting. For example, connecting to `/ws/b:ready` first receives a `"ready"` frame, and sending `/b:hello:world` then receives `"hello"` followed by `"world"`. When no response body or script is specified, request data is echoed frame by frame as top-level fields, just like SSE and regular streams.

When a new command containing `script`, `body`, or `delay` is received, the current response stream stops and the new response is sent instead. Regular text and binary messages are echoed independently; Ping and Pong do not interrupt the current stream.

Sending `/abort:10` alone lets the current stream continue, then disconnects after 10 seconds. `/a` or `/abort` disconnects immediately by default, and accepts a delay from 0–120 seconds. For example, `/b:hello/abort:0.5` replies with `"hello"` and disconnects 0.5 seconds after the command is received. Later messages do not cancel the timer; if multiple abort commands are given, the earliest deadline wins.

| Command | Description | Example |
| --- | --- | --- |
| `b` or `body` | Send messages in order | `/b:hello:world` |
| `d` or `delay` | Delay before each message (0–120 seconds) | `/b:hello/d:0.5` |
| `s` or `script` | Use a saved script to generate messages | `/s:<script-id>` |
| `a` or `abort` | Disconnect directly | `/a:1` |

## JavaScript Scripts

Call `cmd(path)` with a command string without a leading slash. It synchronously returns an ordered array of `[name, args]` pairs without executing the commands.

```js
cmd("delay:1/header:key:value/abort")
// [["delay", ["1"]], ["header", ["key", "value"]], ["abort", []]]
```

HTTP scripts use `export default` to export a function that receives request data and returns a response object. It can set `status` (200–599), `headers`, `body`, `protocol`, and `encoding`. Compression is not enabled for SSE.

```js
export default function (data) {
  return {
    status: 200,
    headers: { "content-type": "application/json" },
    body: { path: data.path, query: data.params },
  };
}
```

`data` contains the request context: `method`, `url`, `path`, `params`, `headers`, `ip`, `duration`, and the parsed `body`. After saving a script you receive a script ID, which can then be referenced with `s:<script-id>`:

```bash
curl -X POST --data-binary @script.js http://localhost:5101/script
# => {"success":true,"data":{"id":"..."}}
```

Both HTTP and WebSocket streaming scripts place the generator in the response object's `body`, supporting `*body()`, `async *body()`, or a generator instance. For older scripts, change the top-level generator to the form below. For WebSocket, returning a regular value via `{ body: value }` sends one frame; when using a generator, each `yield` sends one frame.

The `delay` field returned by WebSocket scripts is ignored. Regular messages use the delay from the command. Generators ignore the command delay; you can control send intervals in async generators with `await sleep(milliseconds)`.

```js
// WebSocket sends the received message followed by a completion marker.
export default ({ body }) => ({
  async *body() {
    yield body;
    await sleep(100);
    yield "done";
  },
});
```

The HTTP script `protocol` can be `http` (regular response, non-generator only), `sse` (event stream), `stream` (regular chunked stream), or `ws` (requires a WebSocket handshake). When omitted, the path setting is preserved. When the path also does not specify `/sse`, `/stream`, or `/ws`, it is treated as a regular HTTP response and the generator only reads the first item.

In SSE mode, each `yield` sends one event. Yaniko uses the event name and sends the value of `data` only when the object contains exactly two fields, `event` and `data`, and `event` is a string without carriage returns or line feeds. Other values are sent as data as a whole. Strings are sent as-is; other data is JSON-encoded.

```js
export default function () {
  return {
    protocol: "sse",
    *body() {
      yield { event: "message_start", data: { type: "message_start" } };
      yield { event: "delta", data: "hello" };
      yield "[DONE]";
    },
  };
}
```

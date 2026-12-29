# 使用指南

## HTTP 路径命令

命令写在请求 URL 的路径中，格式为 `/命令:参数/命令:参数`，可以自由组合。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `c` 或 `code` | HTTP 状态码（200–599） | `c:201` |
| `h` 或 `header` | 响应头名称与值 | `h:content-type:application%5C%2Fjson` |
| `b` 或 `body` | 多个响应正文用 `:` 分隔 | `b:hello:world` |
| `d` 或 `delay` | 延迟秒数，每个值为 0–120 秒 | `d:0.5` |
| `a` 或 `abort` | 立即或在 0–120 秒后异常中断。默认回显和其他响应如果提前完成，就不会被中断。 | `/d:5/a:3`、`/stream/b:a:b:c/d:1/a:2.5` |
| `e` 或 `encoding` | 响应编码：`gzip`、`deflate`、`br`、`zstd`、`identity` 或 `none` | `e:gzip` |
| `s` 或 `script` | 引用已保存的脚本 | `s:<脚本ID>` |
| `sse` | 以 Server-Sent Events 返回 | `/sse` |
| `ka` 或 `keepalive` | 仅对 SSE 生效。空闲达到指定间隔时发送心跳注释，间隔为 0–120 秒，默认 15 秒，设为 0 关闭。 | `/sse/ka:5/d:12/b:hello`、`/sse/ka:0` |
| `stream` | 以分片流式响应返回 | `/stream` |

例如：

```text
http://localhost:5101/users/c:201/h:content-type:application%5C%2Fjson/b:hello/d:0.5
```

该请求会返回 `201` 状态码，设置 `Content-Type`，响应正文为 JSON 字符串 `"hello"`，并延迟约 0.5 秒。

补充说明：

- 普通 HTTP 响应分别从 `b` 和 `d` 中独立随机选择正文和延迟，即使两者数量相同也一样。
- `sse` 和 `stream` 按顺序发送所有分片。延迟值与分片数量相同时，每个分片发送前按顺序使用对应的 `d` 值。数量不同时，每次发送前从提供的 `d` 值中随机选一个。
- `/` 和 `:` 是命令分隔符，参数中需要包含它们时请使用反斜杠转义。
- 不指定 `b` 时，后端返回由请求信息组成的 JSON 数据。

## WebSocket

使用 WebSocket 客户端连接 `/ws/`。可以在握手路径中指定命令，也可以在连接后发送文本命令。例如连接 `/ws/b:ready` 会先收到一帧 `"ready"`，再发送 `/b:hello:world` 会依次收到 `"hello"` 和 `"world"`。未指定响应体或脚本时，与 SSE 和普通流一样，按顶层字段逐帧回显请求数据。

收到含 `script`、`body` 或 `delay` 的新命令时，停止当前响应流，改为发送新响应。普通文本和二进制消息会独立回显，Ping 和 Pong 不会打断当前流。

单独发送 `/abort:10` 时，当前流会继续输出，连接在 10 秒后断开。`/a` 或 `/abort` 默认立即断开连接，可指定 0–120 秒的延迟。例如 `/b:hello/abort:0.5` 先回复 `"hello"`，再于收到命令 0.5 秒后断开。后续消息不会取消计时，多个断开命令以最早到期的为准。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `b` 或 `body` | 按顺序发送消息 | `/b:hello:world` |
| `d` 或 `delay` | 每条消息发送前的延迟（0–120 秒） | `/b:hello/d:0.5` |
| `s` 或 `script` | 使用已保存的脚本生成消息 | `/s:<脚本ID>` |
| `a` 或 `abort` | 直接断开连接 | `/a:1` |

## JavaScript 脚本

脚本可调用同步函数 `cmd(path)`，按顺序获取 `[命令名, 参数数组]`。传入不带开头斜杠的命令字符串，函数只解析命令，不执行命令。

```js
cmd("delay:1/header:key:value/abort")
// [["delay", ["1"]], ["header", ["key", "value"]], ["abort", []]]
```

HTTP 脚本使用 `export default` 导出函数，接收请求数据并返回响应对象。可设置 `status`（200–599）、`headers`、`body`、`protocol` 和 `encoding`。SSE 不启用压缩。

```js
export default function (data) {
  return {
    status: 200,
    headers: { "content-type": "application/json" },
    body: { path: data.path, query: data.params },
  };
}
```

`data` 中包含请求上下文：`method`、`url`、`path`、`params`、`headers`、`ip`、`duration` 以及解析后的 `body`。保存脚本后会得到脚本 ID，随后通过 `s:<脚本ID>` 引用：

```bash
curl -X POST --data-binary @script.js http://localhost:5101/script
# => {"success":true,"data":{"id":"..."}}
```

HTTP 和 WebSocket 流式脚本都把生成器放在响应对象的 `body` 中，支持 `*body()`、`async *body()` 或生成器实例。旧脚本需将顶层生成器改成下面的写法。WebSocket 返回普通值时用 `{ body: value }` 发送一帧，使用生成器时每次 `yield` 发送一帧。

WebSocket 脚本返回的 `delay` 字段会被忽略。普通消息沿用命令中的延迟。生成器忽略命令延迟，可在异步生成器中使用 `await sleep(毫秒数)` 控制发送间隔。

```js
// WebSocket 依次发送收到的消息和结束标记。
export default ({ body }) => ({
  async *body() {
    yield body;
    await sleep(100);
    yield "done";
  },
});
```

HTTP 脚本的 `protocol` 可选 `http`（普通响应，仅支持非生成器）、`sse`（事件流）、`stream`（普通分块流）或 `ws`（需 WebSocket 握手）。省略时保留路径设置。路径也未指定 `/sse`、`/stream` 或 `/ws` 时，按普通 HTTP 响应处理，生成器只会读取第一项。

在 SSE 模式下，每次 `yield` 发送一个事件。仅当对象恰好包含 `event` 和 `data` 两个字段，且 `event` 是不含回车或换行的字符串时，Yaniko 才使用该事件名并发送 `data` 的值。其他值整体作为数据发送。字符串按原文发送，其他数据按 JSON 编码。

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

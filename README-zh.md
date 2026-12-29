<div align="center"><a name="readme-top"></a>

<img src="image/logo.png" alt="Yaniko Logo" width="128" style="border-radius: 12px;" />

# Yaniko

**自托管的 API 模拟与调试工作台，支持 HTTP、SSE 和 WebSocket。**

在 URL 里组合命令就能模拟限流、延迟和断流。调试 LLM 网关时，可以直接使用内置的 OpenAI、Anthropic 或 Gemini 脚本，修改首个 token 的等待时间，再观察网关如何处理超时。

[English](README.md) | 中文

</div>

![在脚本编辑器中调试 OpenAI Chat Completions 并查看 JSON 响应](image/script-edit.png)

## 🚀 试试这三个请求

按[快速开始](docs/quick-start-zh.md)用 Docker 启动 Yaniko，打开 [首页](http://localhost:5100)，点击示例即可在 **API Client** 中载入完整 URL。也可以直接在终端运行以下命令。

```sh
# 模拟限流，返回 HTTP 429 和 Retry-After: 5
curl -i http://localhost:5100/c:429/h:Retry-After:5/b:busy

# 立即发送 one，一秒后发送 two
curl -N http://localhost:5100/sse/b:one:two/d:0:1/ka:15
```

要测试 WebSocket，点击首页的 **WebSocket** 示例，再点击 **Connect**。收到 `one` 和 `two` 后，在 **Message** 中发送 `/b:queued:processing:complete/d:0.25`，服务端会每隔 250 毫秒推送一条进度消息。

## 🌟 功能

- **模拟响应** · 设置状态码、响应头、响应体和延迟，控制 SSE 心跳或中途断开连接。支持 gzip、deflate、Brotli 和 Zstandard 压缩。
- **调试请求** · 在 API Client 或脚本编辑器里查看响应体、响应头、耗时和大小。SSE 和 WebSocket 视图保留最近 1,000 条事件，可展开查看内容和毫秒级时间戳。
- **复用脚本** · 用 JavaScript 根据请求生成响应，保存后通过 `/s:<script-id>` 调用。在 Library 中管理脚本和可分享的 URL 前缀。
- **排查问题** · 切换到 Logs 查看当前请求，或在 Log 页面按时间、方法、协议和状态码筛选记录，逐条检查流式分片和 WebSocket 消息。

Yaniko 使用 React 19、Vite、Rust 和 Axum，默认使用 SQLite，也支持 PostgreSQL。日志、前缀和脚本按会话隔离，默认分别保留 **3 天、7 天和 30 天**。服务端每天按本地时间凌晨 3 点清理过期记录，保留时间可在[配置文件](docs/quick-start-zh.md)中调整。

## 📚 文档

- [快速开始](docs/quick-start-zh.md) — 配置与启动
- [使用指南](docs/guides-zh.md) — 路径命令、WebSocket 与 JavaScript 脚本
- [开发指南](docs/development-zh.md) — 项目结构、开发命令与测试
- [性能测试](docs/benchmark-zh.md) — HTTP 与脚本压测方法及结果

## 📸 界面预览

<table>
  <tr>
    <td width="50%" align="center"><b>首页示例</b><br><img src="image/home.png" alt="首页示例"></td>
    <td width="50%" align="center"><b>API Client 中的 HTTP 201 响应</b><br><img src="image/http.png" alt="API Client 中的 HTTP 201 响应"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>SSE 事件与时间戳</b><br><img src="image/sse.png" alt="SSE 事件与时间戳"></td>
    <td width="50%" align="center"><b>WebSocket 双向消息</b><br><img src="image/websocket.png" alt="WebSocket 双向消息"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>脚本示例</b><br><img src="image/script-new.png" alt="脚本示例"></td>
    <td width="50%" align="center"><b>前缀与脚本库</b><br><img src="image/library.png" alt="前缀与脚本库"></td>
  </tr>
  <tr>
    <td width="50%" align="center"><b>请求日志</b><br><img src="image/log.png" alt="请求日志"></td>
    <td width="50%" align="center"><b>WebSocket 消息详情</b><br><img src="image/log-detail.png" alt="WebSocket 消息详情"></td>
  </tr>
</table>

## 🤝 贡献指南

欢迎提交 Issue 和 Pull Request 来改进这个项目。提交前建议先运行 `pnpm test`。

## 📄 许可证

本项目采用 [GNU AGPL v3](LICENSE) 许可证。

## 🔗 相关链接

- [React 文档](https://react.dev/)
- [Vite 文档](https://vite.dev/)
- [Tailwind CSS 文档](https://tailwindcss.com/)
- [Axum 文档](https://docs.rs/axum)
- [SeaORM 文档](https://www.sea-ql.org/SeaORM/)
- [Boa 引擎](https://github.com/boa-dev/boa)

项目名取自角色 [Yaniko Satou](https://chainsmoker-cat.fandom.com/wiki/Yaniko_Satou)。

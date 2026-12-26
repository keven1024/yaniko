<div align="center"><a name="readme-top"></a>

<img src="image/logo.png" alt="Yaniko Logo" width="128" style="border-radius: 12px;" />

# Yaniko

**下一代 httpbin，LLM 中转站调试上游渠道的好搭档。**

Yaniko 是一个自托管的 API 模拟与调试工作台。你可以在 URL 路径中自由组合命令，也可以用 JavaScript 脚本根据请求动态生成响应，模拟基于 HTTP、SSE 和 WebSocket 的协议与异常场景。

调试 LLM 中转站时，你可以让模拟的上游逐字推送回答、延迟几秒再发出首个 token，或直接返回 429，看看中转站如何处理限流。

项目名取自角色 [Yaniko Satou](https://chainsmoker-cat.fandom.com/wiki/Yaniko_Satou)。

项目由 React 19 + Vite 前端与 Rust + Axum 后端组成，默认使用 SQLite 持久化，无需额外的数据库或队列服务即可运行。

[English](README.md) | 中文

</div>

## 🌟 核心特性

### 核心功能

- 🧩 **路径命令构造响应** - 在 URL 路径中组合状态码、响应头、响应体与延迟，无需编写后端代码
- 🗜️ **多种响应压缩** - 支持 gzip、deflate、Brotli 与 Zstandard，并自动写入 `Content-Encoding`
- 🧠 **JavaScript 脚本响应** - 内置 Boa 引擎，脚本可读取请求上下文并动态返回响应；保存后可通过脚本 ID 复用
- 📡 **SSE 与流式响应** - `sse` / `stream` 命令按分片依次推送，SSE 心跳间隔可配置，默认 15 秒
- 🔌 **WebSocket mock** - `/ws/{*path}` 支持路径命令，按延迟逐条回放消息，兼容文本、二进制、ping/pong 与关闭帧
- 🖥️ **现代化工作台** - 基于 React 19 + Tailwind CSS 4 + Base UI 的响应式界面，内置 Monaco 编辑器与 Shiki 高亮

### 协议与数据处理

- 📥 **多类型请求体解析** - 支持 JSON、文本/HTML、表单、multipart、二进制 MIME 嗅探以及 gRPC/protobuf
- 🧾 **请求回显** - 未指定响应体时，自动返回方法、URL、路径、查询参数、请求头、IP 与耗时等 JSON 数据
- 📋 **请求日志** - 记录协议、状态码、结果、耗时、IP、请求/响应头与正文
- 🧷 **日志详情** - 以抽屉形式查看请求与响应分片，支持逐项复制与一键刷新
- 🌐 **gRPC 请求识别** - 自动识别 `application/grpc` 请求并解码消息内容

### 高级特性

- 🔐 **会话隔离** - 通过签名 cookie `yaniko_session` 区分访问者，日志、脚本与前缀按会话隔离
- 🗺️ **IP 地理位置** - 内嵌 GeoLite2-City 数据库，离线解析客户端 IP 的国家、城市与经纬度
- 🗃️ **脚本与前缀管理** - `/script` 与 `/prefix` 提供按会话保存、列表查询能力
- 💾 **持久化与自动建表** - 基于 SeaORM，默认 SQLite，也可切换 PostgreSQL，启动时自动同步表结构
- 🛡️ **稳定性保障** - 请求体大小限制、脚本运行时资源限制、panic 兜底与优雅停机
- 🔎 **日志检索** - 支持按方法、协议、状态码、关键字、IP、时间范围筛选，并可排序与分页

## 📚 文档

- [快速开始](docs/quick-start-zh.md) — 配置与启动
- [使用指南](docs/guides-zh.md) — 路径命令、WebSocket 与 JavaScript 脚本
- [开发指南](docs/development-zh.md) — 项目结构、开发命令与测试
- [性能测试](docs/benchmark-zh.md) — HTTP 与脚本压测方法及结果

## 📸 界面预览

<table>
  <tr>
    <td width="50%" align="center">
      <b>首页</b><br>
      <img src="image/home.png" alt="首页"><br>
      首页入口与功能示例
    </td>
    <td width="50%" align="center">
      <b>HTTP 工作台</b><br>
      <img src="image/http.png" alt="HTTP 工作台"><br>
      在请求地址中组合路径命令，发送后可在右侧查看本次运行列表
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>资源库</b><br>
      <img src="image/library.png" alt="资源库"><br>
      管理当前会话的前缀与脚本
    </td>
    <td width="50%" align="center">
      <b>请求日志</b><br>
      <img src="image/log.png" alt="请求日志"><br>
      按时间、方法、状态码与协议筛选请求记录
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>日志详情</b><br>
      <img src="image/log-detail.png" alt="日志详情"><br>
      以抽屉形式查看请求与响应的头部、正文和交互分片
    </td>
    <td width="50%" align="center">
      <b>创建脚本</b><br>
      <img src="image/script-new.png" alt="创建脚本"><br>
      使用内置示例快速编写 JavaScript 响应脚本
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>编辑与调试脚本</b><br>
      <img src="image/script-edit.png" alt="编辑与调试脚本"><br>
      保存脚本后可继续编辑，并在右侧直接发送请求验证响应
    </td>
    <td width="50%"></td>
  </tr>
</table>

## 📝 开发路线图

### 已完成功能 ✅

- 路径命令构造 HTTP 响应（状态码、响应头、响应体、延迟）
- gzip / deflate / Brotli / Zstandard 响应压缩
- JavaScript 脚本动态响应与脚本 ID 复用
- SSE 与分片流式响应
- WebSocket 路径命令消息回放
- JSON / 表单 / multipart / 二进制 / gRPC 请求体解析
- 请求日志与详情查看（含请求与响应分片）
- 日志筛选、排序、分页与时间范围查询
- 基于签名 cookie 的会话隔离
- 内嵌 GeoLite2 的 IP 地理位置解析

### 规划功能 🚧

- WebSocket 工作台界面
- 脚本编辑器与调试面板
- Docker / Docker Compose 一键部署
- 界面多语言支持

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

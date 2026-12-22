<div align="center"><a name="readme-top"></a>

# Yaniko

Yaniko 是一个自托管的 API mock 与调试工作台。只需在请求路径里组合命令，就能构造 HTTP、SSE 与分片流式响应；也可以借助 WebSocket 路径命令回放消息流。前端提供 HTTP 工作台与请求日志面板，方便边调试边查看结果。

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

## 📸 界面预览

> 截图整理中，欢迎提交 PR 补充。

计划收录：HTTP 工作台、请求构造面板、响应列表、日志列表、日志详情、WebSocket 工作台。

## 🚀 快速开始

### 前置依赖

- [Node.js](https://nodejs.org/)（建议 20 及以上）与 [pnpm](https://pnpm.io/) 12
- Rust stable 工具链与 Cargo（backend 使用 edition 2024）
- [bacon](https://github.com/Canop/bacon)（`pnpm dev:backend` 依赖，可通过 `cargo install bacon` 安装）

本地开发不需要 Redis 或 Docker，默认使用 `backend/data.db` 这个 SQLite 文件。

### 本地运行

```bash
# 1. 准备配置
cp backend/config.example.yaml backend/config.yaml

# 2. 编辑 backend/config.yaml：至少替换 token（32 位以上随机字符串），
#    并确认 url 与实际访问地址一致

# 3. 安装依赖并启动全栈
pnpm install
pnpm dev
```

启动后访问 <http://localhost:5100>，接口服务运行在 `http://localhost:5101`。前端开发服务器会把非静态资源请求代理到后端，并支持 WebSocket。

也可以分别启动：

```bash
pnpm dev:front     # 仅启动前端
pnpm dev:backend   # 仅启动后端（bacon 热重载）
# 未安装 bacon 时：
cd backend && cargo run
```

### 配置项

后端依次读取 `config.yaml`、`.env` 与环境变量（环境变量使用 `_` 作为层级分隔符，例如 `DATABASE_URL` 对应 `database.url`）。

| 字段 | 说明 | 默认值或示例 |
| --- | --- | --- |
| `host` | 监听地址 | `127.0.0.1` |
| `port` | 监听端口 | `5101` |
| `url` | 应用对外 URL，会写入请求回显 | `http://localhost:5101` |
| `max_body_size` | 请求正文大小上限（字节） | `10485760` |
| `token` | 会话 cookie 签名密钥，至少 32 个字符 | 请自行设置 |
| `database.url` | 数据库连接 URL | `sqlite://data.db?mode=rwc` |

### 路径命令速查

命令写在请求 URL 的路径中，格式为 `/命令:参数/命令:参数`，可以自由组合。

| 命令 | 说明 | 示例 |
| --- | --- | --- |
| `c` 或 `code` | HTTP 状态码（200–599） | `c:201` |
| `h` 或 `header` | 响应头名称与值 | `h:content-type:application/json` |
| `b` 或 `body` | 响应正文，可重复添加 | `b:hello` |
| `d` 或 `delay` | 延迟秒数，每个值为 0–120 秒 | `d:0.5` |
| `a` 或 `abort` | 立即或在 0–120 秒后异常中断。默认回显和其他响应如果提前完成，就不会被中断。 | `/d:5/a:3`、`/stream/b:a:b:c/d:1/a:2.5` |
| `e` 或 `encoding` | 响应编码：`gzip`、`deflate`、`br`、`zstd`、`identity` 或 `none` | `e:gzip` |
| `s` 或 `script` | 引用已保存的脚本 | `s:<脚本ID>` |
| `sse` | 以 Server-Sent Events 返回 | `/sse` |
| `ka` 或 `keepalive` | 仅对 SSE 生效。空闲达到指定间隔时发送心跳注释，间隔为 0–120 秒，默认 15 秒，设为 0 关闭。 | `/sse/ka:5/d:12/b:hello`、`/sse/ka:0` |
| `stream` | 以分片流式响应返回 | `/stream` |

例如：

```text
http://localhost:5100/users/c:201/h:content-type:application/json/b:hello/d:0.5
```

该请求会返回 `201` 状态码，设置 `Content-Type`，响应正文为 JSON 字符串 `"hello"`，并延迟约 0.5 秒。

补充说明：

- 普通 HTTP 响应分别从 `b` 和 `d` 中独立随机选择正文和延迟，即使两者数量相同也一样。
- `sse` 和 `stream` 按顺序发送所有分片。延迟值与分片数量相同时，每个分片发送前按顺序使用对应的 `d` 值。数量不同时，每次发送前从提供的 `d` 值中随机选一个。
- `/` 和 `:` 是命令分隔符，参数中需要包含它们时请使用反斜杠转义。
- 不指定 `b` 时，后端返回由请求信息组成的 JSON 数据。

### JavaScript 脚本

使用 `export default` 导出函数。函数接收请求数据，并返回一个包含 `status`、`headers`、`body`、`delay`、`encoding` 等字段的对象。返回的 `body`、`delay`、`status`（200–599）与 `headers` 仅在非空时覆盖路径命令中的设置；`encoding` 始终按脚本返回值生效，未指定时为 `identity`（不压缩）。

```js
export default function (data) {
  return {
    status: 200,
    headers: { "content-type": "application/json" },
    body: [JSON.stringify({ path: data.path, query: data.params })],
  };
}
```

`data` 中包含请求上下文：`method`、`url`、`path`、`params`、`headers`、`ip`、`duration` 以及解析后的 `body`。保存脚本后会得到脚本 ID，随后通过 `s:<脚本ID>` 引用：

```bash
curl -X POST --data-binary @script.js http://localhost:5101/script
# => {"success":true,"data":{"id":"..."}}
```

生成器脚本默认返回 SSE 流。每次 `yield` 发送一个事件。仅当对象恰好包含 `event` 和 `data` 两个字段，且 `event` 是不含回车或换行的字符串时，Yaniko 才使用该事件名并发送 `data` 的值。其他值整体作为数据发送。字符串按原文发送，其他数据按 JSON 编码。

```js
export default function* () {
  yield { event: "message_start", data: { type: "message_start" } };
  yield { event: "delta", data: "hello" };
  yield "[DONE]";
}
```

## 🏗️ 技术架构

### 前端技术栈

- **React 19** - UI 框架，启用 React Compiler
- **Vite** - 开发服务器与构建工具
- **TypeScript** - 完整类型安全
- **Tailwind CSS 4** - 原子化样式
- **Base UI + shadcn 风格组件** - 无障碍的基础组件与 UI 组合
- **TanStack Table** - 日志表格排序与分页
- **SWR** - 数据获取与缓存
- **Zustand** - 轻量状态管理
- **React Hook Form** - 表单状态管理
- **Monaco Editor / Shiki** - 代码编辑与语法高亮

### 后端技术栈

- **Rust 2024** - 高性能、内存安全的服务端语言
- **Axum 0.8** - HTTP 与 WebSocket 框架
- **Tokio** - 异步运行时
- **SeaORM 2** - 异步 ORM，默认 SQLite，可切换 PostgreSQL
- **Boa** - 纯 Rust JavaScript 引擎，用于动态响应脚本
- **tower-http** - 中间件与 panic 兜底
- **maxminddb** - 内嵌 GeoLite2 IP 地理位置解析
- **garde** - 配置与查询参数校验
- **tracing** - 结构化日志

### 构建与工具

- **Node.js** - 前端运行时
- **pnpm** - 包管理与 workspace
- **Lefthook** - Git hooks 管理
- **Prettier / rustfmt** - 代码格式化
- **oxlint / clippy** - 前后端静态检查
- **bacon** - 后端热重载开发

### 存储架构

- **SQLite（默认）** - 请求日志、脚本与前缀数据，启动时自动同步表结构
- **PostgreSQL（可选）** - 通过 SeaORM 切换，适用于更大规模部署
- **内嵌 GeoLite2** - 随二进制打包，离线解析 IP 地理位置

## 📁 项目结构

```text
fakeapi/
├── front/                        # 前端应用 (React 19 + Vite)
│   └── src/
│       ├── pages/                # 概览、HTTP 工作台、日志与开发工具页面
│       ├── components/           # UI 组件、表单字段、命令编辑器与 Monaco 封装
│       ├── hooks/                # 自定义 hooks
│       ├── lib/                  # 高亮与通用工具
│       └── utils/                # URL、命令与格式化工具
├── backend/                      # API 服务 (Rust + Axum)
│   ├── assets/                   # 内嵌 GeoLite2-City 数据库
│   ├── config.example.yaml       # 配置示例
│   └── src/
│       ├── handler/              # HTTP / WebSocket / 脚本 / 前缀 / 日志入口
│       ├── service/              # 命令解析、响应渲染与脚本执行
│       ├── domain/               # 领域模型与转换
│       ├── repo/                 # SeaORM 数据访问
│       ├── schema/               # 数据表结构
│       ├── middleware/           # 会话 cookie、客户端 IP 与日志中间件
│       └── utils/                # 压缩、脚本运行时与数据库等工具
├── pnpm-workspace.yaml           # pnpm workspace 配置
├── lefthook.yml                  # Git hooks（Prettier / rustfmt）
└── package.json                  # 根脚本（dev / test / fmt）
```

## 🔧 开发指南

### 常用命令

```bash
pnpm dev                # 同时启动前端与后端
pnpm dev:front          # 仅启动前端
pnpm dev:backend        # 仅启动后端（bacon）
pnpm test               # 运行后端测试
pnpm fmt                # 通过 Lefthook 格式化暂存文件并重新暂存
pnpm --dir front lint   # 运行 oxlint
```

### 检查与构建

```bash
pnpm --dir front build                  # 前端类型检查与构建
cd backend && cargo clippy --all-targets # 后端静态检查（CI 使用）
cd backend && cargo build --release      # 后端发布构建
```

前端构建产物位于 `front/dist/`，可交由任意静态服务器托管，并把 API 请求反向代理到后端。CI 会在修改前端时运行 oxlint，在修改后端时运行 clippy。

Lefthook 会在提交时格式化暂存的文件：前端使用 Prettier，后端使用 rustfmt。

### HTTP 压测基线（日志写入优化前）

两次压测各计划执行 108,299 次迭代，所有已发出的请求均返回 HTTP 200。同步写入日志时有 7,421 次迭代未能启动，不计入 HTTP 失败率。健康接口完成了全部迭代。两个接口的延迟差异不能单独归因于日志写入。

| 指标 | 健康接口（`/health`） | 同步日志写入 |
| --- | ---: | ---: |
| P95 延迟 | 1.17 ms | 1,250 ms |
| 未启动迭代数（`dropped_iterations`） | 0 | 7,421 |
| HTTP 请求失败率 | 0.00% | 0.00% |
| HTTP 200 检查通过率 | 100.00% | 100.00% |
| 请求总数 | 108,299 | 100,878 |
| 全程平均吞吐量 | 601.65 请求/秒 | 560.42 请求/秒 |
| 平均延迟 | 524.27 µs | 642.32 ms |
| P50 延迟 | 315 µs | 846.18 ms |
| P90 延迟 | 888 µs | 1,180 ms |
| 最大延迟 | 198.59 ms | 1,940 ms |
| 虚拟用户峰值 | 21 | 1,000 |

在仓库根目录运行 `k6 run perf/http.js`。脚本默认请求 `GET http://127.0.0.1:5101/hi`，可通过 `BASE_URL` 和 `ENDPOINT` 覆盖。每次迭代发出一个请求。目标速率从每秒 20 次开始，每隔 30 秒依次升至 100、500、1,000 次，保持 60 秒，再用 30 秒降至 0。表中数据覆盖完整的 3 分钟。

运行 `k6 run -e ENDPOINT=/health perf/http.js` 可复测健康接口。

日志写入优化后请在相同环境下使用相同接口和负载复测，在表中新增「优化后」列，重点对比 P95 延迟和未启动迭代数。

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
- 请求集合、历史重放与环境变量
- Docker / Docker Compose 一键部署
- 界面多语言支持
- 日志导出（HAR / cURL）

## 🤝 贡献指南

欢迎提交 Issue 和 Pull Request 来改进这个项目。提交前建议先运行 `pnpm fmt` 与 `pnpm test`。

## 📄 许可证

本项目采用 [GNU AGPL v3](LICENSE) 许可证。

## 🔗 相关链接

- [React 文档](https://react.dev/)
- [Vite 文档](https://vite.dev/)
- [Tailwind CSS 文档](https://tailwindcss.com/)
- [Axum 文档](https://docs.rs/axum)
- [SeaORM 文档](https://www.sea-ql.org/SeaORM/)
- [Boa 引擎](https://github.com/boa-dev/boa)

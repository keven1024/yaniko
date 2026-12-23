# 开发指南

## 本地启动

准备好 Node.js、pnpm 12、Rust 和 Cargo，按[快速开始](quick-start-zh.md)配置 `backend/config.yaml`。以下命令均在仓库根目录执行。

```bash
cargo install bacon  # 首次安装后端热重载工具
pnpm install
pnpm dev
```

启动后访问 <http://localhost:5100>。前端开发服务器默认将 API 请求转发到 `http://127.0.0.1:5101`。

## pnpm 命令

| 命令 | 用途 |
| --- | --- |
| `pnpm install` | 安装工作区依赖，自动执行 `prepare` 安装 Git 钩子 |
| `pnpm dev` | 同时启动前端和后端 |
| `pnpm dev:front` 或 `pnpm --dir front dev` | 仅启动 Vite 前端开发服务器 |
| `pnpm dev:backend` | 仅启动后端，通过 bacon 监听代码变更并重启服务 |
| `pnpm lint` | 并行检查前端和后端代码 |
| `pnpm lint:front` | 使用 Oxlint 检查前端代码 |
| `pnpm lint:backend` | 使用 Clippy 检查后端所有构建目标，包括测试和示例 |
| `pnpm test` | 运行项目测试，目前仅包含后端测试 |
| `pnpm test:backend` | 在 `backend/` 中执行 `cargo test` |
| `pnpm perf:http` | 运行 [HTTP 压测](benchmark-zh.md)并启用 Web 仪表盘，需先安装 k6 |
| `pnpm run prepare` | 手动安装 Lefthook Git 钩子 |

## 项目结构

```text
.
├── backend/                  # 后端服务（Rust + Axum）
│   ├── assets/               # GeoLite2 IP 地理位置数据库
│   ├── config.example.yaml   # 配置模板
│   ├── config.yaml           # 本地配置，首次运行前从模板复制
│   └── src/
│       ├── main.rs           # 服务入口
│       ├── config.rs         # 配置加载与校验
│       ├── route.rs          # 路由定义
│       ├── handler/          # HTTP、WebSocket 等请求处理
│       ├── middleware/       # 会话、客户端 IP 和请求日志中间件
│       ├── service/          # 命令解析、响应生成和脚本执行
│       ├── repo/             # 数据读写
│       └── schema/           # 数据表定义
├── front/                    # 前端应用（React + Vite）
│   └── src/
│       ├── main.tsx          # 应用入口
│       ├── pages/            # 工作台、日志和资源库等页面
│       ├── components/       # 通用组件
│       └── hooks/            # 自定义 React Hooks
├── docs/                     # 快速开始、使用指南和压测结果
├── perf/                     # HTTP、SSE 和 WebSocket 压测脚本
├── package.json              # 开发、测试和格式化命令
└── pnpm-workspace.yaml       # pnpm 工作区配置
```

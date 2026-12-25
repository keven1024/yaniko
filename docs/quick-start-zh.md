# 快速开始

## 运行 Docker

在当前目录创建 `config.yaml`，将 `token` 替换为 `openssl rand -hex 32` 生成的随机值。对外部署时，将 `url` 改为用户实际访问的地址。

```yaml
url: http://localhost:5100
token: <替换为随机密钥>
database:
  url: sqlite:///app/data/data.db?mode=rwc
```

将配置文件只读挂载到 `/app/config.yaml`，用命名卷持久化 SQLite 数据。

```sh
docker run -d --name yaniko \
  -p 5100:5100 \
  --mount type=bind,src="$(pwd)/config.yaml",dst=/app/config.yaml,readonly \
  -v yaniko-data:/app/data \
  fudaoyuanicu/yaniko:latest
```

容器以 UID 1000 运行，请确保该用户能读取配置文件。启动后访问 [Yaniko](http://localhost:5100)。

## 配置 config.yaml

将 [backend/config.example.yaml](../backend/config.example.yaml) 复制为 `backend/config.yaml`。将 `token` 替换为至少 32 个字符的随机字符串，并将 `url` 设为实际访问地址。

后端依次读取 `config.yaml`、`.env` 与环境变量（环境变量使用 `__` 作为层级分隔符，例如 `DATABASE__URL` 对应 `database.url`）。

字段名转为大写并保留单下划线。例如 `MAX_BODY_SIZE`、`IP__TRUSTED_SOURCES` 和 `IP__CLIENT_HEADERS`。列表值用空格分隔。

| 字段 | 说明 | 默认值或示例 |
| --- | --- | --- |
| `host` | 监听地址 | `127.0.0.1` |
| `port` | 监听端口 | `5101` |
| `url` | 应用对外 URL，会写入请求回显 | `http://localhost:5101` |
| `max_body_size` | 请求正文大小上限（字节） | `10485760` |
| `ip.trusted_sources` | 可信代理网段列表，空列表关闭代理信任 | `172.17.0.0/24` 和 Cloudflare 网段 |
| `ip.client_headers` | 按优先级读取的客户端 IP 请求头 | `CF-Connecting-IP` |
| `token` | 会话 cookie 签名密钥，至少 32 个字符 | 请自行设置 |
| `database.url` | 数据库连接 URL | `sqlite://data.db?mode=rwc` |
| `log.expiration` | 请求日志保留时间（秒） | `259200`（3 天） |
| `prefix.expiration` | 前缀有效期（秒） | `604800`（7 天） |
| `prefix.max` | 每个会话最多可保留的未过期前缀数 | `5` |
| `script.expiration` | 脚本有效期（秒） | `2592000`（30 天） |
| `script.max` | 每个会话最多可保留的未过期脚本数 | `20` |
| `script.examples` | 实例自定义脚本示例，每项包含非空的 `name` 和 `source` | `[]` |

新建脚本页面内置 HTTP、SSE 和多个 AI 接口的[脚本示例](../front/src/pages/script/examples)。自定义示例按配置顺序追加在内置示例之后，同名示例会同时显示。**`GET /system/config` 会公开返回示例名称和完整源码，请勿填写密钥或其他敏感信息。**

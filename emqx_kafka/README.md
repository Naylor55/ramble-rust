# emqx-kafka

MQTT → Kafka 数据同步服务。监听 EMQX Broker 指定主题，将消息格式化后推送到 Kafka。

## 架构

```
EMQX Broker                     Kafka Broker
(MQTT 8083)                     (9092)
     │                              ▲
     │  subscribe                   │ produce
     ▼                              │
┌──────────────────────────────┐
│       emqx-kafka             │
│  ┌─────────┐    ┌─────────┐ │
│  │  MQTT   │───▶│ format  │──┤
│  │ Client  │    │ & send  │  │
│  └─────────┘    └─────────┘ │
└──────────────────────────────┘
```

## 技术栈

| 组件 | 库 | 说明 |
|------|------|------|
| MQTT | rumqttc 0.24 | 纯 Rust 实现，无 C 依赖，跨平台友好 |
| Kafka | rskafka 0.6 | 纯 Rust 实现，支持 SASL/PLAIN，无需 cmake/编译器 |
| 异步运行时 | tokio 1 | 标准异步运行时 |
| 配置 | config 0.14 + dotenvy 0.15 | TOML 配置 + .env 环境变量覆盖 |
| 序列化 | serde + serde_json | 标准序列化方案 |
| 日志 | tracing + tracing-subscriber | 结构化日志，支持 RUST_LOG 过滤 |

## 环境要求

- **Rust**: 1.70+ (edition 2021)

所有依赖均为纯 Rust 实现，无需 cmake、C/C++ 编译器或 OpenSSL。可直接在以下平台交叉编译：

- CentOS 7.6 (x86_64)
- 麒麟 V10 (ARM/aarch64)
- Windows 11 (x86_64)

## 配置文件

### config.toml — 非敏感配置

```toml
[mqtt]
host = "192.168.1.82"
port = 8083
username = "${MQTT_USERNAME}"
password = "${MQTT_PASSWORD}"
client_id = "emqx-kafka-sync"
subscribe_topic = "thing/product/+/osd"
keep_alive_secs = 30

[kafka]
host = "127.0.0.1"
port = 9092
username = "${KAFKA_USERNAME}"
password = "${KAFKA_PASSWORD}"
topic = "device-data"
sasl_mechanism = "PLAIN"
```

敏感字段 (`username`、`password`) 通过 `${ENV_VAR}` 引用环境变量，不写入此文件。

### .env — 敏感凭据 (已被 .gitignore 排除)

```env
MQTT_USERNAME=emqx
MQTT_PASSWORD=your_password
KAFKA_USERNAME=admin
KAFKA_PASSWORD=your_password
```

项目根目录提供了 `.env.example` 模板，复制后填入实际密码即可：

```bash
cp .env.example .env
```

## 构建

```bash
# Debug 构建
cargo build

# Release 构建（推荐部署使用）
cargo build --release
```

编译产物位于 `target/debug/emqx-kafka` 或 `target/release/emqx-kafka`。

Release 构建启用了 LTO 和 strip，二进制体积更小、运行更快。

## 运行

```bash
# 确保 config.toml 和 .env 在运行目录下
./target/release/emqx-kafka

# 调整日志级别 (trace/debug/info/warn/error)
RUST_LOG=debug ./target/release/emqx-kafka
```

Windows 下设置环境变量：

```cmd
set RUST_LOG=info
target\release\emqx-kafka.exe
```

## 输出消息格式

每条推送到 Kafka 的消息为标准 JSON 字符串，包含 11 个字段：

```json
{
    "sn": "",
    "deviceSn": "",
    "timestamp": 1751731200,
    "time": "2026-07-06T12:00:00",
    "longitude": 116.403874,
    "latitude": 39.914885,
    "height": 0.0,
    "elevation": 0.0,
    "head": 0.0,
    "roll": 0.0,
    "pitch": 0.0
}
```

- `sn` / `deviceSn`：来自原始 MQTT 消息
- `timestamp`：Unix 时间戳（秒），由本服务在收到消息时生成
- `time`：ISO 8601 格式可读时间
- 其余字段：来自原始 MQTT 消息的 GPS / 姿态数据

## 跨平台部署说明

由于所有依赖均为纯 Rust 实现，跨平台编译非常简单，无需安装任何系统级 C 工具链。

### CentOS 7.6

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 编译
cargo build --release

# 部署
scp target/release/emqx-kafka user@server:/opt/emqx-kafka/
```

### 麒麟 V10 (ARM/aarch64)

```bash
# 安装 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 编译（无需 cmake、gcc）
cargo build --release
```

### Windows 11

```cmd
cargo build --release
```

无需安装 Visual Studio Build Tools（纯 Rust 依赖不需要 C++ 编译器）。

## 项目结构

```
emqx_kafka/
├── Cargo.toml          # 依赖声明
├── config.toml         # 非敏感配置（连接地址、主题等）
├── .env                # 敏感凭据（gitignore 排除）
├── .env.example        # .env 模板
├── .gitignore
├── README.md
└── src/
    ├── main.rs         # 入口：MQTT 订阅 → 格式化 → Kafka 推送
    ├── config.rs       # 配置加载（config.toml + .env 环境变量）
    └── format.rs       # 消息格式化（原始 JSON → 标准 11 字段）
```

## 连接信息

### EMQX

| 参数 | 值 |
|------|------|
| Host | 配置在 config.toml `[mqtt].host` |
| Port | 配置在 config.toml `[mqtt].port` |
| Username | 配置在 .env `MQTT_USERNAME` |
| Password | 配置在 .env `MQTT_PASSWORD` |
| Subscribe Topic | 配置在 config.toml `[mqtt].subscribe_topic` |

### Kafka

| 参数 | 值 |
|------|------|
| Host | 配置在 config.toml `[kafka].host` |
| Port | 配置在 config.toml `[kafka].port` |
| Username | 配置在 .env `KAFKA_USERNAME` |
| Password | 配置在 .env `KAFKA_PASSWORD` |
| SASL Mechanism | 配置在 config.toml `[kafka].sasl_mechanism` |
| Target Topic | 配置在 config.toml `[kafka].topic` |

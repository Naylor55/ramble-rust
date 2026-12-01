# ramble-rust

Rust 随笔工程：存放个人练习 / 实践中产出的独立 Rust 项目。每个子项目自包含，拥有独立的 `Cargo.toml`、配置与说明文档。

## 目录结构

```
ramble-rust/
└── emqx_kafka/          # MQTT → Kafka 数据同步服务
    ├── Cargo.toml
    ├── config.toml
    ├── .env.example
    ├── README.md
    └── src/
        ├── main.rs      # 入口：MQTT 订阅 → 格式化 → Kafka 推送
        ├── config.rs    # 配置加载（config.toml + .env 环境变量）
        └── format.rs    # 消息格式化（原始 JSON → 标准 11 字段）
```

## 子项目

| 项目 | 说明 |
|------|------|
| [emqx_kafka](emqx_kafka/README.md) | MQTT → Kafka 数据同步服务。监听 EMQX Broker 指定主题，将消息格式化后推送到 Kafka。纯 Rust 实现（rumqttc + rskafka），无 C 依赖，跨平台友好。 |

## 环境要求

- **Rust**: 1.70+（edition 2021）

所有子项目依赖均为纯 Rust 实现，无需 cmake、C/C++ 编译器或 OpenSSL，可在 CentOS / 麒麟 V10 (ARM) / Windows 等平台直接编译部署。

## 快速开始

以 `emqx_kafka` 为例：

```bash
cd emqx_kafka
cp .env.example .env   # 填入实际凭据
cargo build --release
./target/release/emqx-kafka
```

详细配置与部署说明见各子项目的 `README.md`。

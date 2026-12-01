# ramble-rust

个人练习 / 实践项目集合（ramble 系列）的总览索引，涵盖 **Rust、C、Java/Spring、Vue 前端、无人机、GIS、音视频**等方向。每个项目自包含、独立构建，并配有专属 README。

> 下方链接为相对路径，指向同级的 `ramble-*` 仓库。

## Ramble 系列子项目一览

| 项目 | 说明 |
|------|------|
| [ramble-3d](../ramble-3d/README.md) | **Terra3D**：无人机倾斜摄影 → 三维重建 → Web 可视化一站式平台（Python/FastAPI + Vue3 + CesiumJS + WebODM + obj2tiles + Docker） |
| [ramble-c](../ramble-c/README.md) | **漫谈 C 语言**：FFmpeg 音视频基础调用示例（读文件、拉流、解析 SEI） |
| [ramble-display](../ramble-display/README.md) | **iPad 无线扩展屏**：把局域网浏览器变成 Windows 笔记本扩展显示器（WebRTC H.264，Python） |
| [ramble-rust](README.md) | **Rust 随笔**：MQTT → Kafka 数据同步服务（emqx_kafka，纯 Rust 无 C 依赖） |
| [ramble-sikong-cloud-link](../ramble-sikong-cloud-link/README.md) | **大疆司空 2 云端互联对接**：设备直传 / 遥测 MQTT / 直播 RTMP / 航线 / 任务 / WebHook |
| [ramble-sport](../ramble-sport/README.md) | **RambleSport**：运动相关练习项目（README 待完善） |
| [ramble-spring-boot](../ramble-spring-boot/README.md) | **SpringBoot 漫谈**：技术点实践 / 备忘 / 教学 / CodeSnippet |
| [ramble-spring-cloud](../ramble-spring-cloud/README.md) | **Spring Cloud 练习**：27 个独立模块（网关 / Nacos / Kafka / Seata / Sleuth / OAuth2 / MyBatis-Plus 等） |
| [ramble-spring-cloud-alibaba](../ramble-spring-cloud-alibaba/README.md) | **Spring Cloud Alibaba 练习**：Nacos / OpenFeign / Sentinel / Seata / Spring Authorization Server |
| [ramble-uav](../ramble-uav/README.md) | **无人机集成**：通用模型 / 事件集成应用 / 静安平台接入 Starter / 遥测解析 |
| [ramble-vue](../ramble-vue/README.md) | **漫步 Vue**：电子围栏 / GIS / 3D 倾斜摄影 / 流媒体 / 音乐播放器等前端可视化 |
| [ramble-zxing](../ramble-zxing/README.md) | **ZXing 二维码生成**：AES + RSA 加密身份数据后出码（Spring Boot 2.5.4） |

## 本仓库：ramble-rust

Rust 随笔工程，存放个人练习 / 实践中产出的独立 Rust 项目，当前仅含 `emqx_kafka`。

### 目录结构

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

### 子项目

| 项目 | 说明 |
|------|------|
| [emqx_kafka](emqx_kafka/README.md) | MQTT → Kafka 数据同步服务：监听 EMQX Broker 指定主题，将消息格式化后推送到 Kafka。纯 Rust 实现（rumqttc + rskafka），无 C 依赖，跨平台友好。 |

### 环境要求

- **Rust**：1.70+（edition 2021）

依赖均为纯 Rust 实现，无需 cmake、C/C++ 编译器或 OpenSSL，可在 CentOS / 麒麟 V10 (ARM) / Windows 等平台直接编译部署。

### 快速开始

以 `emqx_kafka` 为例：

```bash
cd emqx_kafka
cp .env.example .env   # 填入实际凭据
cargo build --release
./target/release/emqx-kafka
```

详细配置与部署说明见各子项目的 `README.md`。

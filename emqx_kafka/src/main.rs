mod config;
mod format;

use anyhow::{Context, Result};
use chrono::Utc;
use rskafka::client::partition::{Compression, UnknownTopicHandling};
use rskafka::client::{ClientBuilder, Credentials, SaslConfig};
use rskafka::record::Record;
use rumqttc::{AsyncClient, Event, EventLoop, MqttOptions, QoS};
use std::collections::BTreeMap;
use std::time::Duration;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // ---------- 日志初始化 ----------
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    // ---------- 加载配置 ----------
    let cfg = config::load_config().context("加载配置失败，请检查 config.toml 和 .env")?;
    info!("配置加载完成");

    // ---------- Kafka Client (rskafka, 纯 Rust) ----------
    let broker_addr = format!("{}:{}", cfg.kafka.host, cfg.kafka.port);

    let mut builder = ClientBuilder::new(vec![broker_addr.clone()]);

    // 如果有 SASL 凭据则启用认证
    if !cfg.kafka.username.is_empty() && !cfg.kafka.password.is_empty() {
        let creds = Credentials::new(
            cfg.kafka.username.clone(),
            cfg.kafka.password.clone(),
        );
        let sasl = match cfg.kafka.sasl_mechanism.to_uppercase().as_str() {
            "SCRAM-SHA-256" => SaslConfig::ScramSha256(creds),
            "SCRAM-SHA-512" => SaslConfig::ScramSha512(creds),
            _ => SaslConfig::Plain(creds),
        };
        builder = builder.sasl_config(sasl);
    }

    let kafka_client = builder.build().await.context("连接 Kafka Broker 失败")?;
    info!("Kafka Client 已就绪 → {}", broker_addr);

    let partition_client = kafka_client
        .partition_client(&cfg.kafka.topic, 0, UnknownTopicHandling::Retry)
        .await
        .context("获取 Kafka PartitionClient 失败")?;
    info!("Kafka PartitionClient 已创建 → topic={}, partition=0", cfg.kafka.topic);

    // ---------- MQTT Client ----------
    let mut mqtt_opts = MqttOptions::new(&cfg.mqtt.client_id, &cfg.mqtt.host, cfg.mqtt.port);
    mqtt_opts.set_credentials(&cfg.mqtt.username, &cfg.mqtt.password);
    mqtt_opts.set_keep_alive(Duration::from_secs(cfg.mqtt.keep_alive_secs));

    let (client, mut eventloop) = AsyncClient::new(mqtt_opts, 10);
    client
        .subscribe(&cfg.mqtt.subscribe_topic, QoS::AtLeastOnce)
        .await?;
    info!(
        "MQTT 已连接 → {}:{}, 订阅主题: {}",
        cfg.mqtt.host, cfg.mqtt.port, cfg.mqtt.subscribe_topic
    );

    // ---------- 主事件循环 ----------
    info!("数据同步服务已启动，等待消息...");
    loop {
        match process_events(&mut eventloop, &partition_client).await {
            Ok(_) => {}
            Err(e) => {
                error!("事件循环出错: {:#}", e);
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

/// 处理 MQTT 事件并将消息转发到 Kafka
async fn process_events(
    eventloop: &mut EventLoop,
    partition_client: &rskafka::client::partition::PartitionClient,
) -> Result<()> {
    loop {
        let event = eventloop.poll().await;
        match event {
            Ok(Event::Incoming(rumqttc::Packet::Publish(msg))) => {
                info!("收到 MQTT 消息 [{}]", msg.topic);

                match format::format_payload(&msg.payload) {
                    Ok(json_str) => {
                        let record = Record {
                            key: Some(msg.topic.as_bytes().to_vec()),
                            value: Some(json_str.as_bytes().to_vec()),
                            headers: BTreeMap::new(),
                            timestamp: Utc::now(),
                        };

                        match partition_client
                            .produce(vec![record], Compression::NoCompression)
                            .await
                        {
                            Ok(offsets) => {
                                info!(
                                    "→ Kafka 推送成功 (offsets={:?}): {}",
                                    offsets,
                                    truncate(&json_str, 120)
                                );
                            }
                            Err(e) => {
                                error!("→ Kafka 推送失败: {:#}", e);
                            }
                        }
                    }
                    Err(e) => {
                        warn!("消息格式化失败 [{}]: {:#}", msg.topic, e);
                    }
                }
            }
            Ok(_) => {} // 忽略非 Publish 事件
            Err(e) => {
                warn!("MQTT 连接异常: {:?}", e);
                return Err(e.into());
            }
        }
    }
}

/// 截断字符串用于日志输出
fn truncate(s: &str, max_len: usize) -> &str {
    if s.len() <= max_len {
        s
    } else {
        &s[..max_len]
    }
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub mqtt: MqttConfig,
    pub kafka: KafkaConfig,
}

#[derive(Debug, Deserialize)]
pub struct MqttConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub client_id: String,
    pub subscribe_topic: String,
    #[serde(default = "default_keep_alive")]
    pub keep_alive_secs: u64,
}

#[derive(Debug, Deserialize)]
pub struct KafkaConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub topic: String,
    #[serde(default = "default_sasl_mechanism")]
    pub sasl_mechanism: String,
}

fn default_keep_alive() -> u64 {
    30
}

fn default_sasl_mechanism() -> String {
    "PLAIN".to_string()
}

/// 加载配置：先读 config.toml，再用环境变量（.env）覆盖敏感字段
pub fn load_config() -> anyhow::Result<AppConfig> {
    // 加载 .env 文件（如果存在）
    dotenvy::dotenv().ok();

    let cfg = config::Config::builder()
        .add_source(config::File::with_name("config.toml"))
        .add_source(config::Environment::default().separator("__"))
        .build()?;

    let app_config: AppConfig = cfg.try_deserialize()?;
    Ok(app_config)
}

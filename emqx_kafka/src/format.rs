use serde::{Deserialize, Serialize};

/// MQTT 原始消息（宽松解析，缺失字段取默认值）
#[derive(Debug, Deserialize)]
pub struct RawMessage {
    #[serde(default)]
    pub sn: String,
    #[serde(rename = "deviceSn", default)]
    pub device_sn: String,
    #[serde(default)]
    pub longitude: f64,
    #[serde(default)]
    pub latitude: f64,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub elevation: f64,
    #[serde(default)]
    pub head: f64,
    #[serde(default)]
    pub roll: f64,
    #[serde(default)]
    pub pitch: f64,
}

/// 格式化后的标准输出结构
#[derive(Debug, Serialize)]
pub struct FormattedMessage {
    pub sn: String,
    #[serde(rename = "deviceSn")]
    pub device_sn: String,
    pub timestamp: i64,
    pub time: String,
    pub longitude: f64,
    pub latitude: f64,
    pub height: f64,
    pub elevation: f64,
    pub head: f64,
    pub roll: f64,
    pub pitch: f64,
}

/// 将 MQTT payload 字节数组解析并格式化为标准 JSON 字符串
pub fn format_payload(payload: &[u8]) -> anyhow::Result<String> {
    let raw: RawMessage = serde_json::from_slice(payload)?;

    let now = chrono::Local::now();
    let formatted = FormattedMessage {
        sn: raw.sn,
        device_sn: raw.device_sn,
        timestamp: now.timestamp(),
        time: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
        longitude: raw.longitude,
        latitude: raw.latitude,
        height: raw.height,
        elevation: raw.elevation,
        head: raw.head,
        roll: raw.roll,
        pitch: raw.pitch,
    };

    Ok(serde_json::to_string(&formatted)?)
}

use serde::{Deserialize, Serialize};

/// 歌曲信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: String,
    pub name: String,
    pub singer: String,
    pub album_name: String,
    pub duration: u64,   // 秒
    pub pic_url: String,
}

/// 搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub songs: Vec<Song>,
    pub total: u32,
}

/// 播放URL解析请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveRequest {
    pub song_id: String,
    pub song_name: String,
    pub singer: String,
    pub platform: String,  // wy, tx, kw, kg, mg
    pub quality: String,   // 128k, 320k, flac
}

/// 播放URL解析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveResult {
    pub url: String,
    pub platform: String,
    pub quality: String,
}

/// 音源平台信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceInfo {
    pub id: String,
    pub name: String,
    pub actions: Vec<String>,
    pub qualities: Vec<String>,
}

/// 搜索请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    pub keyword: String,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub offset: u32,
}

fn default_limit() -> u32 {
    20
}

use anyhow::{Context, Result};
use std::collections::HashMap;

use crate::http_client::HttpClient;
use crate::models::Song;

/// 网易云音乐搜索服务
pub struct SearchService {
    client: HttpClient,
}

impl SearchService {
    pub fn new(client: HttpClient) -> Self {
        Self { client }
    }

    /// 通过网易云 API 搜索歌曲
    pub async fn search_netease(
        &self,
        keyword: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Song>> {
        let url = format!(
            "https://music.163.com/api/search/get?s={}&type=1&limit={}&offset={}",
            urlencoding(keyword),
            limit,
            offset,
        );

        let mut headers = HashMap::new();
        headers.insert("Referer".into(), "https://music.163.com".into());
        headers.insert("Cookie".into(), "appver=2.0.2".into());

        let resp: serde_json::Value = self
            .client
            .get_json(&url, Some(headers))
            .await
            .context("NetEase search request failed")?;

        let code = resp["code"].as_i64().unwrap_or(-1);
        if code != 200 {
            anyhow::bail!("NetEase search failed with code: {}", code);
        }

        let songs: Vec<Song> = resp["result"]["songs"]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|s| {
                let id = s["id"].as_i64().map(|v| v.to_string()).unwrap_or_default();
                let name = s["name"].as_str().unwrap_or("未知").to_string();
                let singer = s["artists"]
                    .as_array()
                    .map(|artists| {
                        artists
                            .iter()
                            .map(|a| a["name"].as_str().unwrap_or("未知"))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    })
                    .unwrap_or_else(|| "未知".into());
                let album_name = s["album"]["name"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                let duration = (s["duration"].as_u64().unwrap_or(0) / 1000) as u64;
                let pic_url = s["album"]["picUrl"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();

                Song {
                    id,
                    name,
                    singer,
                    album_name,
                    duration,
                    pic_url,
                }
            })
            .collect();

        Ok(songs)
    }
}

/// 简单的 URL 编码（只编码中文字符和特殊字符）
fn urlencoding(s: &str) -> String {
    let mut result = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                result.push(byte as char);
            }
            _ => {
                result.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    result
}

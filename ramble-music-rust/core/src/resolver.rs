use anyhow::{Context, Result};
use std::collections::HashMap;

use crate::http_client::HttpClient;
use crate::models::ResolveRequest;

/// 播放 URL 解析服务
///
/// 多源 fallback 链：xinghai → xinghai_backup → huibq
pub struct ResolverService {
    client: HttpClient,
}

const XINGHAI_MAIN_API: &str = "https://music-api.gdstudio.xyz/api.php?use_xbridge3=true&loader_name=forest&need_sec_link=1&sec_link_scene=im&theme=light";
const XINGHAI_BACKUP_API: &str = "https://music-dl.sayqz.com/api/";
const HUIBQ_API: &str = "https://api.huibq.com/music/url";

impl ResolverService {
    pub fn new(client: HttpClient) -> Self {
        Self { client }
    }

    /// 解析播放 URL（走多源 fallback 链）
    pub async fn resolve(&self, req: &ResolveRequest) -> Result<String> {
        let mut errors: Vec<String> = Vec::new();

        // 1. 星海主 API
        match self.resolve_via_xinghai(req, XINGHAI_MAIN_API).await {
            Ok(url) => return Ok(url),
            Err(e) => errors.push(format!("xinghai: {}", e)),
        }

        // 2. 星海备用 API
        match self.resolve_via_xinghai(req, XINGHAI_BACKUP_API).await {
            Ok(url) => return Ok(url),
            Err(e) => errors.push(format!("xinghai_backup: {}", e)),
        }

        // 3. 灰白青 API
        match self.resolve_via_huibq(req).await {
            Ok(url) => return Ok(url),
            Err(e) => errors.push(format!("huibq: {}", e)),
        }

        anyhow::bail!(
            "所有解析源均失败 (song={}, platform={}, quality={}):\n  {}",
            req.song_name,
            req.platform,
            req.quality,
            errors.join("\n  ")
        )
    }

    fn platform_to_source(platform: &str) -> &str {
        match platform {
            "wy" => "netease",
            "tx" => "tencent",
            "kw" => "kuwo",
            "kg" => "kugou",
            "mg" => "migu",
            _ => "netease",
        }
    }

    fn platform_to_backup_source(platform: &str) -> Option<&str> {
        match platform {
            "wy" => Some("netease"),
            "tx" => Some("qq"),
            "kw" => Some("kuwo"),
            _ => None,
        }
    }

    fn quality_to_xinghai_br(quality: &str) -> &str {
        match quality {
            "128k" => "128",
            "192k" => "192",
            "320k" => "320",
            "flac" => "740",
            "flac24bit" => "999",
            _ => "128",
        }
    }

    fn quality_to_br(quality: &str) -> &str {
        match quality {
            "128k" => "128000",
            "192k" => "192000",
            "320k" => "320000",
            "flac" => "flac",
            "flac24bit" => "flac24bit",
            _ => "128000",
        }
    }

    async fn resolve_via_xinghai(&self, req: &ResolveRequest, api_base: &str) -> Result<String> {
        let url = if api_base.contains("api.php") {
            format!(
                "{}&types=url&source={}&id={}&br={}",
                api_base,
                Self::platform_to_source(&req.platform),
                req.song_id,
                Self::quality_to_xinghai_br(&req.quality)
            )
        } else {
            let source = Self::platform_to_backup_source(&req.platform)
                .ok_or_else(|| anyhow::anyhow!("星海备用API不支持该平台: {}", req.platform))?;
            format!(
                "{}?source={}&id={}&type=url&br={}",
                api_base,
                source,
                req.song_id,
                Self::quality_to_xinghai_br(&req.quality)
            )
        };

        log::info!("[xinghai] GET {}", url);
        let text = self
            .client
            .get_text(&url, None)
            .await
            .with_context(|| format!("请求失败: {}", url))?;

        let audio_url = if let Ok(resp) = serde_json::from_str::<serde_json::Value>(&text) {
            resp["url"]
                .as_str()
                .or_else(|| resp["data"]["url"].as_str())
                .map(|s| s.to_string())
        } else {
            None
        };

        let audio_url = match audio_url {
            Some(u) if !u.is_empty() => u,
            _ => {
                let trimmed = text.trim();
                if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                    trimmed.to_string()
                } else {
                    anyhow::bail!("服务端返回未知格式: {}", text)
                }
            }
        };

        log::info!("[xinghai] 解析成功: {}...", &audio_url[..audio_url.len().min(80)]);
        Ok(audio_url)
    }

    async fn resolve_via_huibq(&self, req: &ResolveRequest) -> Result<String> {
        let body = serde_json::json!({
            "id": req.song_id,
            "type": req.platform,
            "br": Self::quality_to_br(&req.quality),
        });

        log::info!("[huibq] POST {} body={}", HUIBQ_API, body);

        let mut headers = HashMap::new();
        headers.insert("Content-Type".into(), "application/json".into());
        headers.insert("X-Request-Key".into(), "huibq_music_2024".into());

        let resp: serde_json::Value = self
            .client
            .post_json(HUIBQ_API, &body, Some(headers))
            .await
            .context("huibq 请求失败")?;

        let code = resp["code"].as_i64().unwrap_or(-1);
        if code != 200 {
            let msg = resp["msg"].as_str().unwrap_or("");
            anyhow::bail!("huibq 返回 code={} msg={}", code, msg);
        }

        let audio_url = resp["data"]["url"]
            .as_str()
            .context("huibq 响应中无URL")?
            .to_string();

        if audio_url.is_empty() {
            anyhow::bail!("huibq 返回空URL");
        }

        log::info!("[huibq] 解析成功: {}...", &audio_url[..audio_url.len().min(80)]);
        Ok(audio_url)
    }

    pub fn get_qualities(platform: &str) -> Vec<String> {
        match platform {
            "wy" => vec!["128k", "320k", "flac", "flac24bit"],
            "tx" => vec!["128k", "320k", "flac", "hires", "atmos", "master"],
            _ => vec!["128k", "320k", "flac"],
        }
        .into_iter()
        .map(String::from)
        .collect()
    }
}

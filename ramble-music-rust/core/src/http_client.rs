use anyhow::{Context, Result};
use reqwest::Client;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::time::Duration;

/// HTTP 客户端封装
#[derive(Clone)]
pub struct HttpClient {
    client: Client,
}

impl HttpClient {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36")
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client })
    }

    /// GET 请求，返回 JSON
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        url: &str,
        headers: Option<HashMap<String, String>>,
    ) -> Result<T> {
        let mut req = self.client.get(url);

        if let Some(h) = headers {
            for (k, v) in h {
                req = req.header(&k, &v);
            }
        }

        let resp = req.send().await.context("GET request failed")?;
        let body = resp.text().await.context("Failed to read response body")?;
        serde_json::from_str(&body).with_context(|| format!("Failed to parse JSON: {}", &body[..body.len().min(200)]))
    }

    /// GET 请求，返回文本
    pub async fn get_text(
        &self,
        url: &str,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String> {
        let mut req = self.client.get(url);

        if let Some(h) = headers {
            for (k, v) in h {
                req = req.header(&k, &v);
            }
        }

        let resp = req.send().await.context("GET request failed")?;
        resp.text().await.context("Failed to read response body")
    }

    /// POST 请求，返回 JSON
    pub async fn post_json<T: DeserializeOwned>(
        &self,
        url: &str,
        body: &serde_json::Value,
        headers: Option<HashMap<String, String>>,
    ) -> Result<T> {
        let mut req = self.client.post(url).json(body);

        if let Some(h) = headers {
            for (k, v) in h {
                req = req.header(&k, &v);
            }
        }

        let resp = req.send().await.context("POST request failed")?;
        let text = resp.text().await.context("Failed to read response body")?;
        serde_json::from_str(&text).with_context(|| format!("Failed to parse JSON: {}", &text[..text.len().min(200)]))
    }

    /// POST 请求，返回文本
    pub async fn post_text(
        &self,
        url: &str,
        body: &serde_json::Value,
        headers: Option<HashMap<String, String>>,
    ) -> Result<String> {
        let mut req = self.client.post(url).json(body);

        if let Some(h) = headers {
            for (k, v) in h {
                req = req.header(&k, &v);
            }
        }

        let resp = req.send().await.context("POST request failed")?;
        resp.text().await.context("Failed to read response body")
    }

    /// GET 请求，仅验证响应状态
    pub async fn head_check(&self, url: &str) -> Result<bool> {
        let resp = self
            .client
            .get(url)
            .timeout(Duration::from_secs(8))
            .send()
            .await
            .context("HEAD check failed")?;

        Ok(resp.status().is_success())
    }
}

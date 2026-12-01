//! 聆Music 核心 crate
//!
//! 平台无关的音乐搜索 & 播放 URL 解析逻辑。
//! Desktop (Tauri) 和 Mobile 共用同一套代码。

pub mod models;
mod http_client;
mod search;
pub mod resolver;

pub use http_client::HttpClient;
pub use search::SearchService;
pub use resolver::ResolverService;

use anyhow::Result;

/// 应用服务容器
///
/// 持有所有业务服务的实例，通过 Tauri State 或任意 DI 框架注入。
pub struct AppServices {
    pub search: SearchService,
    pub resolver: ResolverService,
}

impl AppServices {
    pub fn new() -> Result<Self> {
        let client = HttpClient::new()?;
        let search = SearchService::new(client.clone());
        let resolver = ResolverService::new(client);

        Ok(Self { search, resolver })
    }
}

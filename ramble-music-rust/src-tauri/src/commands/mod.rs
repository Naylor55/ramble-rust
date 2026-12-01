use tauri::State;
use ling_music_core::models::{SearchRequest, SearchResult, ResolveRequest, ResolveResult};
use ling_music_core::resolver::ResolverService;
use ling_music_core::AppServices;

/// 搜索歌曲
#[tauri::command]
pub async fn search_songs(
    services: State<'_, AppServices>,
    request: SearchRequest,
) -> Result<SearchResult, String> {
    let songs = services
        .search
        .search_netease(&request.keyword, request.limit, request.offset)
        .await
        .map_err(|e| format!("搜索失败: {}", e))?;

    let total = songs.len() as u32;

    Ok(SearchResult { songs, total })
}

/// 获取播放 URL
#[tauri::command]
pub async fn get_play_url(
    services: State<'_, AppServices>,
    request: ResolveRequest,
) -> Result<ResolveResult, String> {
    let url = services
        .resolver
        .resolve(&request)
        .await
        .map_err(|e| format!("解析失败: {}", e))?;

    Ok(ResolveResult {
        url,
        platform: request.platform.clone(),
        quality: request.quality.clone(),
    })
}

/// 获取指定平台支持的音质列表
#[tauri::command]
pub fn get_quality_list(platform: String) -> Vec<String> {
    ResolverService::get_qualities(&platform)
}

/// 获取支持的平台列表
#[tauri::command]
pub fn get_platforms() -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({ "id": "wy", "name": "网易云", "icon": "wy" }),
        serde_json::json!({ "id": "tx", "name": "QQ音乐", "icon": "tx" }),
        serde_json::json!({ "id": "kw", "name": "酷我", "icon": "kw" }),
        serde_json::json!({ "id": "kg", "name": "酷狗", "icon": "kg" }),
        serde_json::json!({ "id": "mg", "name": "咪咕", "icon": "mg" }),
    ]
}

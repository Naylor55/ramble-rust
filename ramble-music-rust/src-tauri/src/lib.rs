pub mod commands;

use ling_music_core::AppServices;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    let services = AppServices::new().expect("Failed to initialize app services");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(services)
        .invoke_handler(tauri::generate_handler![
            commands::search_songs,
            commands::get_play_url,
            commands::get_quality_list,
            commands::get_platforms,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

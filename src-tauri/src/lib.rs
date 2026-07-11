// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// 1. 同时导入 Target 和 TargetKind
use tauri_plugin_log::{Target, TargetKind};
mod commands;
mod dns_resolver;
use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                // 2. 使用 Target::new() 包装 TargetKind::Stdout
                .targets([
                    Target::new(TargetKind::Stdout), // 输出到终端
                ])
                .level(tauri_plugin_log::log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            stream_numbers,
            start_long_task,
            resolve_domain_name,
            receive_image_form_rover,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

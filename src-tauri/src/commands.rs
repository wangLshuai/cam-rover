use std::time::Duration;

use crate::dns_resolver;
use tauri::{ipc::Channel, AppHandle, Emitter};

#[tauri::command]
pub fn greet(name: &str) -> String {
    let mut s: String = "Hello,world".to_string();
    s = s + "world";
    println!("{}", s);
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
pub async fn resolve_domain_name(domain: String) -> Result<Vec<String>, String> {
    println!("domain: {}", domain);

    let ips = dns_resolver::resolver_name(domain)
        .await
        .map_err(|e| format!("task join error: {}", e))?;

    Ok(ips.iter().map(|ip| ip.to_string()).collect())
}

#[tauri::command]
pub async fn stream_numbers(channel: Channel<i32>) {
    for i in 0..100 {
        let _ = tokio::time::sleep(Duration::from_millis(100)).await;
        if channel.send(i).is_err() {
            break;
        }
    }
}

#[tauri::command]
pub async fn start_long_task(app: AppHandle) {
    for i in 0..100 {
        app.emit_to("main", "progress-update", i).ok();
        let _ = tokio::time::sleep(Duration::from_millis(100)).await;
    }
    app.emit_to("main", "task-complete", ()).ok();
}

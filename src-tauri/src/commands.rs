use std::{ time::Duration};
use tauri::{AppHandle, ipc::Channel,Emitter};
use std::net::ToSocketAddrs;

#[tauri::command]
pub fn greet(name: &str) -> String {
    
    let mut s:String = "Hello,world".to_string();
    s = s + "world";
    println!("{}",s);
    format!("Hello, {}! You've been greeted from Rust!", name)

}

#[tauri::command]
pub async fn resolve_domain_name(domain: String) -> Result<Vec<String>, String>  {
    println!("domain name: {}",domain);
    let result = tokio::task::spawn_blocking(move || {
        let addr_str = format!("{}:0", domain);
        let addrs = addr_str.to_socket_addrs().map_err(|e| e.to_string())?;
        let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
        Ok(ips)
    })
    .await
    .map_err(|e| e.to_string())?;

    result
}

#[tauri::command]
pub async fn stream_numbers(channel: Channel<i32>) {

    for i in 0..100 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        if channel.send(i).is_err() {
            break;
        }
    }
}

#[tauri::command]
pub async fn start_long_task(app: AppHandle)
{
    for i in 0..100 {
        app.emit_to("main","progress-update",i).ok();
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    app.emit_to("main", "task-complete", ()).ok();
}
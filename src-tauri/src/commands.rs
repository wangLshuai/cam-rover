use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use tauri::{ipc::Channel, AppHandle, Emitter};

#[tauri::command]
pub fn greet(name: &str) -> String {
    let mut s: String = "Hello,world".to_string();
    s = s + "world";
    println!("{}", s);
    format!("Hello, {}! You've been greeted from Rust!", name)
}

const MULTICAST_ADDR: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
const MULTICAST_PORT: u16 = 5353;

/// Build a DNS A-record query packet for the given hostname.
fn build_mdns_query(hostname: &str) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);

    // --- DNS Header (12 bytes) ---
    buf.extend_from_slice(&[0x00, 0x00]); // Transaction ID (0 for mDNS)
    buf.extend_from_slice(&[0x00, 0x00]); // Flags: standard query
    buf.extend_from_slice(&[0x00, 0x01]); // QDCOUNT = 1
    buf.extend_from_slice(&[0x00, 0x00]); // ANCOUNT = 0
    buf.extend_from_slice(&[0x00, 0x00]); // NSCOUNT = 0
    buf.extend_from_slice(&[0x00, 0x00]); // ARCOUNT = 0

    // --- Question: QNAME (label-encoded hostname) ---
    for label in hostname.split('.') {
        buf.push(label.len() as u8);
        buf.extend_from_slice(label.as_bytes());
    }
    buf.push(0x00); // root label terminator

    // --- QTYPE = A (1), QCLASS = IN (1) ---
    buf.extend_from_slice(&[0x00, 0x01]); // Type: A
    buf.extend_from_slice(&[0x00, 0x01]); // Class: IN
    buf
}

/// Read a big-endian u16 from a byte slice.
fn read_u16(buf: &[u8]) -> u16 {
    ((buf[0] as u16) << 8) | (buf[1] as u16)
}

/// Skip a DNS name (handling both labels and compression pointers). Returns new position.
fn skip_name(packet: &[u8], pos: &mut usize) {
    loop {
        if *pos >= packet.len() {
            return;
        }
        let len = packet[*pos];
        if len == 0 {
            *pos += 1;
            return;
        }
        if len & 0xC0 == 0xC0 {
            // Compression pointer — skip 2 bytes and we're done
            *pos += 2;
            return;
        }
        *pos += 1 + len as usize;
    }
}

/// Parse a single mDNS response packet, extracting the first A/AAAA record found.
fn parse_a_record(packet: &[u8]) -> Option<IpAddr> {
    if packet.len() < 12 {
        return None;
    }

    let answers = read_u16(&packet[6..8]) as usize;
    if answers == 0 {
        return None;
    }

    let mut pos = 12;
    let questions = read_u16(&packet[4..6]) as usize;

    // Skip question section
    for _ in 0..questions {
        skip_name(packet, &mut pos);
        pos += 4; // QTYPE (2) + QCLASS (2)
    }

    // Parse answer section
    for _ in 0..answers {
        skip_name(packet, &mut pos);

        if pos + 10 > packet.len() {
            return None;
        }

        let qtype = read_u16(&packet[pos..pos + 2]);
        let rdlength = read_u16(&packet[pos + 8..pos + 10]) as usize;
        pos += 10;

        if pos + rdlength > packet.len() {
            return None;
        }

        match qtype {
            1 if rdlength == 4 => {
                // A record
                return Some(IpAddr::V4(std::net::Ipv4Addr::new(
                    packet[pos],
                    packet[pos + 1],
                    packet[pos + 2],
                    packet[pos + 3],
                )));
            }
            28 if rdlength == 16 => {
                // AAAA record
                let mut segments = [0u16; 8];
                for i in 0..8 {
                    segments[i] = read_u16(&packet[pos + i * 2..pos + i * 2 + 2]);
                }
                return Some(IpAddr::V6(std::net::Ipv6Addr::new(
                    segments[0],
                    segments[1],
                    segments[2],
                    segments[3],
                    segments[4],
                    segments[5],
                    segments[6],
                    segments[7],
                )));
            }
            _ => {
                pos += rdlength;
            }
        }
    }

    None
}

#[tauri::command]
pub async fn resolve_domain_name(domain: String) -> Result<Vec<String>, String> {
    println!("domain: {}", domain);

    tokio::task::spawn_blocking(move || {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| format!("bind failed: {}", e))?;

        // Join the mDNS multicast group to receive responses
        socket
            .join_multicast_v4(&MULTICAST_ADDR, &Ipv4Addr::UNSPECIFIED)
            .map_err(|e| format!("join multicast: {}", e))?;

        socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .map_err(|e| format!("set timeout: {}", e))?;

        let query = build_mdns_query(&domain);
        let target = SocketAddr::from((MULTICAST_ADDR, MULTICAST_PORT));

        socket
            .send_to(&query, target)
            .map_err(|e| format!("send failed: {}", e))?;

        let mut buf = [0u8; 1500];
        let mut ips: Vec<String> = Vec::new();

        // Receive one or more responses; break on first success or timeout
        loop {
            match socket.recv_from(&mut buf) {
                Ok((len, _src)) => {
                    if let Some(ip) = parse_a_record(&buf[..len]) {
                        let ip_str = ip.to_string();
                        println!("resolved {} -> {}", domain, ip_str);
                        ips.push(ip_str);
                        break; // got our answer, no need to wait more
                    }
                    // Keep listening if the response didn't contain what we wanted
                }
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    break;
                }
                Err(e) => return Err(format!("recv error: {}", e)),
            }
        }

        if ips.is_empty() {
            Err(format!("no mDNS response for {}", domain))
        } else {
            Ok(ips)
        }
    })
    .await
    .map_err(|e| format!("task join error: {}", e))?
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
pub async fn start_long_task(app: AppHandle) {
    for i in 0..100 {
        app.emit_to("main", "progress-update", i).ok();
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    app.emit_to("main", "task-complete", ()).ok();
}

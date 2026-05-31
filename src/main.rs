use std::{
    collections::HashMap,
    fs::File,
    io::Write,
    process::Command,
};

fn is_valid_ip(ip: &str) -> bool {
    ip.starts_with("192.168.1.")
}

fn is_noise_ip(ip: &str) -> bool {
    ip.ends_with(".255")
        || ip.starts_with("224.")
        || ip.starts_with("239.")
        || ip == "255.255.255.255"
}

fn normalize_mac(mac: &str) -> String {
    mac.to_uppercase()
}

fn get_oui(mac: &str) -> String {
    mac.split('-')
        .take(3)
        .collect::<Vec<&str>>()
        .join(":")
        .to_uppercase()
}

// Simple offline MAC vendor database (expand this!)
fn load_oui_map() -> HashMap<String, &'static str> {
    let mut map = HashMap::new();

    map.insert("A0:63:91".to_string(), "Unknown Router/ISP Device");
    map.insert("5C:47:5E".to_string(), "TP-Link / Networking Device");
    map.insert("90:48:6C".to_string(), "Samsung Device");
    map.insert("08:C7:29".to_string(), "Apple Device");
    map.insert("7A:92:2C".to_string(), "Unknown Device Vendor");
    map.insert("44:5C:E9".to_string(), "Dell / PC Device");
    map.insert("46:9B:02".to_string(), "Intel Device");
    map.insert("68:54:5A".to_string(), "Unknown IoT Device");

    map
}

fn identify_vendor(mac: &str, map: &HashMap<String, &'static str>) -> &'static str {
    let oui = mac.split('-')
        .take(3)
        .collect::<Vec<&str>>()
        .join(":")
        .to_uppercase();

    map.get(&oui)
        .copied()
        .unwrap_or("Unknown Vendor")
}

fn main() {
    let mut file = File::create("devices.txt").unwrap();

    println!("Scanning network...");

    // 1. Ping sweep (fills ARP cache)
    for i in 1..255 {
        let ip = format!("192.168.1.{}", i);

        let _ = Command::new("ping")
            .args(["-n", "1", "-w", "50", &ip])
            .output();
    }

    // 2. Load vendor database
    let oui_map = load_oui_map();

    // 3. Read ARP table
    let output = Command::new("arp")
        .arg("-a")
        .output()
        .expect("failed to run arp");

    let arp = String::from_utf8_lossy(&output.stdout);

    println!("\n--- Devices Found ---\n");

    for line in arp.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 2 {
            continue;
        }

        let ip = parts[0];
        let mac = parts[1];

        // filters
        if !is_valid_ip(ip) || is_noise_ip(ip) {
            continue;
        }

        if mac == "ff-ff-ff-ff-ff-ff" {
            continue;
        }

        let vendor = identify_vendor(mac, &oui_map);

        let line_out = format!("{} -> {} ({})", ip, mac, vendor);

        println!("{}", line_out);
        writeln!(file, "{}", line_out).unwrap();
    }

    println!("\nSaved to devices.txt");
}
# Rust LAN Device Discovery

A lightweight Rust utility that discovers devices on a local network by performing a ping sweep, reading the ARP cache, and identifying device vendors using an offline OUI database.

## Features

* Fast LAN device discovery
* ARP table parsing
* Offline MAC vendor identification
* Filters broadcast and multicast noise
* Saves results to `devices.txt`
* No external dependencies

## How It Works

The program follows three steps:

### 1. Ping Sweep

* Sends a single ping to every address in the `192.168.1.0/24` subnet.
* This populates the system ARP cache with active devices.

### 2. ARP Table Analysis

* Reads the local ARP table using the system `arp -a` command.
* Extracts IP and MAC address information.

### 3. Vendor Identification

* Matches MAC address OUIs (first 3 bytes) against a built-in vendor database.
* Displays the likely manufacturer of the device.

## Example Output

```text
Scanning network...

--- Devices Found ---

192.168.1.1 -> A0-63-91-12-34-56 (Unknown Router/ISP Device)
192.168.1.15 -> 08-C7-29-AA-BB-CC (Apple Device)
192.168.1.42 -> 44-5C-E9-DD-EE-FF (Dell / PC Device)

Saved to devices.txt
```

## Requirements

* Rust 1.70+
* Windows
* Access to the local network

The current implementation relies on:

```text
ping
arp
```

being available in the system PATH.

## Build

```bash
cargo build --release
```

## Run

```bash
cargo run --release
```

Or execute the compiled binary directly:

```bash
target/release/lan_scanner.exe
```

## Current Limitations

* Assumes the network uses the `192.168.1.x` subnet.
* Vendor database is intentionally small and incomplete.
* Windows-specific ping arguments are used (`-n`, `-w`).
* Devices that block ICMP or do not populate the ARP cache may not appear.
* Vendor identification depends on OUI database coverage.

## Future Improvements

* Automatic subnet detection
* Cross-platform support (Linux/macOS)
* Larger OUI vendor database
* Multi-threaded ping sweep
* Hostname resolution
* JSON and CSV export
* Improved device fingerprinting

## Disclaimer

This project is intended for educational purposes and for discovering devices on networks you own or are authorized to analyze. Always respect local laws, policies, and network ownership requirements when using network discovery tools.

## License

MIT License

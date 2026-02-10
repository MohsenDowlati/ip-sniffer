# Rust IP Sniffer

A simple **multi-threaded TCP port scanner** written in **Rust**.  
It scans all TCP ports (1–65535) on a target IP address using a configurable number of threads.


## ✨ Features

- 🚀 Fast multi-threaded scanning
- 🔍 Scans all TCP ports (1–65535)
- ⚙️ Configurable number of threads
- 🧵 Uses Rust standard library (`std::thread`, `mpsc`)
- ✅ Displays open ports in sorted order


## 📦 Requirements

- Rust (stable)
- Cargo (comes with Rust)

Install Rust


## 🔧 Build 

Clone the repository and build the project:

```bash
cargo build --release
```

The binary will be available at:
```
target/release/ip_sniffer
```

## ▶️ Usage

Basic scan (default: 4 threads)

```bash
cargo run -- <IP_ADDRESS>
```

Specify the number of threads

```bash
cargo run -- -t <THREADS> <IP_ADDRESS>
```

OR

```bash
cargo run -- --threads <THREADS> <IP_ADDRESS>
```

Help

```bash
cargo run -- -h
```

OR

```bash
cargo run -- --help
```

## 📤 Output

* A . is printed for every open port found during scanning.
* At the end, all open ports are printed in sorted order:

```
Port 22 is open
Port 80 is open
Port 443 is open
```

# 🧠 How It Works

1. Parses command-line arguments:

    * IP address
    * Optional thread count

2. Spawns multiple threads
3. Each thread scans ports in steps of num_threads
4. Open ports are sent through an mpsc channel
5. Results are collected, sorted, and printed


# THIS SHIT DEVELOPED BY MOHSEN

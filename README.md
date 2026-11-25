# 📟 rust_sysmon

![Rust](https://img.shields.io/badge/Rust-2024%20edition-DEA584?logo=rust&logoColor=white)
![TUI](https://img.shields.io/badge/UI-terminal-4D4D4D)
![sysinfo](https://img.shields.io/badge/sysinfo-0.37-6E56CF)

**A tiny terminal system monitor written in Rust.** It shows CPU usage, memory use and the five busiest processes, refreshed about once a second, right in your terminal.

---

## ✨ What it shows

| | Item |
|---|---|
| 🧮 | **CPU.** Overall usage in percent. |
| 🧠 | **Memory.** Used and total, in MB. |
| 📋 | **Top 5 processes.** PID, name, CPU percent and memory in MB, sorted by CPU. |

Press **`q`** to quit. The terminal is restored on exit. The quit key is checked once per refresh, so it can take up to about a second to react.

---

## 🗺️ How it works

```mermaid
flowchart LR
    S["📊 sysinfo<br/>refresh_all()"] --> F["🧾 Format CPU, memory<br/>and top 5 processes"]
    F --> D["🖥️ tui widgets<br/>drawn via crossterm"]
    D --> K{"q pressed?"}
    K -- "no, wait 1s" --> S
    K -- "yes" --> Q["🚪 Restore terminal"]
```

---

## 🚀 Run it

You need **Rust 1.85 or newer** (the project uses the 2024 edition).

```bash
git clone https://github.com/sahuishan01/rust_sysmon.git
cd rust_sysmon
cargo run --release
```

---

## 🧱 Built with

| Crate | Used for |
|---|---|
| [`sysinfo`](https://crates.io/crates/sysinfo) | CPU, memory and process data |
| [`tui`](https://crates.io/crates/tui) | Layout and widgets |
| [`crossterm`](https://crates.io/crates/crossterm) | Terminal control and key input |
| [`tokio`](https://crates.io/crates/tokio) | The refresh timer |

Everything is in [src/main.rs](src/main.rs).

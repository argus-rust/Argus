# Argus v0.9.2 — Modern Windows Task Manager in Rust & GPUI Kit

<img width="632" height="316" alt="image" src="https://github.com/user-attachments/assets/f435fe2a-6d27-4ede-b1fe-29dbe491da7c" />

**Argus** (`Ray-lea/Argus`, release **v0.9.2**, AGPL-3.0) is a sleek, high-performance native task manager for Windows 10/11 built with **Rust** and Zed's **GPUI Kit** — delivering smooth hardware-accelerated live telemetry across processes, memory, disk, network, GPUs, services, startup entries, and active sockets.
<img width="1600" height="1000" alt="images1" src="https://github.com/user-attachments/assets/873f3ec2-6095-49f9-ab26-8732f1792de6" />

## Hardware-Accelerated Process Trees and Live Sparklines

By decoupling Win32/DXGI metric collection from the GPUI rendering canvas, Argus stays responsive even when inspected applications hang or saturate CPU threads.

- **Clear Process Grouping**: Separates Apps, Background, and OS processes while highlighting `Not responding`, `Suspended`, `32-bit`, and `Unsigned` tags immediately.
- **Five Live Telemetry Cards**: Real-time sparklines for CPU (GHz / Watts), Memory (used / total GB), Disk (R/W MB/s), Network (R/S MB/s), and GPU (% / °C / W).
- **Connections, Services & History**: Inspect open TCP/UDP ports, startup items, system components, file handles, and rule-based process actions in one window.
- **Instant Dark & Light Themes**: Full English localization plus 12+ languages and native `x64` / `arm64` builds.

<img width="1600" height="1000" alt="images2" src="https://github.com/user-attachments/assets/e8f3afdd-0d13-4151-b0ed-4c9c9c381e79" />

## Rust Telemetry Snapshot and Rule Evaluation Crate

The bundled Rust crate (`files/src/`) mirrors Argus's process-status grouping, threshold rule matching, and sparkline ring-buffer math with zero external dependencies.

<img width="1280" height="720" alt="images3" src="https://github.com/user-attachments/assets/0015ca8e-a1b5-48ca-afbd-a05bc92e1bc4" />

### Build with Cargo

```bash
cargo build --release
./target/release/argus-probe --cpu-warn 85 --mem-warn 80
```
<img width="1280" height="720" alt="images4" src="https://github.com/user-attachments/assets/268772af-08f6-46f1-853b-6a3de5405526" />

### Upstream Release Assets (`Ray-lea/Argus` v0.9.2)

| Asset | Architecture | Format |
| :--- | :--- | :--- |
| `Argus_0.9.2_x64-setup.exe` | x86_64 | Installer (~15.3 MB) |
| `Argus_0.9.2_x64.exe` | x86_64 | Portable binary |
| `Argus_0.9.2_arm64-setup.exe` | ARM64 | Installer (~13.1 MB) |

### License

AGPL-3.0 (upstream `Ray-lea/Argus`).

<img width="910" height="260" alt="image" src="https://github.com/user-attachments/assets/36bb02c8-11fb-4931-a644-7ce41defa887" />


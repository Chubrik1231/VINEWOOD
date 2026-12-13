<div align="center">

<img src="launcher/src-tauri/icons/128x128.png" width="96" height="96" alt="VINEWOOD Logo" />

# VINEWOOD

**Open-source D3D12.X → DirectX 12 translation layer, HLE runtime, DXIL shader pipeline cache, and desktop compatibility launcher for Windows PCs.**

<p>
  <img src="https://img.shields.io/badge/License-GPL--3.0-181B20?style=for-the-badge&labelColor=0B0C0E" alt="License: GPL-3.0" />
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-181B20?style=for-the-badge&labelColor=0B0C0E" alt="Platform: Windows x64" />
  <img src="https://img.shields.io/badge/Rust-1.98.1-181B20?style=for-the-badge&labelColor=0B0C0E" alt="Rust 1.98.1" />
  <img src="https://img.shields.io/badge/UI-Tauri%20v2-181B20?style=for-the-badge&labelColor=0B0C0E" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Target-D3D12.X-181B20?style=for-the-badge&labelColor=0B0C0E" alt="Target: D3D12.X" />
</p>

[Features](#key-capabilities) · [Architecture](#architecture) · [Building](#building-from-source) · [Configuration](#configuration--environment-variables) · [License](#license--attribution)

</div>

> [!IMPORTANT]
> **Disclaimer:** VINEWOOD does **not** include, distribute, or provide any proprietary software, commercial binaries, decryption keys, or copyrighted assets. Users must supply their own legally obtained compatible binaries and data files.

---

## Key Capabilities

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Native PE64 Loader & HLE Runtime</h3>
      <ul>
        <li>In-memory PE64 preparation (<code>vinewood-loader</code>) with Windows <code>LoadLibraryExW</code> import binding and static TLS redirection.</li>
        <li>Instruction-level compatibility patching (<code>CLZERO</code> / <code>CLWB</code>) and SEH-guarded execution.</li>
        <li>High-level emulation (<code>vinewood-hle</code>) for console memory pools (<code>xmem</code>), DirectStorage (<code>XCRDAPI</code>), persistent storage, audio, and low-latency raw KBM/gamepad input.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>D3D12.X → Host DirectX 12</h3>
      <ul>
        <li>Translates console graphics & compute command lists and shader containers into host DXIL/SPIR-V (<code>vinewood-gpu</code>, <code>vinewood-shader</code>).</li>
        <li>Content-addressed shader & PSO blob caching (<code>cache/pipelines/blobs</code>) to eliminate runtime compilation hitches.</li>
        <li><code>D3D12MA</code> suballocated texture heaps (4 KiB small-texture alignment), tiled <code>AliasPool</code> sharing, and 8 GB VRAM budget management.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Frame Pacing & Upscaling</h3>
      <ul>
        <li>Deterministic <strong>30 / 40 / 60 FPS</strong> frame pacing with hybrid sleep + short spin-wait tail.</li>
        <li>Waitable swapchain queue (<code>DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT</code>, <code>SetMaximumFrameLatency(1)</code>) for minimal input-to-photon lag.</li>
        <li>Integration for <strong>NVIDIA DLSS</strong> (SR & Ray Reconstruction), <strong>AMD FSR</strong>, <strong>Intel XeSS</strong>, and <strong>NVIDIA Reflex</strong>.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>Monochrome Desktop Launcher</h3>
      <ul>
        <li>Built with <strong>Tauri v2</strong>, Rust, and TypeScript/Vite (<code>vinewood-launcher.exe</code>).</li>
        <li>Top-bar + Bento-grid dark monochrome interface with inline FPS, upscaler, frame generation, and 8 GB VRAM profile controls.</li>
        <li>Live performance telemetry, offline shader preparation, mod management, runtime verification, and 12 UI languages.</li>
      </ul>
    </td>
  </tr>
</table>

---

## Architecture

```text
┌───────────────────────────┐       ┌──────────────────────────┐       ┌──────────────────────────┐
│   vinewood-launcher.exe   │ ────► │       vinewood.exe       │ ────► │     vinewood-loader      │
│  (Tauri v2 + TypeScript)  │       │  (CLI & Host Runtime)    │       │  (PE64 + IAT + TLS/CPU)  │
└───────────────────────────┘       └──────────────────────────┘       └────────────┬─────────────┘
                                                                                    │
                                                                                    ▼
┌────────────────────────────────────┐       ┌────────────────────────────────────────────────────┐
│           vinewood-hle             │ ◄───► │             Target PE64 Binary (User)              │
│ xmem · DirectStorage · Audio · KBM │       └──────────────────────────────────────┬─────────────┘
└────────────────────────────────────┘                                              │
                                                                                    ▼
┌────────────────────────────────────┐       ┌────────────────────────────────────────────────────┐
│  vinewood-shader + pipeline cache  │ ◄───► │                   vinewood-gpu                   │
│   DXIL Translation · Blob Cache    │       │ D3D12.X -> Host DX12 · Cardmem · Pacing · Upscalers│
└────────────────────────────────────┘       └────────────────────────────────────────────────────┘
```

### Repository Layout

| Path | Role |
|---|---|
| [`apps/vinewood/`](apps/vinewood/) | CLI runner, shader warmup driver, and host runtime binary (`vinewood.exe`) |
| [`crates/vinewood-core/`](crates/vinewood-core/) | Path configuration, repo-isolation guard (`.vinewood-root`), disk & logging utilities |
| [`crates/vinewood-loader/`](crates/vinewood-loader/) | PE64 preparation, IAT binding, TLS & instruction patching |
| [`crates/vinewood-hle/`](crates/vinewood-hle/) | Console OS, DirectStorage, audio, raw KBM/controller input, and `settings.ini` HLE |
| [`crates/vinewood-gpu/`](crates/vinewood-gpu/) | D3D12.X command translation, VRAM/residency management, upscalers, `F9` telemetry overlay |
| [`crates/vinewood-shader/`](crates/vinewood-shader/) | Console shader decoder and DXIL emitter |
| [`crates/vinewood-pipeline/`](crates/vinewood-pipeline/) | Content-addressed shader translation cache |
| [`crates/vinewood-formats/`](crates/vinewood-formats/) · [`vinewood-deflate/`](crates/vinewood-deflate/) · [`vinewood-opus/`](crates/vinewood-opus/) · [`vinewood-pe/`](crates/vinewood-pe/) · [`vinewood-game/`](crates/vinewood-game/) · [`vinewood-tracy/`](crates/vinewood-tracy/) · [`vinewood-ultrawide/`](crates/vinewood-ultrawide/) | Format decoders, PE parser, build metadata, profiler integration, and ultrawide patches |
| [`launcher/`](launcher/) | Tauri v2 + TypeScript desktop launcher (`vinewood-launcher.exe`) |
| [`shaders/replace/`](shaders/replace/) | HLSL replacement shaders compiled via `dxc.exe` during build |
| [`linux/`](linux/) | Proton / Wine wrapper scripts and setup documentation ([`linux/README.md`](linux/README.md)) |

---

## Building from Source

### Prerequisites

| Requirement | Details |
|---|---|
| **OS** | Windows 10 / 11 x64 (or Linux with `cargo-xwin` + LLVM for cross-compilation; see [`linux/README.md`](linux/README.md)) |
| **Rust Toolchain** | `1.98.1` targeting `x86_64-pc-windows-msvc` (configured via [`rust-toolchain.toml`](rust-toolchain.toml)) |
| **Shader Compiler** | Windows 10/11 SDK or Vulkan SDK providing `dxc.exe` (or set `DXC`) |
| **Launcher Frontend** | Node.js 20+ with `npm` |

### 1. Build the Runtime (`vinewood.exe`)

```powershell
$env:DXC = "C:\VulkanSDK\1.4.363.1\Bin\dxc.exe"
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --release -p vinewood --target x86_64-pc-windows-msvc
```

> Outputs `target\x86_64-pc-windows-msvc\release\vinewood.exe` and `target\shader-replace\`.

### 2. Build the Desktop Launcher (`vinewood-launcher.exe`)

```powershell
cd launcher
npm install
npm run build
cd src-tauri
cargo build --release
```

> Outputs `launcher\src-tauri\target\release\vinewood-launcher.exe`.

### 3. Run Test Suites

```powershell
# Runtime crates
cargo test --lib -p vinewood-core -p vinewood-loader -p vinewood-pipeline -p vinewood-gpu -p vinewood-hle -p vinewood-game

# Launcher frontend & Rust backend
cd launcher
npm test
cd src-tauri
cargo test
```

---

## Configuration & Environment Variables

All runtime paths and tuning knobs can be configured via the launcher, `settings.ini`, or `VINEWOOD_*` environment variables:

| Variable | Default / Values | Description |
|---|---|---|
| `VINEWOOD_GAME_DIR` | — | Path to user-supplied target binary directory |
| `VINEWOOD_CACHE_DIR` | — | Directory for shader, pipeline, and image caches (kept outside the source tree) |
| `VINEWOOD_DATA_DIR` | — | Directory for persistent runtime data, `settings.ini`, and logs |
| `VINEWOOD_FRAME_RATE` | `30` · `40` · `60` | Target frame rate cap |
| `VINEWOOD_MAX_FRAME_LATENCY` | `1` (`0` to disable) | Waitable swapchain queue depth when Frame Generation is off |
| `VINEWOOD_SPIN_MARGIN_US` | `400` (`30 FPS`) · `1500` (`60 FPS`) | Frame pacing spin-wait tail in microseconds |
| `VINEWOOD_ARENA_KEEP` | `128` (`< 10 GiB` GPUs) | Retained committed arena pages in MiB |
| `VINEWOOD_PRELOAD_NO_DEPTH` | `auto` · `all` · `force` · `drawn` · `off` | Startup PSO preload policy |
| `VINEWOOD_STRICT_PSO_WAIT` | `1` (default) · `0` | Synchronously wait for uncompiled PSOs before drawing (`0` allows async skipping) |
| `VINEWOOD_STRICT_PRESENT_SYNC` | `0` (default) · `1` | Force full GPU fence settlement before `Present` |
| `VINEWOOD_SHADER_TDR_LOOP_CAP` | `0` (default) · `1` | Opt-in emergency TDR loop cap (`128`/`256`/`4096`); disabled by default (`2^20`) |

---

## License & Attribution

VINEWOOD is free software licensed under the **[GNU General Public License v3.0](LICENSE)**.

This repository is a modified fork derived from the original upstream `larp` / `VODKA` project under GNU GPL v3.0. All original upstream copyright notices in source files are preserved.

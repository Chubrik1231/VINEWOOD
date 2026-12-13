# VINEWOOD

**VINEWOOD** is an open-source **D3D12.X to DirectX 12 translation layer**, **High-Level Emulation (HLE) runtime**, **DXIL shader compiler/cache**, and **desktop compatibility launcher** for running compatible Xbox Scarlett PE64 binaries natively on Windows PCs.

> **Disclaimer**
> VINEWOOD does **not** include, distribute, or provide any proprietary software, commercial binaries, decryption keys, or copyrighted assets. Users must supply their own legally obtained compatible binaries and data files.

---

## Key Technical Features

- **Native PE64 Loader & HLE Runtime (`vinewood-loader`, `vinewood-hle`):**
  - Patches compatible PE64 executables in-memory for native Windows `LoadLibraryExW` mapping, static TLS redirection, and instruction-level compatibility (`CLZERO` / `CLWB`).
  - Emulates console memory (`xmem`), DirectStorage (`XCRDAPI`), persistent storage/saves, audio, and low-latency raw keyboard/mouse & gamepad input.
- **D3D12.X → Host DirectX 12 Translation (`vinewood-gpu`, `vinewood-shader`):**
  - Translates console shader containers into host DXIL/SPIR-V with per-file PSO blob caching (`cache/pipelines/blobs`) and background compiler thread prioritization.
  - Suballocated texture heaps (`D3D12MA` with 4 KiB small-texture alignment), tiled `AliasPool` memory sharing, and DXGI local/non-local VRAM budget management (`cardmem`) tuned for 8 GB GPUs.
  - Native 30 / 40 / 60 FPS frame pacing (`frame.rs`) and `DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT` (`SetMaximumFrameLatency(1)`) for minimal input-to-photon latency.
- **Upscaling & Frame Generation Integration:**
  - Supports NVIDIA DLSS Super Resolution / Ray Reconstruction, AMD FSR, Intel XeSS, and NVIDIA Reflex low-latency markers.
- **Dark Monochrome Desktop Launcher (`vinewood-launcher.exe`):**
  - Built with Tauri v2, Rust, and TypeScript/Vite with a minimalist dark-monochrome interface for managing paths, shader warmup, runtime packages, `settings.ini`, and live diagnostics.

---

## Repository Layout

| Path | Description |
|---|---|
| `apps/vinewood/` | CLI runner and host runtime binary (`vinewood.exe`) |
| `crates/vinewood-core/` | Path configuration, repo-isolation guard (`.vinewood-root`), disk & logging utilities |
| `crates/vinewood-loader/` | PE64 preparation, IAT binding, TLS & instruction patching |
| `crates/vinewood-hle/` | Console OS, DirectStorage, audio, input, and settings HLE modules |
| `crates/vinewood-gpu/` | D3D12.X command translation, VRAM/residency management, upscalers, F9 overlay |
| `crates/vinewood-shader/` | Console shader decoder and DXIL emitter |
| `crates/vinewood-pipeline/` | Content-addressed shader translation cache |
| `crates/vinewood-formats/`, `vinewood-deflate/`, `vinewood-opus/`, `vinewood-pe/`, `vinewood-game/`, `vinewood-tracy/`, `vinewood-ultrawide/` | Format decoders, PE parser, build metadata, profiler & ultrawide support |
| `launcher/` | Tauri v2 + TypeScript desktop launcher (`vinewood-launcher.exe`) |
| `shaders/replace/` | HLSL replacement shaders compiled via `dxc.exe` during build |

---

## Prerequisites

- **OS:** Windows 10 / 11 x64
- **Rust:** Toolchain `1.98.1` (`x86_64-pc-windows-msvc`, see `rust-toolchain.toml`)
- **Shader Compiler:** Windows 10/11 SDK or Vulkan SDK providing `dxc.exe` (or set `DXC` env var)
- **Launcher UI:** Node.js 20+ (`npm` or `pnpm`)

---

## Building from Source

### 1. Build the Runtime (`vinewood.exe`)
```powershell
$env:DXC = "C:\VulkanSDK\1.4.363.1\Bin\dxc.exe"
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --release -p vinewood --target x86_64-pc-windows-msvc
```
Output: `target\x86_64-pc-windows-msvc\release\vinewood.exe` and `target\shader-replace\`.

### 2. Build the Desktop Launcher (`vinewood-launcher.exe`)
```powershell
cd launcher
npm install
npm run build
cd src-tauri
cargo build --release
```
Output: `launcher\src-tauri\target\release\vinewood-launcher.exe`.

### 3. Run Unit Tests
```powershell
cargo test --lib -p vinewood-core -p vinewood-loader -p vinewood-pipeline -p vinewood-gpu -p vinewood-hle -p vinewood-game
cd launcher
npm test
cd src-tauri
cargo test
```

---

## Configuration & Environment Variables (`VINEWOOD_*`)

| Variable | Description |
|---|---|
| `VINEWOOD_GAME_DIR` | Path to user-supplied target binary directory |
| `VINEWOOD_CACHE_DIR` | Path for shader, pipeline, and image caches (must be outside the source tree) |
| `VINEWOOD_DATA_DIR` | Path for persistent runtime data, `settings.ini`, and logs |
| `VINEWOOD_FRAME_RATE` | Target frame rate cap (`30`, `40`, `60`) |
| `VINEWOOD_MAX_FRAME_LATENCY` | Swapchain waitable queue depth (`1` default when FG is off, `0` to disable) |
| `VINEWOOD_SPIN_MARGIN_US` | Frame pacing spin-wait tail in microseconds (default `400` at 30 FPS, `1500` at 60 FPS) |
| `VINEWOOD_ARENA_KEEP` | Retained committed arena pages in MiB (`128` default on `< 10 GiB` GPUs) |
| `VINEWOOD_PRELOAD_NO_DEPTH` | Startup PSO preload policy (`auto`, `all`, `force`, `drawn`, `off`) |

---

## License & Attribution

VINEWOOD is free software licensed under the **GNU General Public License v3.0** (`LICENSE`).
This repository is a modified fork derived from the original upstream `larp` / `VODKA` project under GNU GPL v3.0; all original upstream copyright notices in source files are preserved.

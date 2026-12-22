<div align="center">

# SkyDecker

**A Windows-first, native Rust desktop agent — computer use, GUI agent, MCP desktop control. Talk or type: it watches your screen, drives your mouse and keyboard, and keeps your physical pointer yours.**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-111214?style=flat-square)](LICENSE-MIT)
![Platform: Windows x64](https://img.shields.io/badge/platform-Windows%20x64-0078D4?style=flat-square&logo=windows)
![Rust 1.89+](https://img.shields.io/badge/rust-~14%20MB%20single%20binary-111214?style=flat-square)
![MCP stdio](https://img.shields.io/badge/MCP-stdio%20server-111214?style=flat-square)
![Computer Use](https://img.shields.io/badge/computer%20use-GUI%20agent-111214?style=flat-square)

简体中文 · [English](#english) | [中文说明](README.zh-CN.md)

**Keywords**: computer use · GUI agent · desktop agent · AI agent · Windows automation · Rust · voice assistant · local LLM · Ollama · DeepSeek · Gemini Live · MCP · streaming ASR · virtual pointer · screen understanding

</div>

---

## Why SkyDecker

SkyDecker is a **Windows-first, native Rust desktop agent** — a fork of [DeskDive](https://github.com/lymvista/DeskDive) v0.3.0 (MIT OR Apache-2.0): a single ~14 MB binary with no Electron or Chromium shell, built to be actually usable on Windows today.

- **Windows-first** — Win32 capture, input injection, physical-input takeover and HUD exclusion are the primary target, verified on a real Windows 11 machine.
- **Bring any model** — DeepSeek (`deepseek-chat`), Gemini Live, Ollama, or any OpenAI-compatible endpoint. Local-first and BYOK.
- **Fast local loop** — native capture and input in tens of milliseconds, not a screenshot round-trip per click.
- **Safe by default** — physical mouse/keyboard immediately takes over, `Esc` twice or `Stop` kills the session, destructive clicks freeze behind a local `Confirm` that MCP calls cannot bypass.
- **MCP-ready** — expose desktop observation and gated actions to Claude Code, Codex, Cursor or OpenCode over stdio.

> **Attribution**: SkyDecker is a fork of [DeskDive](https://github.com/lymvista/DeskDive) v0.3.0 by lymvista, licensed MIT OR Apache-2.0. Original licenses, `NOTICE` and third-party credits are kept. All upstream design credits (opendyv, open-skydive, freefall, OPENDIVE, Dexter) remain in [`NOTICE`](NOTICE).

---

## Demo

![SkyDecker virtual pointer moving across the HUD and pointing at UI elements](assets/demo.gif)

> Recorded from the real `skydecker.exe` (`--monitor \\.\DISPLAY1 --hud-in-capture run`, local Ollama `qwen3-vl:2b` + local streaming ASR). A spoken English command is streamed from WAV audio into faster-whisper, the final transcript is sent to the local vision model, and the model calls the HUD-only `pointer` tool. The resulting **orange arrow is a virtual pointer drawn by the HUD overlay**; it never moves the physical mouse or injects any key/pointer input. The HUD also shows the measured throughput (`tok/s`) badge.

**What the GIF shows**: streaming ASR partials → final text → local vision → `pointer` tool → HUD arrow moving to the green **Start** button → `Running` + `tok/s` badge. The workbench page is an offline static stage; no private desktop content is included.

**Virtual pointer**: type `pointer at (0.32, 0.18)` in the HUD (normalized `0.0–1.0` on the target display) to show or move a persistent agent pointer anywhere on screen; `clear` / 清除标注 clears it. It only touches the HUD canvas — zero capture, zero input injection, and your physical mouse/keyboard stays yours. Upstream only shows a transient pointer for acted actions; this exposes a presentation-only pointer for walkthroughs, recordings and multi-window work without hijacking your cursor.

**Pin to one display**: `--monitor \\.\DISPLAY1` scopes capture, action coordinates and the HUD to a single monitor so nothing drifts across screens; `--hud-scale 1.45` / `--hud-top-offset 72` tune HUD size and top distance; `--hud-in-capture` lets external recorders (OBS, ffmpeg `gdigrab`) see the HUD while the agent's own captures still exclude it.

**Live metrics and streaming ASR**: the HUD shows `tok/s` from the model's real timing counters when available. For local streaming recognition, configure a keyless `local-stream` speech profile pointed at a WebSocket sidecar (`ws://127.0.0.1:8766/stream` by default). The sidecar receives 16 kHz mono PCM frames as base64 `{"type":"audio","pcm":"..."}`, then emits `speech_started`, `partial`, `final` (with `ms` latency), and `speech_ended`; SkyDecker displays the `ASR …ms` badge and uses the final transcript as the next command.

---

## Measured on Windows 11

Real numbers from this repo's `skydecker.exe` on a Windows 11 Pro machine (2560×1440 @ 1.5x primary + 2560×1600 @ 2.0x secondary, Rust 1.94 release build):

| Check | Result |
| --- | --- |
| `skydecker doctor --json` | Physical input monitoring, input injection, capture exclusion, HUD scale — all **ok** |
| `skydecker bench --json` capture | **20/20 passed**, p50 **59.9 ms** / p95 71.0 ms (1080p-class desktop) |
| `skydecker bench --json` OS verify | **19/19 passed**, p50 0.0 ms |
| Release binary | ~14 MB single `.exe` (no Electron, no Chromium) |

> These are capture/verify numbers, not model latency. Model latency depends on the provider you configure (see below). Upstream Linux X11 benchmarks live in [DeskDive](https://github.com/lymvista/DeskDive).

---

## Quick start (Windows)

### 1. Download the binary

Grab `skydecker-x86_64-pc-windows-msvc.zip` from [Releases](../../releases/latest), unzip, and run `skydecker.exe`. The binary is **not Authenticode-signed yet** — if SmartScreen appears, check `SHA256SUMS` and choose **More info → Run anyway**.

Or build from source (Rust 1.89+):

```powershell
git clone https://github.com/EagleFandel/SkyDecker
cd SkyDecker
cargo build --release --locked
.\target\release\skydecker.exe --version
```

### 2. Check your machine

```powershell
skydecker.exe doctor --json
```

This checks input injection, physical input monitoring, monitor geometry, HUD scale and capture exclusion — no API key needed. On a clean Windows 11 box everything above should be `ok`; missing API keys are expected until step 3.

### 3. Pick a model

```powershell
# DeepSeek — cheap daily driver
$env:DEEPSEEK_API_KEY = "sk-..."

# Or Gemini Live — real-time voice + screen
$env:GEMINI_API_KEY = "..."

# Or fully local (no key): edit skydecker.example.toml to point at Ollama 127.0.0.1:11434
```

Keys can also be stored in `%USERPROFILE%\.config\skydecker\env` (one `KEY=value` per line).

### 4. Run it

```powershell
# Text-only session (no microphone)
skydecker.exe run --text-only

# Voice + screen session
skydecker.exe run

# Custom routing (DeepSeek fast/reason, Ollama, local GPU workers)
skydecker.exe run --config skydecker.example.toml
```

Press `Esc` twice or click **Stop** to end a session immediately. Move your physical mouse or type to take over at any time.

---

## Use it from coding agents (MCP)

```powershell
skydecker.exe mcp --print-config
```

Paste the printed stdio entry into Claude Code (`.mcp.json`), Cursor (`.cursor/mcp.json`), Codex or OpenCode:

```json
{ "mcpServers": { "skydecker": { "command": "C:\\path\\to\\skydecker.exe", "args": ["mcp"] } } }
```

| MCP tool | What it does |
| --- | --- |
| `desktop_observe` | Capture a HUD-excluded PNG of the desktop plus monitor geometry |
| `desktop_act` | One pointer/key/wait action or semantic update; destructive clicks pause at `Confirm` |
| `overlay_annotate` | Draw click-through highlights (`circle`, `box`, `arrow`, `label`) |
| `session_status` / `session_resume` / `session_stop` | Inspect, resume or hard-stop the session |

---

## Safety model

- **Physical takeover** — moving the mouse or typing pauses the agent immediately.
- **Instant kill switch** — `Esc` twice or HUD `Stop` halts automation and releases held keys/buttons.
- **Local `Confirm` lock** — destructive actions freeze until you physically click `Confirm`; MCP and synthetic input cannot bypass it.
- **HUD excluded from capture** — the agent never sees its own overlay.
- **What leaves your machine** — only the frames/text sent to the model endpoint *you* configure. Local Ollama + Whisper sends nothing. Gemini Live streams mic audio and periodic screenshots while a session is active.

---

## Models & cost

| Scenario | Recommended | Cost | Config |
| --- | --- | --- | --- |
| Fully offline | Ollama + local Whisper + `direct`/`os` | $0 | point `skydecker.example.toml` at `127.0.0.1` |
| Cheap daily driver | DeepSeek `deepseek-chat` | per-token, cents/hour | `DEEPSEEK_API_KEY` |
| Real-time voice + screen | Gemini 4 Live | per-minute while live | `GEMINI_API_KEY` |
| Local GPU pointer | Dexter / VLX workers | $0 API | optional `engine/` workers |

No CUDA required for the default `motor = "direct"` / `verify = "os"` path — AMD, Intel iGPU or CPU-only machines work fine with a cloud model.

---

## How it works

```
capture (Win32/GDI) ──► brain (DeepSeek / Gemini Live / Ollama / OpenAI-compatible)
        ▲                         │
        │                         ▼
  HUD overlay ◄── safety gate (physical takeover, Confirm lock, Esc×2 stop)
                                  │
                                  ▼
                   input injection (Win32 SendInput) + OS focus verify
```

Model routing lives in [`skydecker.example.toml`](skydecker.example.toml); capture, focus checks and the safety gate stay local in Rust.

---

## Project layout

```
src/
  desktop/win32.rs        Win32 capture + input (primary target)
  overlay/win32.rs        HUD overlay, excluded from capture
  control/                safety gate, ownership, motion
  models/                 brain / motor / verify / speech adapters
  mcp.rs                  stdio MCP server
  session.rs              session lifecycle
engine/                   optional local GPU workers (Dexter / VLX / grounder)
tests/                    Rust integration suites
skills/skydecker/         agent-readable setup skill
```

---

## FAQ

**Do I need an NVIDIA GPU or CUDA?**
No. Default `direct` clicking and `os` verification are pure CPU. Only the optional `engine/` local models use a GPU.

**Is this OpenAI Skydive?**
No. SkyDecker is an independent open-source project inspired by the same "talk to your computer" idea. It is not affiliated with or endorsed by OpenAI. It is a fork of DeskDive v0.3.0.

**Does it work on macOS / Linux?**
The upstream code still carries those backends, but SkyDecker's tested target is Windows x64. Treat macOS/Linux as best-effort.

**Why "SkyDecker"?**
Decker = deck + checker: it checks what's on your screen before acting. And it's short.

**What should I search for?**
SkyDecker is a Windows computer-use agent and GUI automation tool written in Rust — a lightweight alternative to browser-only agents: native Win32 capture and input, an MCP stdio server, a HUD-only virtual pointer that never steals your mouse, and local streaming ASR (faster-whisper) with real-time TPS/ASR badges. If you are looking for a Windows desktop agent, an Ollama/DeepSeek computer-use client, or an MCP desktop automation server, this is for you.

---

## License

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE) and [THIRD_PARTY_LICENSES/](THIRD_PARTY_LICENSES/).

<div align="center">

# SkyDecker

**Windows 优先的原生 Rust 桌面 Agent —— Computer Use / GUI Agent / MCP 桌面控制。说一句话或打一行字，它看着你的屏幕，替你动鼠标和键盘，同时把物理指针留给你自己。**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-111214?style=flat-square)](LICENSE-MIT)
![Platform: Windows x64](https://img.shields.io/badge/platform-Windows%20x64-0078D4?style=flat-square&logo=windows)
![Rust 1.89+](https://img.shields.io/badge/rust-~14%20MB%20%E5%8D%95%E6%96%87%E4%BB%B6-111214?style=flat-square)
![MCP stdio](https://img.shields.io/badge/MCP-stdio%20server-111214?style=flat-square)
![Computer Use](https://img.shields.io/badge/computer%20use-GUI%20agent-111214?style=flat-square)

[English](README.md) · 简体中文

**关键词**：computer use · GUI agent · desktop agent · AI agent · Windows 自动化 · Rust · 语音助手 · 本地大模型 · Ollama · DeepSeek · Gemini Live · MCP · 流式 ASR · 虚拟指针 · 屏幕理解

</div>

---

## 为什么做 SkyDecker

SkyDecker 是一个 **Windows 优先的原生 Rust 桌面 Agent** —— [DeskDive](https://github.com/lymvista/DeskDive) v0.3.0 的分支（MIT OR Apache-2.0）：一个约 14 MB 的单文件程序，不带 Electron、不带 Chromium，目标是在 Windows 上今天就真的能用。

- **Windows 优先** —— Win32 抓屏、输入注入、物理键鼠接管、HUD 抓帧排除都是主目标，已在真实 Windows 11 机器上验证。
- **任意模型** —— DeepSeek（`deepseek-chat`）、Gemini Live、Ollama 或任意 OpenAI 兼容端点；本地优先、BYOK。
- **本地快循环** —— 原生采集和输入注入在几十毫秒级，不是每点一下都等一轮截图往返。
- **默认安全** —— 物理鼠标/键盘立刻接管，`Esc` 两次或 `Stop` 立即终止，破坏性操作冻结在本地 `Confirm`，MCP 调用无法绕过。
- **MCP 就绪** —— 通过 stdio 把桌面观察与受控动作暴露给 Claude Code、Codex、Cursor、OpenCode。

> **来源声明**：SkyDecker 是 [DeskDive](https://github.com/lymvista/DeskDive) v0.3.0（作者 lymvista，MIT OR Apache-2.0）的分支。原始许可证、`NOTICE` 与第三方署名全部保留；opendyv、open-skydive、freefall、OPENDIVE、Dexter 等上游设计致谢见 [`NOTICE`](NOTICE)。

---

## 演示

![SkyDecker 虚拟指针在 HUD 上移动并指向界面元素](assets/demo.gif)

> 录自真实的 `skydecker.exe`（`--monitor \\.\DISPLAY1 --hud-in-capture run`，本地 Ollama `qwen3-vl:2b` + 本地流式 ASR）。英文语音指令从 WAV 音频流式送入 faster-whisper，最终转写交给本地视觉模型，视觉模型调用 HUD-only 的 `pointer` 工具。画面里的**橙色箭头是 HUD 悬浮层绘制的虚拟指针**，全程不移动物理鼠标、不注入任何键鼠事件；HUD 同时显示实测 `tok/s` 徽标。

**GIF 里展示的不是模拟**：流式 ASR 部分结果 → 最终文本 → 本地视觉模型 → `pointer` 工具 → HUD 虚拟指针移动到绿色「开始」按钮 → `Running` + `tok/s` 徽标。演示页是离线静态演示台，没有包含私人桌面内容。

**虚拟指针**：在 HUD 里输入 `pointer at (0.32, 0.18)`（约定坐标 `0.0–1.0`，相对目标显示器）即可在屏幕任意位置显示/移动一个持久化的 agent 指针；`clear` / `清除标注` 清除。它只作用于 HUD 画布，零抓屏、零输入注入，物理鼠标和键盘始终归你。上游只给真实动作带了瞬时指针，这里把「展示型指针」独立出来，方便讲解、录屏和多人协作时不抢你的鼠标。

**锁定单块屏幕**：`--monitor \\.\DISPLAY1` 让抓屏、动作坐标和 HUD 全部限定在指定显示器，不会跨屏漂移；`--hud-scale 1.45` / `--hud-top-offset 72` 用于调 HUD 大小与离顶距离；`--hud-in-capture` 让外部录屏软件（OBS、ffmpeg `gdigrab`）也能看到 HUD，模型自己的抓帧仍然排除 HUD。

**实时指标与流式 ASR**：模型提供真实计时数据时，HUD 会显示 `tok/s`。本地流式识别可以配置免密 `local-stream` 语音档案，连到 WebSocket sidecar（默认 `ws://127.0.0.1:8766/stream`）。sidecar 接收 base64 编码的 16 kHz 单声道 PCM 帧 `{"type":"audio","pcm":"..."}`，再返回 `speech_started`、`partial`、`final`（带 `ms` 延迟）和 `speech_ended`；SkyDecker 会显示 `ASR …ms` 徽标，并把最终转写作为下一条指令。

---

## Windows 11 实测

本仓库的 `skydecker.exe` 在真实 Windows 11 Pro 机器上的实测数据（2560×1440 @ 1.5x 主屏 + 2560×1600 @ 2.0x 副屏，Rust 1.94 release 构建）：

| 检查项 | 结果 |
| --- | --- |
| `skydecker doctor --json` | 物理输入监听、输入注入、抓帧排除、HUD 缩放 —— 全部 **ok** |
| `skydecker bench --json` 抓屏 | **20/20 通过**，p50 **59.9 ms** / p95 71.0 ms |
| `skydecker bench --json` OS 校验 | **19/19 通过**，p50 0.0 ms |
| Release 二进制 | 约 14 MB 单 `.exe`（无 Electron、无 Chromium） |

> 以上是抓屏/校验耗时，不是模型延迟。模型延迟取决于你配置的供应商。上游 Linux X11 基准数据见 [DeskDive](https://github.com/lymvista/DeskDive)。

---

## 快速开始（Windows）

### 1. 下载二进制

从 [Releases](../../releases/latest) 下载 `skydecker-x86_64-pc-windows-msvc.zip`，解压后运行 `skydecker.exe`。二进制**尚未做 Authenticode 签名**，SmartScreen 拦截时请核对 `SHA256SUMS` 后点「更多信息 → 仍要运行」。

或从源码编译（Rust 1.89+）：

```powershell
git clone https://github.com/EagleFandel/SkyDecker
cd SkyDecker
cargo build --release --locked
.\target\release\skydecker.exe --version
```

### 2. 体检

```powershell
skydecker.exe doctor --json
```

检查输入注入、物理输入监听、显示器几何、HUD 缩放、抓帧排除，不需要 API Key。干净的 Windows 11 上以上应全部 `ok`；缺 API Key 属正常，下一步再配。

### 3. 选模型

```powershell
# DeepSeek —— 低成本日常主力
$env:DEEPSEEK_API_KEY = "sk-..."

# 或 Gemini Live —— 实时语音 + 看屏
$env:GEMINI_API_KEY = "..."

# 或完全本地（免 Key）：编辑 skydecker.example.toml 指向 Ollama 127.0.0.1:11434
```

Key 也可存在 `%USERPROFILE%\.config\skydecker\env`（每行一个 `KEY=value`）。

### 4. 启动

```powershell
# 纯文字会话（不占麦克风）
skydecker.exe run --text-only

# 语音 + 屏幕会话
skydecker.exe run

# 自定义路由（DeepSeek 极速/思考、Ollama、本地 GPU worker）
skydecker.exe run --config skydecker.example.toml
```

连按两次 `Esc` 或点 `Stop` 立即结束会话；随时移动物理鼠标或打字即可接管。

---

## 在 Coding Agent 中接入 MCP

```powershell
skydecker.exe mcp --print-config
```

把输出的 stdio 配置粘进 Claude Code（`.mcp.json`）、Cursor（`.cursor/mcp.json`）、Codex 或 OpenCode：

```json
{ "mcpServers": { "skydecker": { "command": "C:\\path\\to\\skydecker.exe", "args": ["mcp"] } } }
```

| MCP 工具 | 用途 |
| --- | --- |
| `desktop_observe` | 截取剔除悬浮窗的 PNG 桌面画面与显示器几何 |
| `desktop_act` | 单次键鼠/等待动作或语义更新；高危点击停在 `Confirm` |
| `overlay_annotate` | 绘制点击穿透的高亮标注（`circle`、`box`、`arrow`、`label`） |
| `session_status` / `session_resume` / `session_stop` | 查看、恢复或强制停止会话 |

---

## 安全模型

- **物理接管** —— 移动鼠标或打字立刻暂停 Agent。
- **毫秒级急停** —— `Esc` 两次或 HUD `Stop` 终止自动化并释放按住的键鼠。
- **本地 `Confirm` 硬锁** —— 破坏性操作冻结，必须亲手点 `Confirm`，MCP 与合成输入无法绕过。
- **HUD 不进入抓帧** —— Agent 看不到自己的悬浮层。
- **数据出境** —— 只发送给你配置的模型端点的帧与文本；本地 Ollama + Whisper 什么都不发；Gemini Live 在会话期间持续上传麦克风音频与周期性截图。

---

## 模型与成本

| 场景 | 推荐组合 | 成本 | 配置 |
| --- | --- | --- | --- |
| 完全离线 | Ollama + 本地 Whisper + `direct`/`os` | $0 | 在 `skydecker.example.toml` 指向 `127.0.0.1` |
| 低成本日常 | DeepSeek `deepseek-chat` | 按 token，每小时几美分 | `DEEPSEEK_API_KEY` |
| 实时语音看屏 | Gemini 4 Live | 会话期间按分钟计费 | `GEMINI_API_KEY` |
| 本地 GPU 指针 | Dexter / VLX worker | $0 接口费 | 可选 `engine/` |

默认 `motor = "direct"` / `verify = "os"` 路径**不需要 CUDA**，AMD、核显或纯 CPU 配云端模型都能跑。

---

## 工作原理

```
capture (Win32/GDI) ──► brain (DeepSeek / Gemini Live / Ollama / OpenAI 兼容)
        ▲                         │
        │                         ▼
  HUD overlay ◄── safety gate (物理接管、Confirm 硬锁、Esc×2 急停)
                                  │
                                  ▼
                   input injection (Win32 SendInput) + OS 焦点校验
```

模型路由写在 [`skydecker.example.toml`](skydecker.example.toml)；抓屏、焦点校验和安全门控全在本地 Rust 执行。

---

## 目录结构

```
src/
  desktop/win32.rs        Win32 抓屏 + 输入（主目标）
  overlay/win32.rs        HUD 悬浮层，抓帧排除
  control/                安全门控、所有权、缓动
  models/                 brain / motor / verify / speech 适配
  mcp.rs                  stdio MCP 服务
  session.rs              会话生命周期
engine/                   可选本地 GPU worker（Dexter / VLX / grounder）
tests/                    Rust 集成测试
skills/skydecker/         Agent 可读的安装技能
```

---

## 常见问题

**必须有 NVIDIA 显卡或 CUDA 吗？**
不需要。默认 `direct` 点击和 `os` 校验是纯 CPU；只有可选的 `engine/` 本地模型才用到 GPU。

**这是 OpenAI Skydive 吗？**
不是。SkyDecker 是受同一「跟电脑说话」理念启发的独立开源项目，与 OpenAI 无关联、未获其背书；它是 DeskDive v0.3.0 的分支。

**支持 macOS / Linux 吗？**
上游代码仍保留这些后端，但 SkyDecker 的测试目标是 Windows x64，macOS/Linux 属于尽力而为。

**为什么叫 SkyDecker？**
Decker = deck + checker：动手前先「检查」屏幕上有什么。名字短。

**搜什么能找到它？**
SkyDecker 是一个 Windows 上的 computer use / GUI agent / 桌面自动化工具，用 Rust 写：原生 Win32 抓屏和输入、MCP stdio 服务、不抢鼠标的 HUD 虚拟指针、本地流式 ASR（faster-whisper）和实时 TPS/ASR 徽标。如果你在找 Windows 桌面 Agent、Ollama / DeepSeek computer use 客户端、或 MCP 桌面自动化服务，这个项目就是给你准备的。

---

## 许可证

MIT OR Apache-2.0。见 [LICENSE-MIT](LICENSE-MIT)、[LICENSE-APACHE](LICENSE-APACHE)、[NOTICE](NOTICE) 与 [THIRD_PARTY_LICENSES/](THIRD_PARTY_LICENSES/)。

---
name: skydecker
description: Install SkyDecker, check desktop and model readiness, and wire SkyDecker MCP tools into Claude Code, Codex, Cursor, or OpenCode without changing existing provider settings.
---

# SkyDecker Setup and MCP Integration

Install the single-binary `skydecker` runtime, verify host readiness with `skydecker doctor --json`, and print a non-destructive stdio MCP configuration for your coding agent host.

## 1. Install the binary

Choose the command for the user's operating system:

- **Linux or macOS**:
  ```sh
  curl -fsSL https://raw.githubusercontent.com/EagleFandel/SkyDecker/main/scripts/install.sh | sh
  ```
- **Windows (PowerShell)**:
  ```powershell
  irm https://raw.githubusercontent.com/EagleFandel/SkyDecker/main/scripts/install.ps1 | iex
  ```
- **From source with Cargo**:
  ```sh
  cargo install --locked --git https://github.com/EagleFandel/SkyDecker
  ```

After installation, ensure the install directory (`~/.local/bin` on Linux/macOS, `%LOCALAPPDATA%\SkyDecker\bin` on Windows) is in `PATH`.

## 2. Check readiness

Run the JSON diagnostic check first so you can parse missing dependencies directly:

```sh
skydecker doctor --json
```

If any check fails, run the single-line `fix` command returned in that check entry (for example, installing `alsa-utils` for voice on Linux, or saving API keys to `~/.config/skydecker/env` with `chmod 600` rather than storing credentials in git or shell history).

## 3. Connect SkyDecker as an MCP server (non-destructive)

Print the resolved local MCP snippet with the canonical binary path:

```sh
skydecker mcp --print-config
```

This outputs OpenCode's `mcp.servers.skydecker` JSON structure directly and shows the exact resolved executable path (`["/abs/path/to/skydecker", "mcp"]`). Add only the `"skydecker"` entry to your target host config:

- **OpenCode**: paste the printed `"skydecker"` entry under `"mcp": { "servers": ... }`
- **Claude Code (`.mcp.json`) / Cursor (`.cursor/mcp.json`)**: `"mcpServers": { "skydecker": { "command": "<printed_binary_path>", "args": ["mcp"] } }`
- **Codex (`~/.codex/config.toml`)**: `[mcp_servers.skydecker]` with `command = "<printed_binary_path>"` and `args = ["mcp"]`

Rules when editing host configs:
- Keep existing providers, models, and credentials untouched.
- Never overwrite global environment variables such as `ANTHROPIC_BASE_URL` or `OPENAI_BASE_URL`.
- Quote or array-encode the resolved binary path so directories containing spaces work cleanly.

## 4. Common workflows and safety behavior

- Interactive voice + screen session (uses Gemini Live if `GEMINI_API_KEY` is set): `skydecker run`
- Typed session without audio (uses DeepSeek if `DEEPSEEK_API_KEY` is set): `skydecker run --text-only`
- Custom model routes (including DeepSeek reasoning, local actions, or gateway routing): `skydecker run --config skydecker.example.toml`
- Capture and model benchmarks: `skydecker bench --output runs/bench --json`

SkyDecker pauses immediately when physical mouse or keyboard input crosses the deadband, stops on double-Escape or clicking `Stop`, and blocks destructive actions (`Confirm action?`) until a user clicks `Confirm` on the desktop overlay.

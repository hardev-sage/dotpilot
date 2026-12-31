# DotPilot

A fast, local-first Rust CLI for Linux dotfile management and explicit work-time tracking.

DotPilot helps you track configuration paths, capture timestamped snapshots, compare directories, validate syntax, audit configs, and measure maintenance time without background daemons or cloud accounts.

## Core Principles

- **Lightweight:** Single native Rust binary with no Electron runtime, background service, or database server.
- **Local-first:** Stores state and snapshots under `~/.local/share/dotpilot/` (respecting `XDG_DATA_HOME`) with zero telemetry.
- **Explicit control:** Timers run only when started and stopped by you; read-only commands never alter user files.
- **Guarded changes:** Restorations preview diffs, require confirmation (`--yes` skips the prompt only), take a fresh safety snapshot first, and verify parent directories are not symlinks.

## Requirements

- Linux with Rust and Cargo (`1.75+` recommended)
- Optional host validators for `dotpilot validate`: `python3` (`3.11+` for TOML via `tomllib`, plus JSON and INI/desktop), `bash`, `luac`, `yamllint`, and `systemd-analyze`

## Installation

Build and install from source:

    git clone https://github.com
    cd dotpilot
    cargo install --path .

Ensure `~/.cargo/bin` is in your `PATH`, then verify:

    dotpilot --version
    dotpilot --help

## Quick Start

    dotpilot init
    dotpilot track ~/.config/waybar
    dotpilot track ~/.config/kitty --name terminal
    dotpilot status
    dotpilot time start waybar
    dotpilot time stop
    dotpilot time report
## Command Reference

### General & profile commands

| Command | Description |
| --- | --- |
| `dotpilot init` | Initialize local application storage |
| `dotpilot track <path> [--name <name>]` | Register a configuration path with an optional alias |
| `dotpilot status` | Display tracked configurations and path availability |
| `dotpilot profile <subcommand>` | Manage named groups (`create`, `list`, `show`, `add`, `remove`, `delete`) |
| `dotpilot doctor` | Run read-only diagnostics for missing targets or broken symlinks |

### Time-tracking & history commands

| Command | Description |
| --- | --- |
| `dotpilot time start <name>` | Start an explicit working-time session |
| `dotpilot time stop` | Stop the active session and persist duration |
| `dotpilot time report` | Display accumulated tracked time per configuration |
| `dotpilot history [--limit N]` | View chronological timeline of snapshots and work sessions |

### Snapshot, comparison & analysis commands

| Command | Description |
| --- | --- |
| `dotpilot snapshot` | Capture a timestamped snapshot of tracked configurations |
| `dotpilot snapshots` | List saved snapshots |
| `dotpilot diff <snapshot>` | Compare a saved snapshot against current configurations |
| `dotpilot diff-paths <src> <dst>` | Compare any two files or directories without modifying them |
| `dotpilot restore <snapshot> [--yes]` | Preview and restore a snapshot with safety backup and rollback |
| `dotpilot audit [target]` | Run read-only static security and performance checks |
| `dotpilot validate <target>` | Validate JSON, TOML, INI/desktop, shell, Lua, YAML, and systemd files |

## Safety, Auditing & Validation

- **Guarded Restoration:** `restore` previews diffs, requires explicit confirmation (`recover` or `--yes`), creates a fresh safety snapshot first, stages each entry, guards against symlinked parent directories, preserves symlinks without dereferencing external targets, and attempts per-entry rollback on failure.
- **Static Auditing:** `audit` inspects configuration trees read-only for security risks (hardcoded secrets, `eval`, piped `curl` / `wget` execution, unquoted variables, privileged commands) and performance issues (sub-second polling, unbounded loops, heavy startup commands).
- **Native Validation:** `validate` uses an extensible format analyzer registry for JSON, TOML, INI/desktop, Shell, Lua, YAML, and systemd units relying on host tools (`python3` 3.11+ for TOML, `bash`, `luac`, `yamllint`, `systemd-analyze`) with bounded, concise diagnostics.

## Data Storage & Privacy

Application state and snapshots are stored locally in `~/.local/share/dotpilot/` (respecting `XDG_DATA_HOME`). DotPilot has zero telemetry, zero background daemons, and never modifies user configurations except during an explicit `restore` operation.

## Development & Testing

Built with a minimal 7-crate Rust dependency set (`anyhow`, `chrono`, `clap`, `dirs`, `serde`, `serde_json`, `similar`). Run the full suite of 28 unit tests and 4 end-to-end CLI integration tests with:

    cargo test

## Project Status & License

Current version `0.1.0` with all core configuration management, time-tracking, safety, auditing, and validation workflows implemented and verified. Remaining post-0.1 work focuses on release packaging (AUR `PKGBUILD` / `cargo-deb`) and optional shell completions. See `PROJECT_STATUS.md` for details.

Licensed under the MIT License. See `LICENSE`.

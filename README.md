# DotPilot

**A lightweight, local-first CLI companion for Linux configuration management and explicit work-time tracking.**

DotPilot helps you track dotfiles across your Linux system, time your configuration sessions without background daemons, capture timestamped snapshots, preview unified diffs, safely restore previous states, and validate or audit configuration trees—all from a single native Rust binary.

---

## Key Features

- **Configuration Tracking & Profiles:** Register files or nested directories (`~/.config/waybar`, `~/.config/hypr`, `~/.bashrc`, etc.) with optional aliases and group them into named profiles.
- **Explicit Work-Time Tracking:** Start and stop named sessions from any terminal with persistent state, per-configuration duration reports, and a unified chronological `history` timeline.
- **Timestamped Snapshots & Unified Diffs:** Capture point-in-time snapshots of tracked configurations, compare snapshots against live files (`diff`), or compare any two arbitrary paths (`diff-paths`).
- **Guarded Restoration:** Preview changes before applying, require explicit confirmation (`restore` or `--yes`), capture a fresh safety backup first, stage replacements, guard against symlinked parent directories, and roll back per-entry failures.
- **Read-Only Diagnostics & Static Auditing:** Check tracked targets for missing paths or broken symlinks (`doctor`), and scan configs for security risks (hardcoded secrets, `eval`, piped remote execution, unquoted variables) and performance issues (sub-second polling, unbounded loops).
- **Extensible Native Validation:** Validate JSON, TOML, INI/desktop entries, Shell, Lua, YAML, and systemd unit files using host tools with bounded, single-line diagnostics.
- **Zero-Overhead Design:** No background daemon, no filesystem watchers, no database server, and `NO_COLOR`-aware terminal output.

---

## Requirements

- **OS:** Linux (tested on Arch Linux and systemd-based distributions)
- **Build Toolchain:** Rust (`rustc` + `cargo` 1.75+)
- **Optional Host Validators** (only needed for `dotpilot validate` on matching file types):
  - `python3` (3.11+ recommended for native `tomllib` TOML support; standard library covers JSON and INI/desktop files)
  - `bash` (`-n` syntax checks for `.sh` / `.bash`)
  - `luac` (`-p` bytecode syntax checks for `.lua`)
  - `yamllint` (lint checks for `.yaml` / `.yml`)
  - `systemd-analyze` (`verify` checks for `.service`, `.timer`, `.socket`, etc.)

---

## Installation

### Option 1: Install directly with Cargo (Recommended)

    git clone https://github.com
    cd dotpilot
    cargo install --path .

Ensure `~/.cargo/bin` is in your `PATH`, then verify:

    dotpilot --version
    dotpilot --help

### Option 2: Build a standalone release binary

    git clone https://github.com
    cd dotpilot
    cargo build --release
    install -Dm755 target/release/dotpilot ~/.local/bin/dotpilot

---

## Quick Start Guide

1. **Initialize local storage** (creates `~/.local/share/dotpilot/state.json`):

       dotpilot init

2. **Track your configuration directories or files:**

       dotpilot track ~/.config/waybar
       dotpilot track ~/.config/kitty --name terminal
       dotpilot track ~/.bashrc --name bashrc

3. **Verify tracked paths and health:**

       dotpilot status
       dotpilot doctor

4. **Track a configuration editing session:**

       dotpilot time start waybar
       # ... edit your waybar config ...
       dotpilot time stop
       dotpilot time report

5. **Snapshot, inspect changes, and restore safely:**

       dotpilot snapshot
       dotpilot diff latest
       dotpilot restore latest

---

## Command Reference

### Core & Profile Commands

| Command | Description |
| --- | --- |
| `dotpilot init` | Initialize local state storage under `$XDG_DATA_HOME/dotpilot` |
| `dotpilot track <path> [--name <alias>]` | Register a file or directory for tracking |
| `dotpilot status` | List all registered configurations and whether their paths exist |
| `dotpilot doctor` | Run read-only health checks for missing targets, broken symlinks, or special files |
| `dotpilot profile create <name>` | Create a named configuration profile |
| `dotpilot profile list` | List all configured profiles |
| `dotpilot profile show <name>` | Display members and path status for a profile |
| `dotpilot profile add <profile> <config>` | Add a tracked configuration to a profile |
| `dotpilot profile remove <profile> <config>` | Remove a tracked configuration from a profile |
| `dotpilot profile delete <name>` | Delete a profile without deleting tracked configs |

### Time-Tracking & History Commands

| Command | Description |
| --- | --- |
| `dotpilot time start <name>` | Start a persistent working-time session for a tracked configuration |
| `dotpilot time stop` | Stop the active session and record its elapsed duration |
| `dotpilot time report` | Display total accumulated time per tracked configuration |
| `dotpilot history [--limit <N>]` | Show a newest-first timeline of snapshots and completed work sessions |

### Snapshot, Diff, Audit & Validation Commands

| Command | Description |
| --- | --- |
| `dotpilot snapshot` | Capture a timestamped snapshot of all available tracked configurations |
| `dotpilot snapshots` | List all saved snapshots with timestamps and entry counts |
| `dotpilot diff <snapshot>` | Compare a saved snapshot (`latest` or ID) against live configurations |
| `dotpilot diff-paths <source> <target>` | Compare any two files or directories directly without modifying them |
| `dotpilot restore <snapshot> [--yes]` | Preview diffs, capture a safety snapshot, and restore saved files |
| `dotpilot audit [target] [--profile <mode>]` | Run static security and performance checks (`balanced`, `security`, `lightweight`) |
| `dotpilot validate <target>` | Run native syntax/lint checks on supported files or directories |

---

## Safety & Architecture Invariants

- **Strict Read-Only Inspection:** `status`, `doctor`, `snapshots`, `history`, `diff`, `diff-paths`, `audit`, and `validate` never modify user files.
- **No Shell Execution:** External validators are invoked directly via process argument arrays (`std::process::Command`) with zero shell interpolation.
- **Symlink-Safe Traversal & Restoration:** Directory walks inspect `symlink_metadata` without following symlinks into external trees. During `restore`, symlinks are recreated as symlinks rather than dereferenced, parent directories are verified not to be symlinks, and each entry is staged before atomic replacement with rollback support.
- **Local-First Storage & Privacy:** State and snapshots live strictly in `~/.local/share/dotpilot/` (or `$XDG_DATA_HOME/dotpilot/`). Zero telemetry, zero network calls, and zero background services.

---

## Development & Testing

Built with a minimal 7-crate dependency set (`anyhow`, `chrono`, `clap`, `dirs`, `serde`, `serde_json`, `similar`).

    cargo fmt
    cargo test
    cargo build --release

The test suite includes **28 unit tests** and **4 end-to-end CLI integration tests** running in isolated `XDG_DATA_HOME` sandboxes.

---

## License

MIT License — see `LICENSE` for details.

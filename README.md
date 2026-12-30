# DotPilot

A lightweight, Rust-powered dotfiles companion for Linux.

DotPilot helps you register configuration files and directories,
track time spent working on them, and eventually manage snapshots,
diffs and safe restoration.

## Current features

- Local initialization
- Dotfile and configuration path registration
- Tracked-path status
- Persistent, explicit time tracking
- Per-configuration time reports

## Build

```bash
cargo build --release
```

## Usage

```bash
dotpilot init
dotpilot track ~/.config/waybar
dotpilot status

dotpilot time start waybar
dotpilot time stop
dotpilot time report
```

## Data storage

DotPilot stores its state locally under:

`~/.local/share/dotpilot/state.json`

No daemon, telemetry, or background filesystem monitoring.

## Project status

Early development: v0.1.0.

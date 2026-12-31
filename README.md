# DotPilot

**A lightweight, local-first dotfiles companion for Linux.**

DotPilot is a command-line utility written in Rust that helps you keep track of your configuration files and the time you spend working on them.

Your dotfiles shape your Linux environment. They contain your shell configuration, terminal preferences, window manager settings, desktop customizations and much more.

DotPilot aims to make working with these configurations easier without introducing a heavyweight application, background service or unnecessary complexity.

> Small binary. Local data. Explicit control.

---

## Table of Contents

- [Why DotPilot?](#why-dotpilot)
- [Design Philosophy](#design-philosophy)
- [Current Features](#current-features)
- [Requirements](#requirements)
- [Installation](#installation)
- [Getting Started](#getting-started)
- [Command Reference](#command-reference)
- [Time Tracking](#time-tracking)
- [Data Storage](#data-storage)
- [Privacy](#privacy)
- [Development](#development)
- [Roadmap](#roadmap)
- [Project Status](#project-status)
- [Contributing](#contributing)

---

## Why DotPilot?

Linux users frequently modify configuration files across multiple directories.

Examples include:

- `~/.config/waybar`
- `~/.config/hypr`
- `~/.config/kitty`
- `~/.config/alacritty`
- `~/.bashrc`
- `~/.zshrc`

As a configuration setup grows, it can become difficult to keep track of individual configurations and understand how much time goes into maintaining them.

DotPilot provides a simple starting point:

1. Register the configurations you care about.
2. Check which registered paths are available.
3. Start a timer when you begin working on a configuration.
4. Stop the timer when you're finished.
5. Review your accumulated working time.

DotPilot is intended to be a small companion to your existing Linux workflow, not a replacement for Git or your editor.

---

## Design Philosophy

DotPilot follows a few core principles.

### 1. Lightweight by default

- Written in Rust.
- Native command-line interface.
- No Electron or browser runtime.
- No background daemon.
- No continuously running filesystem monitor.
- No unnecessary database infrastructure.

### 2. Local-first

Application state is stored on the user's machine.

Normal DotPilot commands do not require an internet connection.

### 3. Explicit user control

DotPilot does not silently monitor editing activity.

Time tracking starts and stops only when requested by the user.

### 4. Simplicity over complexity

The project prioritizes straightforward commands, readable implementation and minimal dependencies.

### 5. Safety

Future configuration-management operations will prioritize backups and explicit confirmation before changing existing files.

---

## Current Features

The initial implementation includes:

| Feature | Status |
|---|---|
| Local initialization | Implemented |
| Configuration registration | Implemented |
| Custom configuration names | Implemented |
| Tracked configuration status | Implemented |
| Persistent time tracking | Implemented |
| Per-configuration time reports | Implemented |
| Configuration snapshots | Implemented |
| Snapshot comparison | Implemented |
| Safe restoration | Implemented |
| Configuration profiles | Implemented |
| Configuration diagnostics | Implemented |
| Chronological activity history | Implemented |
| Read-only configuration auditing | Implemented |
| Native configuration validation | Implemented |

---

## Requirements

- Linux
- Rust toolchain
- Cargo

The project is developed with lightweight Linux environments in mind and is particularly suitable for systems where minimizing background resource usage matters.

---

## Installation

### Build from source

Clone the repository:

```bash
git clone https://github.com/hardev-sage/dotpilot.git
cd dotpilot
```

Build the optimized release executable:

```bash
cargo build --release
```

The executable will be available at:

```text
target/release/dotpilot
```

### Install using Cargo

Alternatively, install DotPilot into Cargo's binary directory:

```bash
cargo install --path .
```

Make sure `~/.cargo/bin` is included in your `PATH`.

Verify the installation:

```bash
dotpilot --version
dotpilot --help
```

---

## Getting Started

### 1. Initialize DotPilot

```bash
dotpilot init
```

This creates the local application data directory and initializes its state file if it does not already exist.

### 2. Register a configuration

```bash
dotpilot track ~/.config/waybar
```

DotPilot resolves the supplied path and registers it under its directory name.

You can also specify a custom name:

```bash
dotpilot track ~/.config/kitty --name terminal
```

### 3. View registered configurations

```bash
dotpilot status
```

The status command displays registered configuration names, their paths and whether those paths currently exist.

### 4. Start working-time tracking

```bash
dotpilot time start waybar
```

### 5. Stop tracking

```bash
dotpilot time stop
```

### 6. View your time report

```bash
dotpilot time report
```

---

## Command Reference

### General commands

| Command | Description |
|---|---|
| `dotpilot --help` | Display available commands |
| `dotpilot --version` | Display the installed version |
| `dotpilot init` | Initialize local application storage |
| `dotpilot track <path>` | Register a configuration path |
| `dotpilot track <path> --name <name>` | Register using a custom name |
| `dotpilot status` | Display tracked configurations |

### Time-tracking commands

| Command | Description |
|---|---|
| `dotpilot time start <name>` | Start a tracking session |
| `dotpilot time stop` | Stop the active session |
| `dotpilot time report` | Display accumulated tracked time |

### Configuration management & analysis commands

| Command | Description |
| --- | --- |
| `dotpilot snapshot` | Capture a timestamped snapshot of tracked configurations |
| `dotpilot snapshots` | List saved snapshots |
| `dotpilot diff <snapshot>` | Compare a saved snapshot against current configurations |
| `dotpilot diff-paths <src> <dst>` | Compare any two files or directories without modifying them |
| `dotpilot restore <snapshot> [--yes]` | Preview and restore a snapshot with safety backup |
| `dotpilot profile <subcommand>` | Manage named configuration groups (`create`, `list`, `show`, `add`, `remove`, `delete`) |
| `dotpilot doctor` | Inspect tracked paths for missing targets or broken symlinks |
| `dotpilot history [--limit N]` | View chronological timeline of snapshots and work sessions |
| `dotpilot audit [target]` | Run read-only static security and performance checks |
| `dotpilot validate <target>` | Validate JSON, TOML, INI/desktop, shell, Lua, YAML, and systemd configs |

Only one timer can be active at a time.

A configuration must be registered before its timer can be started.

---

## Time Tracking

Time tracking is one of DotPilot's defining features.

Rather than attempting to detect editing activity or monitor applications, DotPilot uses explicit sessions.

A typical workflow looks like this:

```text
Start working on Waybar
        |
        v
dotpilot time start waybar
        |
        v
Work on configuration files
        |
        v
dotpilot time stop
        |
        v
Session saved locally
        |
        v
dotpilot time report
```

Each completed session records:

- Configuration name
- Session start timestamp
- Session end timestamp
- Session duration in seconds

The timer state is persisted locally, allowing a session to continue across separate terminal invocations.

The current implementation measures elapsed wall-clock time between the start and stop commands. It does not claim to measure active keyboard or editing time.

---

## Data Storage

DotPilot stores application data in:

```text
~/.local/share/dotpilot/
```

The current state file is:

```text
~/.local/share/dotpilot/state.json
```

The state is stored as human-readable JSON.

This includes registered configuration paths, completed tracking sessions and any currently active session.

The data directory is separate from the user's actual configuration directories.

Removing DotPilot's application data does not form part of normal operation and should only be done after backing up any tracking history you want to preserve.

---

## Privacy

DotPilot is designed to operate locally.

Current privacy characteristics:

- No telemetry.
- No analytics collection.
- No account requirement.
- No automatic uploads.
- No background activity monitoring.
- No automatic modification of registered configurations.

Normal commands operate on local application state and explicitly supplied configuration paths.

The GitHub repository is used for source-code distribution and development, not as a destination for personal configuration data.

---

## Development

### Clone the repository

```bash
git clone https://github.com/hardev-sage/dotpilot.git
cd dotpilot
```

### Check compilation

```bash
cargo check
```

### Format the code

```bash
cargo fmt
```

### Run tests

```bash
cargo test
```

### Build a release binary

```bash
cargo build --release
```

### Run directly during development

```bash
cargo run -- --help
```

The project currently uses a small Rust dependency set:

- `clap` for command-line argument parsing.
- `serde` for serialization and deserialization.
- `serde_json` for local JSON storage.
- `anyhow` for error handling.
- `chrono` for timestamps.
- `dirs` for locating application data directories.

---

## Roadmap

DotPilot is being developed incrementally.

### Configuration management

- [x] Snapshot registered configurations.
- [x] List existing snapshots.
- [x] Compare current configurations against snapshots.
- [x] Restore a selected snapshot.
- [x] Create safety backups before restoration.

### Time tracking improvements

- [x] Session history.
- [ ] Daily and weekly reports.
- [ ] Per-configuration statistics.
- [ ] Better handling and recovery of interrupted sessions.
- [ ] Export time reports.

### Developer experience

- [x] Improved command output.
- [ ] Shell completion.
- [x] Native configuration validation.
- [x] Expanded automated unit tests.
- [ ] Performance benchmarks on low-resource hardware.

Features will be added only when they provide meaningful value without compromising the project's lightweight design.

---

## Project Status

DotPilot is in active early development.

The current implementation includes configuration tracking, persistent time tracking,
snapshots and restoration, profiles, diagnostics, static auditing, activity history
and native configuration validation.

The project is not yet a stable 1.0 release. Interfaces and internal implementation
may evolve as development continues.

---

## Contributing

Contributions, bug reports and thoughtful suggestions are welcome.

When contributing, please prioritize:

- Small and focused changes.
- Clear error messages.
- Reliable local data handling.
- Minimal dependencies.
- Tests for new functionality.
- Compatibility with lightweight Linux systems.

---



## Snapshot restoration

DotPilot can restore tracked configurations from previously created snapshots.

Before restoration, DotPilot:

- Validates the snapshot entries and tracked destination paths.
- Displays a detailed comparison of saved and current configurations.
- Requests explicit confirmation (`restore`) unless `--yes` is supplied.
- Creates a fresh safety snapshot of the current configurations.
- Stages each restored entry before replacing its destination.
- Attempts to roll back an individual replacement if installation fails.

Usage:

```bash
# Preview and restore a saved snapshot
dotpilot restore <snapshot>

# Restore without the interactive confirmation
dotpilot restore <snapshot> --yes

# Restore the most recent snapshot
dotpilot restore latest
```

The `--yes` option skips interactive confirmation, but does not skip safety snapshot creation.

**Recovery note:** Each individual replacement has rollback protection. A restoration involving multiple tracked configurations is not currently an all-or-nothing transaction. If a later replacement fails, earlier successful replacements may remain in place. The safety snapshot is retained for recovery.

## Testing

The project includes tests for:

- Text and binary snapshot differences.
- Added and removed files.
- Nested configuration files.
- File permission changes.
- Symbolic link target changes and safe traversal.
- Successful configuration replacement.
- Restore staging and destination failure handling.

Run the test suite with:

```bash
cargo test
```

## License

DotPilot is licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Configuration diagnostics

Run the read-only Doctor command to inspect tracked configuration paths:

    dotpilot doctor

Doctor checks tracked files and directories for missing or inaccessible
paths, broken symlinks, and unsupported filesystem objects. It reports
healthy paths and issues in a summary. It does not modify or repair
configurations.

## Activity history

View a chronological timeline of saved snapshots and completed configuration
work sessions:

    dotpilot history

Limit the number of displayed events:

    dotpilot history --limit 10

History combines existing snapshot manifests and completed work sessions.
Events are displayed newest first. No additional tracking service or database
is required.

## Terminal experience

DotPilot uses a lightweight, dependency-free terminal presentation layer.
Interactive terminals receive coloured status indicators and section headings.
Colour is automatically disabled when output is redirected or the `NO_COLOR`
environment variable is set.

The presentation layer does not modify the user's shell prompt or shell
configuration.

## Development Status

**Current version:** 0.1.0
**Current milestone:** Validation reliability and broader configuration coverage

### Implemented

- Core CLI, local state and configuration tracking.
- Time tracking and chronological activity history.
- Snapshot creation, comparison and guarded restoration.
- Configuration profiles.
- Read-only diagnostics and static configuration auditing.
- Native validation for JSON, TOML, INI/desktop, shell, Lua, YAML and systemd unit files.
- Validator diagnostics with bounded output.

### Implemented (recent additions)

- Extensible format analyzer registry with INI/desktop file support.
- End-to-end CLI integration tests using isolated `XDG_DATA_HOME` sandboxes.
- Arbitrary file and directory comparison (`dotpilot diff-paths`).
- Symbolic-link preservation and parent-symlink guards during restoration.
- Expanded static audit checks for hardcoded secrets, `eval`, and sub-second polling.

### Remaining work

- Release packaging (`cargo deb` / AUR `PKGBUILD`) and 1.0.0 stabilization.

Validation depends on external tools available on the host. Unsupported formats and
missing validators are reported rather than treated as successfully validated.

Progress is tracked in `PROJECT_STATUS.md`. Completion estimates are planning
estimates, not measures of test coverage or release readiness.

## Configuration validation

Validate supported configuration files without modifying them:

    dotpilot validate ~/.config

The native validation engine currently supports JSON, TOML, INI/desktop, shell, Lua, YAML and systemd unit files.

Validation depends on host-installed tools such as python3 (3.11+ for TOML via tomllib), bash, luac, yamllint and systemd-analyze.
Missing validators are reported explicitly. Unsupported formats are not treated as validated.

Validator output is presented as bounded diagnostics.
YAML lint failures may include style issues as well as syntax errors.

Validation is read-only. Configuration files are not modified or executed.

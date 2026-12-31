
# DotPilot: Architecture & Engineering Guidelines

## 1. Project Overview

DotPilot is a lightweight, local-first Linux configuration and dotfiles management CLI written in Rust.

It helps users register configuration paths, inspect their availability, track time spent working on configurations, create snapshots, compare saved configurations against their current state, and restore previous configurations safely.

DotPilot is intended to complement existing Linux tools rather than replace Git, text editors, package managers, or desktop configuration utilities.

The project prioritizes reliability, explicit user control, predictable filesystem operations, and a minimal runtime footprint.

**Repository:** https://github.com/hardev-sage/dotpilot

**Current package version:** `0.1.0`

**Rust edition:** 2024

**License:** MIT

## 2. Design Philosophy

### 2.1 Lightweight by Default

DotPilot is a native Rust CLI.

The project must remain suitable for lightweight Linux systems and should not introduce unnecessary runtime requirements.

The following constraints apply:

- No Electron or browser-based runtime.
- No graphical desktop framework.
- No background daemon.
- No continuously running filesystem monitor.
- No unnecessary database infrastructure.
- No mandatory network connection.
- No unnecessary third-party dependencies.

The CLI should perform work only when explicitly invoked.

### 2.2 Local-First Operation

Application data belongs on the user's local machine.

Normal application operations must not require an account, remote service, or cloud connection.
❯ cd "$HOME/Projects/dotpilot" || exit 1

sed -i 's/[[:blank:]]*$//' PROJECT_STATUS.md
sed -i '/^## Remaining$/a\\' PROJECT_STATUS.md

echo "========== CHECK =========="
git diff --check
echo "Exit code: $?"

echo
echo "========== README DIFF =========="
git --no-pager diff -- README.md

echo
echo "========== TRACKER DIFF =========="
git --no-pager diff -- PROJECT_STATUS.md

echo
echo "========== STATUS =========="
git status -sb
========== CHECK ==========
Exit code: 0
❯ cd "$HOME/Projects/dotpilot" || exit 1

sed -i 's/[[:blank:]]*$//' PROJECT_STATUS.md
sed -i '/^## Remaining$/a\\' PROJECT_STATUS.md

echo "========== CHECK =========="
git diff --check
echo "Exit code: $?"

echo
echo "========== README DIFF =========="
git --no-pager diff -- README.md

echo
echo "========== TRACKER DIFF =========="
git --no-pager diff -- PROJECT_STATUS.md

echo
echo "========== STATUS =========="
git status -sb
========== CHECK ==========
Exit code: 0

========== README DIFF ==========
diff --git a/README.md b/README.md
index 0b35008..4665789 100644
--- a/README.md
+++ b/README.md
@@ -557,3 +557,18 @@ missing validators are reported rather than treated as successfully validated.
 
 Progress is tracked in `PROJECT_STATUS.md`. Completion estimates are planning
 estimates, not measures of test coverage or release readiness.
+## Configuration validation
+
+Validate supported configuration files without modifying them:
+
+    dotpilot validate ~/.config
+
+The native validation engine currently supports JSON, TOML, shell, Lua, YAML and systemd unit files.
+
+Validation depends on host-installed tools such as python3, bash, luac, yamllint and systemd-analyze.
+Missing validators are reported explicitly. Unsupported formats are not treated as validated.
+
+Validator output is presented as bounded diagnostics.
+YAML lint failures may include style issues as well as syntax errors.
+
+Validation is read-only. Configuration files are not modified or executed.

========== TRACKER DIFF ==========
diff --git a/PROJECT_STATUS.md b/PROJECT_STATUS.md
index da97a03..4484258 100644
--- a/PROJECT_STATUS.md
+++ b/PROJECT_STATUS.md
@@ -1,7 +1,7 @@
 # DotPilot Project Tracker
 
-**Version:** 0.1.0  
-**Estimated completion:** 40%  
+**Version:** 0.1.0
+**Estimated completion:** Not formally estimated
 **Active milestone:** Validation reliability and broader format coverage
 
 ## Completed
@@ -22,7 +22,6 @@
 
 ## Remaining
 
-- [x] Initial native configuration validation engine
 - [ ] Arbitrary file and directory comparison
 - [ ] Safe symbolic-link support
 - [ ] Extensible format analyzers

========== STATUS ==========
## master...origin/master
 M PROJECT_STATUS.md
 M README.md

dotpilot on  master [!] is 📦 v0.1.0 via 🦀 v1.101.0 
❯ 
========== README DIFF ==========
diff --git a/README.md b/README.md
index 0b35008..4665789 100644
--- a/README.md
+++ b/README.md
@@ -557,3 +557,18 @@ missing validators are reported rather than treated as successfully validated.
 
 Progress is tracked in `PROJECT_STATUS.md`. Completion estimates are planning
 estimates, not measures of test coverage or release readiness.
+## Configuration validation
+
+Validate supported configuration files without modifying them:
+
+    dotpilot validate ~/.config
+
+The native validation engine currently supports JSON, TOML, shell, Lua, YAML and systemd unit files.
+
+Validation depends on host-installed tools such as python3, bash, luac, yamllint and systemd-analyze.
+Missing validators are reported explicitly. Unsupported formats are not treated as validated.
+
+Validator output is presented as bounded diagnostics.
+YAML lint failures may include style issues as well as syntax errors.
+
+Validation is read-only. Configuration files are not modified or executed.

========== TRACKER DIFF ==========
diff --git a/PROJECT_STATUS.md b/PROJECT_STATUS.md
index da97a03..4484258 100644
--- a/PROJECT_STATUS.md
+++ b/PROJECT_STATUS.md
@@ -1,7 +1,7 @@
 # DotPilot Project Tracker
 
-**Version:** 0.1.0  
-**Estimated completion:** 40%  
+**Version:** 0.1.0
+**Estimated completion:** Not formally estimated
 **Active milestone:** Validation reliability and broader format coverage
 
 ## Completed
@@ -22,7 +22,6 @@
 
 ## Remaining
 
-- [x] Initial native configuration validation engine
 - [ ] Arbitrary file and directory comparison
 - [ ] Safe symbolic-link support
 - [ ] Extensible format analyzers

========== STATUS ==========
## master...origin/master
 M PROJECT_STATUS.md
 M README.md

dotpilot on  master [!] is 📦 v0.1.0 via 🦀 v1.101.0 
❯ 
Configuration contents, snapshots, and tracking history must remain local unless a future feature explicitly introduces an opt-in export or synchronization mechanism.

Remote services must never become a mandatory dependency for core functionality.

### 2.3 Explicit User Control

DotPilot must not silently monitor user activity or modify registered configurations.

The user explicitly decides when to:

- Register a configuration.
- Start or stop a time-tracking session.
- Create a snapshot.
- Restore a snapshot.
- Perform an operation that changes an existing configuration.

Inspection commands must remain read-only.

### 2.4 Predictable Behavior

Commands should have clear responsibilities and consistent output.

Errors must explain what failed and, where practical, identify the affected path or operation.

A failed operation must not be reported as successful.

Unsupported files and unavailable validators must be reported honestly.

### 2.5 Minimal Dependencies

The intended core dependency set is:

| Dependency | Responsibility |
|---|---|
| `clap` | CLI argument parsing and command definitions |
| `serde` | Serialization and deserialization |
| `serde_json` | Local JSON state and snapshot manifests |
| `anyhow` | Application-level error handling |
| `chrono` | UTC timestamps and elapsed-time calculations |
| `dirs` | Locating platform-specific application data directories |

**Current implementation exception:** `Cargo.toml` also includes `similar`, which provides unified text-diff rendering.

This dependency must remain documented. New dependencies should be introduced only when their benefits justify the additional maintenance and footprint.

Before adding a dependency, contributors should consider whether the required functionality can be implemented reliably using the Rust standard library or an existing dependency.

## 3. Core Safety Invariants

These rules are architectural requirements, not optional recommendations.

### 3.1 Read-Only Inspection

The following operations must not modify registered user configurations:

- `dotpilot status`
- `dotpilot doctor`
- `dotpilot snapshots`
- `dotpilot history`
- `dotpilot diff`
- `dotpilot audit`
- `dotpilot validate`

Inspection and analysis must not silently repair, rewrite, format, or delete configuration files.

Operations may update DotPilot's own application state when required by their documented purpose.

### 3.2 Never Execute Arbitrary Configuration Files

DotPilot must never execute arbitrary user configuration files as part of inspection, auditing, comparison, or validation.

Validation must invoke known validator programs with explicit arguments.

Examples in the current implementation include:

- `python3` for JSON and TOML parsing.
- `bash -n` for shell syntax checks.
- `luac -p` for Lua syntax checks.
- `yamllint` for YAML linting.
- `systemd-analyze verify` for systemd unit verification.

These tools are invoked directly through process APIs rather than through an interpolated shell command.

Adding a validator must not introduce arbitrary execution of the configuration being inspected.

### 3.3 Never Silently Modify User Dotfiles

Registering a path must not change its contents.

Creating snapshots must not change the source configuration.

Auditing and validation must not write to the inspected files.

Restoration is the explicit exception: it is a destructive operation that replaces registered configuration paths and therefore requires additional safeguards.

### 3.4 Safety Snapshot Before Restoration

Every restoration must create a fresh safety snapshot before replacing the current configurations.

The restoration workflow must:

1. Resolve and validate the requested snapshot.
2. Validate snapshot entries and tracked destination paths.
3. Reject mismatched original paths.
4. Display the intended restoration and a comparison preview.
5. Request explicit confirmation unless `--yes` is provided.
6. Create a safety snapshot.
7. Stage replacement entries before installing them.
8. Preserve recoverability if an individual replacement fails.

The `--yes` flag skips interactive confirmation only. It must never bypass safety snapshot creation or validation.

The current implementation protects individual replacements with temporary staging and backup paths.

**Important limitation:** Multi-configuration restoration is not currently an all-or-nothing transaction. If a later replacement fails, earlier successful replacements may remain installed. The safety snapshot is retained for recovery.

### 3.5 Safe Filesystem Traversal

Filesystem operations must distinguish between:

- Regular files.
- Directories.
- Symbolic links.
- Unsupported special filesystem objects.

Traversal must not follow symbolic links unintentionally.

Snapshot and comparison operations should preserve the distinction between a symbolic link and its target.

Unsupported filesystem objects must produce explicit errors or be skipped according to the operation's documented behavior.

## 4. Current Repository Architecture

### 4.1 Source Layout

The current implementation is concentrated in `src/main.rs`.

There is no separate `src/lib.rs` or established multi-module architecture in the current repository.

Conceptually, the ❯ cd "$HOME/Projects/dotpilot" || exit 1

sed -i 's/[[:blank:]]*$//' PROJECT_STATUS.md
sed -i '/^## Remaining$/a\\' PROJECT_STATUS.md

echo "========== CHECK =========="
git diff --check
echo "Exit code: $?"

echo
echo "========== README DIFF =========="
git --no-pager diff -- README.md

echo
echo "========== TRACKER DIFF =========="
git --no-pager diff -- PROJECT_STATUS.md

echo
echo "========== STATUS =========="
git status -sb
========== CHECK ==========
Exit code: 0

========== README DIFF ==========
diff --git a/README.md b/README.md
index 0b35008..4665789 100644
--- a/README.md
+++ b/README.md
@@ -557,3 +557,18 @@ missing validators are reported rather than treated as successfully validated.
 
 Progress is tracked in `PROJECT_STATUS.md`. Completion estimates are planning
 estimates, not measures of test coverage or release readiness.
+## Configuration validation
+
+Validate supported configuration files without modifying them:
+
+    dotpilot validate ~/.config
+
+The native validation engine currently supports JSON, TOML, shell, Lua, YAML and systemd unit files.
+
+Validation depends on host-installed tools such as python3, bash, luac, yamllint and systemd-analyze.
+Missing validators are reported explicitly. Unsupported formats are not treated as validated.
+
+Validator output is presented as bounded diagnostics.
+YAML lint failures may include style issues as well as syntax errors.
+
+Validation is read-only. Configuration files are not modified or executed.

========== TRACKER DIFF ==========
diff --git a/PROJECT_STATUS.md b/PROJECT_STATUS.md
index da97a03..4484258 100644
--- a/PROJECT_STATUS.md
+++ b/PROJECT_STATUS.md
@@ -1,7 +1,7 @@
 # DotPilot Project Tracker
 
-**Version:** 0.1.0  
-**Estimated completion:** 40%  
+**Version:** 0.1.0
+**Estimated completion:** Not formally estimated
 **Active milestone:** Validation reliability and broader format coverage
 
 ## Completed
@@ -22,7 +22,6 @@
 
 ## Remaining
 
-- [x] Initial native configuration validation engine
 - [ ] Arbitrary file and directory comparison
 - [ ] Safe symbolic-link support
 - [ ] Extensible format analyzers

========== STATUS ==========
## master...origin/master
 M PROJECT_STATUS.md
 M README.md

dotpilot on  master [!] is 📦 v0.1.0 via 🦀 v1.101.0 
❯ source file contains these responsibilities:

| Area | Responsibility |
|---|---|
| CLI definitions | `Cli`, `Command`, `ProfileCommand`, `TimeCommand` |
| Persistent state | `State`, `TrackedFile`, `Session`, `ActiveSession`, `Profile` |
| Storage | Data directory resolution, state loading, state saving |
| Configuration tracking | Registration and status reporting |
| Time tracking | Session start, stop, and reports |
| Snapshot management | Snapshot creation, manifests, listing |
| History | Combined snapshot and work-session timeline |
| Comparison | Tree traversal, file comparison, unified text diffs |
| Restoration | Snapshot validation, preview, safety snapshot, staged replacement |
| Diagnostics | Tracked-path inspection |
| Static auditing | Read-only configuration pattern analysis |
| Validation | Format detection, native validators, diagnostics |
| Terminal output | Lightweight terminal presentation |
| Tests | Inline `#[cfg(test)]` modules |

The current test modules are:

- `diff_tests`
- `validation_tests`
- `audit_tests`
- `profile_tests`

Some filesystem diagnostic and restoration tests are included in `diff_tests`.

### 4.2 Current Repository Structure

The current implementation is approximately:

```text
dotpilot/
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── PROJECT_STATUS.md
└── src/
    └── main.rs
```

This is a conceptual summary of the current core repository layout, not a promise that no additional repository files exist.

There is currently no standalone `tests/` directory.

Unit tests live alongside the implementation in `src/main.rs`.

As the project grows, extracting cohesive responsibilities into modules and introducing integration tests should be considered. Such refactoring must preserve existing behavior and should be justified by maintainability rather than performed for appearance alone.

## 5. Local Storage Architecture

### 5.1 Data Directory

On a typical Linux installation, DotPilot stores its application data in:

```text
~/.local/share/dotpilot/
```

The implementation obtains the platform-specific data directory through `dirs::data_dir()` and appends `dotpilot`.

The state file is:

```text
~/.local/share/dotpilot/state.json
```

The implementation therefore follows the platform's data-directory conventions rather than hardcoding the home directory.

### 5.2 State Schema

The current persistent state is represented by the following logical structure:

```text
State
├── tracked: Vec<TrackedFile>
├── sessions: Vec<Session>
├── active: Option<ActiveSession>
└── profiles: Vec<Profile>
```

#### TrackedFile

```json
{
  "name": "terminal",
  "path": "/home/user/.config/alacritty"
}
```

Stores a user-defined configuration name and its resolved filesystem path.

#### Session

```json
{
  "name": "terminal",
  "started_at": "2026-12-30T10:00:00Z",
  "ended_at": "2026-12-30T11:30:00Z",
  "seconds": 5400
}
```

Stores a completed time-tracking session.

#### ActiveSession

```json
{
  "name": "terminal",
  "started_at": "2026-12-30T10:00:00Z"
}
```

Stores the currently active time-tracking session, if one exists.

#### Profile

```json
{
  "name": "workstation",
  "entries": [
    "terminal",
    "waybar"
  ]
}
```

Stores a named collection of tracked configuration names.

### 5.3 State Persistence

State is serialized as readable JSON.

The current save implementation:

1. Resolves the state file location.
2. Creates the parent directory when necessary.
3. Serializes the state using pretty JSON.
4. Writes to `state.json.tmp`.
5. Renames the temporary file to `state.json`.

The `profiles` field uses a Serde default, allowing older state files without that field to deserialize.

There is currently no explicit schema-version field or general migration framework.

Changes to persistent structures must preserve compatibility with existing user data wherever possible.

### 5.4 Snapshot Storage

Snapshots are stored separately from the main state:

```text
~/.local/share/dotpilot/
├── state.json
└── snapshots/
    └── <snapshot-id>/
        ├── manifest.json
        └── entries/
            ├── 0000
            ├── 0001
            └── 0002
```

Each snapshot manifest records:

- Snapshot ID.
- Creation timestamp.
- Configuration name.
- Original configuration path.
- Relative path to the stored snapshot entry.

Snapshot entries are indexed independently of their original directory names.

Snapshot creation uses a temporary staging directory and publishes the completed snapshot through a directory rename.

This avoids exposing an incomplete snapshot as a completed one.

## 6. CLI Responsibilities

The current command structure is:

| Command | Responsibility |
|---|---|
| `init` | Initialize local application storage |
| `track` | Register a configuration path |
| `status` | Show registered configurations |
| `doctor` | Diagnose tracked paths |
| `snapshot` | Capture registered configurations |
| `snapshots` | List saved snapshots |
| `history` | Show snapshot and work-session events |
| `diff` | Compare a snapshot with current configurations |
| `restore` | Restore a selected snapshot |
| `audit` | Perform read-only static analysis |
| `validate` | Validate supported configuration formats |
| `profile` | Manage named configuration collections |
| `time` | Manage explicit work sessions |

Each command should remain focused on one responsibility.

New commands should use existing state and filesystem abstractions where appropriate instead of duplicating persistence logic.

## 7. Current Subsystem Behavior

### 7.1 Configuration Tracking

Tracking resolves the supplied path through filesystem canonicalization.

Duplicate names and duplicate resolved paths are rejected.

Registration changes DotPilot's local state but does not change the registered configuration.

### 7.2 Time Tracking

Time tracking is explicitly user-controlled.

Only one active session is supported at a time.

Completed sessions record UTC start and end timestamps and elapsed seconds.

The implementation measures wall-clock elapsed time. It does not measure keyboard activity, editor activity, or active screen time.

### 7.3 Snapshots

Snapshot creation captures all currently tracked configurations.

Regular files, directories, and symbolic links are handled separately.

On Unix, regular-file and directory permissions are preserved.

Unsupported special filesystem objects are rejected.

### 7.4 Comparison

Snapshot comparison supports:

- Added entries.
- Removed entries.
- Modified file contents.
- File permission changes.
- File-type changes.
- Symbolic-link target changes.
- Text unified diffs.
- Binary-change summaries.

Directory traversal does not follow symbolic links.

The `similar` dependency provides unified text-diff rendering.

### 7.5 Restoration

Restoration validates snapshot paths and tracked destinations before replacing configuration entries.

Each entry is staged before installation.

The existing destination is temporarily preserved to allow rollback if installation fails.

The overall multi-entry restoration process is not currently transactional.

### 7.6 Diagnostics

`doctor` inspects tracked paths and reports missing, inaccessible, broken-link, or unsupported paths.

It does not attempt automatic repair.

### 7.7 Static Auditing

The audit subsystem performs lexical, read-only analysis of configuration text.

It currently provides three profiles:

- `balanced`
- `security`
- `lightweight`

The implementation checks selected patterns involving potentially risky shell commands, permissions, path overrides, privileged commands, frequent polling, startup commands, and graphics effects.

Audit results are advisory.

They are not a complete security analysis, parser-based semantic analysis, or security certification.

Files above the configured one-megabyte audit limit, unreadable files, symbolic links, and unsupported objects are skipped according to the traversal rules.

### 7.8 Configuration Validation

The validation subsystem currently recognizes:

| Format | Validator |
|---|---|
| JSON | `python3` |
| TOML | `python3` with `tomllib` |
| Shell (`.sh`, `.bash`) | `bash -n` |
| Lua | `luac -p` |
| YAML (`.yaml`, `.yml`) | `yamllint` |
| Systemd unit files | `systemd-analyze verify` |

Validator availability depends on the host environment.

The current TOML implementation uses Python's standard-library `tomllib`, which requires Python 3.11 or newer.

Unsupported formats are explicitly reported.

Missing validators are reported rather than treated as successful validation.

YAML lint failures may indicate style problems as well as syntax problems.

Diagnostics are bounded to a maximum of 4096 bytes and 12 output lines, with a truncation indicator when necessary.

Validation traverses directories deterministically and skips symbolic links and unsupported filesystem objects.

The validation engine is native to DotPilot's CLI architecture, but its format coverage is not universal. It relies on host-installed validator programs.

## 8. Coding Standards

### 8.1 Language and Edition

- Use Rust.
- Maintain Rust edition 2024.
- Prefer stable Rust features.
- Keep the implementation compatible with supported Linux environments.

### 8.2 Readability

- Prefer straightforward functions with clear responsibilities.
- Use descriptive names.
- Avoid unnecessary abstractions.
- Avoid duplicated filesystem and state-handling logic.
- Keep CLI output understandable in both interactive and redirected environments.
- Respect `NO_COLOR`.

### 8.3 Dependencies

- Prefer the standard library.
- Reuse existing dependencies when appropriate.
- Avoid large frameworks and unnecessary runtime dependencies.
- Document the reason for every additional direct dependency.
- Update `Cargo.lock` when dependencies change.

### 8.4 Error Handling

Use `anyhow::Result` for application-level fallible operations.

Use contextual errors to identify the failed operation and relevant filesystem path.

Use `bail!` for invalid states and rejected operations.

Do not silently ignore errors that affect data integrity.

Best-effort cleanup may be used for temporary files, but cleanup failures must not conceal the original failure.

Avoid production `unwrap()` and `expect()` where an operation can fail due to user data, filesystem state, or host configuration.

### 8.5 Filesystem Safety

- Validate paths before destructive operations.
- Avoid following symbolic links unintentionally.
- Reject unsupported filesystem objects explicitly.
- Stage data before replacing existing entries.
- Preserve recovery information when operations fail.
- Do not assume that a successful individual replacement means a multi-entry operation is fully transactional.

### 8.6 Output

Terminal presentation must remain lightweight.

Respect redirected output and the `NO_COLOR` environment variable.

Do not make essential information dependent on color.

Errors and summaries should remain useful in ordinary terminal output and logs.

## 9. Testing Standards

Every new feature must include automated tests.

Run the complete test suite with:

```bash
cargo test
```

Before submitting changes, also run:

```bash
cargo fmt --check
cargo check
cargo build --release
```

### 9.1 Disposable Fixtures

Tests must use temporary directories and disposable fixture files.

Never use personal dotfiles, live desktop configuration directories, or real user application state as test targets.

Tests involving restoration must use isolated temporary destinations.

Tests must clean up temporary data after execution wherever practical.

### 9.2 Safety Regression Tests

Filesystem changes should include tests for:

- Missing source paths.
- Missing destination paths.
- Invalid snapshot entries.
- Symbolic-link behavior.
- Permission preservation.
- Failed staging.
- Failed replacement.
- Rollback behavior.
- Existing configuration preservation.

### 9.3 Validation Tests

Validation changes should cover:

- Supported format detection.
- Unsupported extensions.
- Valid configuration input.
- Invalid configuration input.
- Missing host validators.
- Diagnostic output.
- Diagnostic size limits.
- Read-only behavior.
- Directory traversal.
- Symbolic-link handling.

Tests that depend on optional host tools must account for their absence instead of assuming every development machine has every validator installed.

### 9.4 Regression Requirements

A feature is not complete merely because it compiles.

The expected process is:

1. Implement the feature.
2. Add relevant automated tests.
3. Run the complete test suite.
4. Inspect filesystem and error-handling behavior.
5. Verify that existing functionality remains intact.
6. Update relevant documentation.
7. Commit a focused change.

## 10. Architectural Evolution

The current implementation is intentionally small, but its growing size makes maintainability an important concern.

Future refactoring may introduce modules for:

- CLI definitions.
- Persistent state.
- Configuration tracking.
- Snapshots and restoration.
- Comparison.
- Diagnostics.
- Static auditing.
- Validation.
- Terminal presentation.

A modular architecture should be introduced when it improves separation of concerns, testing, or long-term maintenance.

Refactoring must not introduce unnecessary frameworks or alter established safety guarantees.

A future schema-versioning and migration mechanism should be considered before persistent state changes become more complex.

## 11. Non-Negotiable Engineering Rules

1. DotPilot remains a lightweight Rust CLI.
2. Core functionality remains local-first.
3. No background daemon or automatic activity monitor.
4. No arbitrary execution of configuration files.
5. Inspection and auditing remain read-only.
6. User configurations must never be silently modified.
7. Restoration must create a safety snapshot first.
8. Filesystem traversal must handle symbolic links deliberately.
9. Every feature must have automated tests.
10. Tests must use disposable fixtures.
11. Dependencies must remain minimal and justified.
12. Documentation must describe implemented behavior honestly.
13. Planned features must never be presented as completed functionality.

---

**End of architecture and engineering guidelines.**

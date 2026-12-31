
# DotPilot: Project Status & Engineering Roadmap

**Project:** DotPilot  
**Repository:** https://github.com/hardev-sage/dotpilot  
**Version:** 0.1.0  
**Estimated overall completion:** Approximately 50%  
**Active milestone:** Universal validation engine  
**Project phase:** Early development  
**License:** MIT

> Completion percentage is a planning estimate, not a measurement of test coverage, feature count, or release readiness. The estimate should be revised when the project scope or milestone definitions change.

---

## 1. Project Overview

DotPilot is a lightweight, local-first Linux dotfiles and configuration management CLI written in Rust.

The project aims to provide a dependable toolkit for tracking configuration files, recording work sessions, creating snapshots, comparing changes, restoring previous configurations, and inspecting configuration quality.

The project prioritizes:

- Low resource usage.
- Local-first storage.
- Explicit user control.
- Safe filesystem operations.
- Minimal dependencies.
- Clear CLI behavior.
- Automated regression testing.

DotPilot is not intended to become a heavyweight desktop application or background monitoring service.

## 2. Current Implementation Summary

The current repository contains a working Rust CLI with persistent local state and several functional subsystems.

| Subsystem | Current state |
|---|---|
| CLI foundation | Implemented |
| Local state storage | Implemented |
| Configuration registration | Implemented |
| Configuration status | Implemented |
| Time tracking | Implemented |
| Snapshot creation | Implemented |
| Snapshot listing | Implemented |
| Snapshot history | Implemented |
| Snapshot comparison | Implemented |
| Snapshot restoration | Implemented with per-entry recovery safeguards |
| Configuration profiles | Implemented |
| Path diagnostics | Implemented |
| Static configuration auditing | Implemented |
| Native configuration validation | Initial implementation complete |
| Validation diagnostics | Implemented with bounded output |
| Broad format coverage | Incomplete |
| Extensible analyzer architecture | Not implemented |
| Standalone integration-test suite | Not implemented |
| Release packaging | Not implemented |

## 3. Completed Functionality

### 3.1 Core CLI and Local Storage

- [x] Rust CLI using `clap`.
- [x] Command and subcommand structure.
- [x] Local application data directory.
- [x] JSON-based persistent state.
- [x] State loading and saving.
- [x] Contextual application errors.
- [x] Lightweight terminal presentation.
- [x] `NO_COLOR` and redirected-output handling.

### 3.2 Configuration Tracking

- [x] Register configuration files and directories.
- [x] Resolve registered paths.
- [x] Assign custom configuration names.
- [x] Reject duplicate names.
- [x] Reject duplicate resolved paths.
- [x] Display tracked configuration status.
- [x] Report missing tracked paths.

### 3.3 Time Tracking

- [x] Start a session for a tracked configuration.
- [x] Stop the active session.
- [x] Persist active-session state.
- [x] Record completed sessions.
- [x] Store UTC timestamps.
- [x] Calculate elapsed wall-clock time.
- [x] Generate accumulated per-configuration time reports.
- [x] Prevent multiple simultaneous active sessions.

### 3.4 Snapshot Management

- [x] Snapshot all registered configurations.
- [x] Store snapshot manifests.
- [x] Store configuration entries separately.
- [x] Generate timestamp-based snapshot identifiers.
- [x] Handle identifier collisions.
- [x] Stage snapshot creation before publishing.
- [x] List existing snapshots.
- [x] Preserve Unix permissions for copied files and directories.
- [x] Handle regular files, directories, and symbolic links.
- [x] Reject unsupported special filesystem objects.

### 3.5 Snapshot Comparison

- [x] Compare saved configurations against current configurations.
- [x] Detect added entries.
- [x] Detect removed entries.
- [x] Detect modified file contents.
- [x] Detect permission changes.
- [x] Detect file-type changes.
- [x] Detect symbolic-link target changes.
- [x] Generate unified text diffs.
- [x] Report binary changes.
- [x] Avoid following symbolic links during directory traversal.

The current comparison functionality operates on tracked configuration entries and their saved snapshot counterparts. Arbitrary user-selected source and destination paths are not yet exposed as a general-purpose comparison command.

### 3.6 Snapshot Restoration

- [x] Resolve snapshots by ID.
- [x] Resolve the latest snapshot.
- [x] Validate snapshot manifests.
- [x] Reject unsafe stored paths.
- [x] Verify tracked destination paths.
- [x] Reject original-path mismatches.
- [x] Display a restoration preview.
- [x] Display detailed configuration differences.
- [x] Require explicit confirmation by default.
- [x] Support `--yes`.
- [x] Create a safety snapshot before restoration.
- [x] Stage replacement entries.
- [x] Preserve existing entries temporarily.
- [x] Attempt rollback when an individual replacement fails.
- [x] Retain the safety snapshot after restoration.

**Known limitation:** Restoration is protected at the individual-entry level, not as a single multi-configuration transaction. If a later replacement fails, earlier replacements may already have succeeded. The safety snapshot remains available for recovery.

### 3.7 Configuration Profiles

- [x] Create profiles.
- [x] List profiles.
- [x] Display profile contents.
- [x] Add tracked configurations.
- [x] Remove tracked configurations.
- [x] Delete profiles.
- [x] Validate profile names.
- [x] Reject duplicate profile membership.
- [x] Preserve compatibility with older state files that do not contain the `profiles` field.

### 3.8 Diagnostics

- [x] Inspect tracked files.
- [x] Inspect tracked directories.
- [x] Detect missing or inaccessible paths.
- [x] Detect broken symbolic links.
- [x] Detect unsupported filesystem objects.
- [x] Report healthy configurations.
- [x] Summarize diagnostic results.
- [x] Keep diagnostic operations read-only.

### 3.9 Static Configuration Auditing

- [x] Read-only text-based auditing.
- [x] Balanced audit profile.
- [x] Security-oriented audit profile.
- [x] Lightweight/performance-oriented audit profile.
- [x] Detect selected risky shell patterns.
- [x] Detect potentially destructive commands.
- [x] Detect broad permission assignments.
- [x] Detect suspicious PATH replacement.
- [x] Detect privileged commands.
- [x] Detect selected frequent-polling patterns.
- [x] Detect selected graphics effects and animations.
- [x] Report findings with severity, line number, evidence, and recommendations.
- [x] Skip symbolic links and unsupported objects during traversal.
- [x] Limit the size of individual files considered by the audit.

Audit results are advisory. The implementation is a lightweight pattern-based analyzer, not a complete security engine or semantic configuration parser.

### 3.10 Activity History

- [x] Combine snapshot events and completed work sessions.
- [x] Sort events newest first.
- [x] Support a configurable history limit.
- [x] Use existing local state and snapshot manifests without introducing another database.

### 3.11 Automated Tests

- [x] Inline unit tests in `src/main.rs`.
- [x] Snapshot comparison tests.
- [x] Text and binary diff tests.
- [x] Nested-directory traversal tests.
- [x] Added and removed entry tests.
- [x] Permission-change tests.
- [x] Symbolic-link traversal tests.
- [x] Symbolic-link target comparison tests.
- [x] Restoration staging and failure tests.
- [x] Diagnostic path tests.
- [x] History ordering tests.
- [x] Static auditing tests.
- [x] Profile validation and membership tests.
- [x] Validation format-detection tests.
- [x] Validation diagnostics tests.

The current `src/main.rs` contains 32 inline `#[test]` annotations across four test modules.

There is currently no separate `tests/` integration-test directory.

---

## 4. Active Milestone: Universal Validation Engine

The validation engine is the current major development milestone.

Its objective is to make DotPilot capable of identifying and validating supported configuration formats through reliable, locally available validators without executing the configuration files themselves.

The engine must remain lightweight, safe, extensible, and honest about unavailable tools and unsupported formats.

### 4.1 Completed Milestone Work

- [x] Introduce native validation command.
- [x] Detect supported formats by file extension.
- [x] Validate JSON using Python.
- [x] Validate TOML using Python's `tomllib`.
- [x] Validate shell syntax using `bash -n`.
- [x] Validate Lua syntax using `luac -p`.
- [x] Validate YAML using `yamllint`.
- [x] Verify systemd unit files using `systemd-analyze verify`.
- [x] Report unsupported formats.
- [x] Report missing validators.
- [x] Recursively collect files from directory targets.
- [x] Traverse directories in deterministic order.
- [x] Skip symbolic links during validation traversal.
- [x] Skip unsupported filesystem objects.
- [x] Aggregate validation results.
- [x] Display valid, invalid, lint-failed, unsupported, unavailable, and skipped counts.
- [x] Capture validator standard output and standard error.
- [x] Bound diagnostic output to 4096 bytes and 12 lines.
- [x] Report diagnostic truncation.
- [x] Add regression tests for valid and invalid JSON.
- [x] Add shell syntax-error regression tests.
- [x] Test unsupported extensions.
- [x] Test diagnostic output limits.
- [x] Verify validation does not modify inspected files.

### 4.2 Partially Implemented

#### Format Coverage

The current engine recognizes six configuration families:

| Format | Current implementation | Remaining limitation |
|---|---|---|
| JSON | Python parser | Error presentation can be improved |
| TOML | Python `tomllib` | Requires Python 3.11 or newer |
| Shell | Bash syntax check | Does not perform semantic or runtime analysis |
| Lua | Lua compiler parser | Depends on `luac` availability |
| YAML | `yamllint` | Lint failures may be style-related |
| Systemd | `systemd-analyze verify` | Depends on host systemd tooling |

The engine is functional but does not yet provide universal format coverage.

#### Validator Discovery

The implementation checks whether validator executables are present in the host's `PATH`.

Further work is needed around:

- More reliable executable validation.
- Minimum supported tool versions.
- Clearer compatibility requirements.
- Consistent behavior across Linux distributions.
- More precise reporting of validator execution failures.

#### Diagnostic Quality

Diagnostic capture is implemented and bounded.

However, some validators can produce noisy output. JSON parsing, for example, currently invokes Python without a dedicated concise-error wrapper, which can produce a traceback.

The presentation layer should provide useful parser context without overwhelming the terminal.

#### Architecture

Validation logic currently lives inside `src/main.rs`.

The engine does not yet have a dedicated analyzer interface or registry.

A future design should make adding a format predictable without turning the CLI into a plugin framework or increasing dependency requirements unnecessarily.

### 4.3 Remaining Milestone Work

- [ ] Improve concise JSON and TOML diagnostics.
- [ ] Define and document minimum validator versions.
- [ ] Improve validator executable and capability detection.
- [ ] Expand supported configuration formats based on practical demand.
- [ ] Design a lightweight internal analyzer interface.
- [ ] Add portable tests for missing and available validators.
- [ ] Test validation across different host environments.
- [ ] Add stronger regression coverage for directory traversal.
- [ ] Document format-specific limitations.
- [ ] Verify that every validator remains read-only with respect to inspected configuration files.

### 4.4 Milestone Completion Criteria

The milestone should not be considered complete merely because additional extensions are recognized.

It is complete when:

1. Every supported format has a clearly defined validation method.
2. Missing tools are handled predictably.
3. Invalid files produce useful diagnostics.
4. Unsupported formats cannot be mistaken for valid ones.
5. Directory traversal behaves safely.
6. Validation never executes arbitrary configuration files.
7. Inspected configuration files remain unchanged.
8. Tests cover both successful and failed validation.
9. The implementation remains lightweight and maintainable.
10. Documentation accurately describes actual validator requirements.

---

## 5. Overall Roadmap

### 5.1 Configuration Management

- [x] Configuration tracking.
- [x] Snapshot creation.
- [x] Snapshot listing.
- [x] Snapshot history.
- [x] Snapshot comparison.
- [x] Snapshot restoration.
- [x] Pre-restoration safety snapshots.
- [x] Text and binary comparison.
- [x] Permission-change detection.
- [ ] General-purpose arbitrary file and directory comparison.
- [ ] Stronger symbolic-link safety guarantees.
- [ ] More comprehensive restoration transaction handling.

### 5.2 Time Tracking

- [x] Explicit session start.
- [x] Explicit session stop.
- [x] Persistent active sessions.
- [x] Accumulated reports.
- [x] Session history.
- [ ] Daily and weekly reports.
- [ ] Improved interrupted-session recovery.
- [ ] Exportable reports.
- [ ] More detailed per-configuration statistics.

### 5.3 Diagnostics and Analysis

- [x] Tracked-path diagnostics.
- [x] Read-only static auditing.
- [x] Balanced profile.
- [x] Security profile.
- [x] Lightweight profile.
- [ ] More comprehensive security checks.
- [ ] More comprehensive performance checks.
- [ ] Format-aware auditing where justified.
- [ ] Better false-positive control.
- [ ] Broader regression coverage.

### 5.4 Validation

- [x] Initial native validation engine.
- [x] Six configuration format families.
- [x] Validator availability reporting.
- [x] Unsupported-format reporting.
- [x] Bounded diagnostics.
- [ ] Improved diagnostic quality.
- [ ] Broader format coverage.
- [ ] Extensible analyzer architecture.
- [ ] Portable validator integration tests.

### 5.5 Developer Experience

- [x] Native CLI.
- [x] Contextual error handling.
- [x] Lightweight terminal presentation.
- [x] `NO_COLOR` support.
- [ ] Shell completion.
- [ ] More comprehensive CLI integration tests.
- [ ] Performance benchmarks.
- [ ] Better internal module separation.
- [ ] Persistent state schema versioning and migration strategy.

### 5.6 Release Engineering

- [ ] Define supported Linux environments.
- [ ] Establish release build verification.
- [ ] Establish a repeatable packaging workflow.
- [ ] Verify clean installation and upgrade behavior.
- [ ] Document backup and recovery procedures.
- [ ] Prepare a stable release checklist.
- [ ] Complete v1.0.0 readiness review.

---

## 6. Known Technical Debt

### 6.1 Large Main Source File

Most application logic, CLI definitions, storage types, filesystem operations, validators, and unit tests currently live in `src/main.rs`.

This is workable for the current implementation but creates a growing maintenance burden.

**Recommended direction:** extract cohesive responsibilities into small modules when the refactoring provides measurable benefits.

Avoid premature abstraction.

### 6.2 No Standalone Integration-Test Directory

The repository currently has inline unit tests but no dedicated integration-test suite.

This limits the amount of coverage around complete CLI workflows and interactions between subsystems.

**Recommended direction:** introduce disposable-fixture integration tests for initialization, tracking, snapshots, restoration, auditing, and validation.

### 6.3 Persistent State Has No Explicit Schema Version

The current JSON state uses Serde defaults for backward compatibility in selected fields.

There is no general schema-version or migration framework.

**Recommended direction:** establish a migration strategy before persistent structures become substantially more complex.

### 6.4 Validation Depends on Host Tools

The validation engine depends on external programs.

A successful build does not guarantee that all validation formats are available on a particular machine.

**Recommended direction:** document tool requirements, improve availability detection, and test behavior when validators are absent.

### 6.5 Validation Coverage Is Not Universal

The current six format families are a useful starting point, not universal configuration coverage.

The engine still needs better extensibility and broader test coverage.

### 6.6 Symbolic-Link Safety Is Partially Implemented

The current implementation preserves symbolic links during snapshot copying and avoids following them during comparison traversal.

This does not mean every possible symbolic-link restoration and filesystem edge case has been comprehensively covered.

**Recommended direction:** add focused security and regression tests before declaring symbolic-link handling complete.

### 6.7 Multi-Entry Restoration Is Not Transactional

Each replacement has staging and rollback protection, but the complete restoration of multiple configurations is not one atomic transaction.

**Recommended direction:** investigate recovery journaling or another explicit transaction strategy without compromising the lightweight design.

### 6.8 README Documentation Is Structurally Inconsistent

The current README contains overlapping documentation sections and an outdated table of contents.

Examples include:

- Both `Project Status` and `Development Status` describe project progress.
- Configuration validation appears in the feature summary and again in a dedicated section.
- Several later sections are absent from the original table of contents.
- The README dependency list names six dependencies, while `Cargo.toml` also contains `similar`.
- Some roadmap entries and status descriptions need reconciliation with the implementation.

**Recommended direction:** consolidate overlapping sections incrementally. Preserve useful documentation and avoid rewriting the README wholesale.

### 6.9 Dependency Documentation

The intended minimal dependency set contains six core dependencies.

The current manifest includes an additional direct dependency:

- `similar`: unified text diff generation.

This is a documented implementation requirement, but dependency additions should continue to be reviewed carefully.

---

## 7. Next Three Engineering Tasks

The following are the recommended immediate priorities.

### Priority 1: Improve Validator Reliability and Diagnostics

**Objective:** make existing validation behavior more predictable across different Linux environments.

Tasks:

- Replace noisy JSON traceback output with concise parser diagnostics.
- Document the Python 3.11 minimum requirement for TOML validation.
- Improve executable detection and validator failure reporting.
- Add tests for missing validators.
- Verify that validator failures cannot be mistaken for successful validation.

**Completion criteria:** all current formats have predictable success, failure, and unavailable states, with useful diagnostics.

### Priority 2: Design the Extensible Validation Architecture

**Objective:** allow new format validators without growing a monolithic validation function.

Tasks:

- Define a small internal analyzer abstraction.
- Separate format identification from validator execution.
- Keep host-tool discovery explicit.
- Preserve bounded diagnostics.
- Avoid introducing a heavyweight plugin framework.
- Add one additional practical format only after the abstraction is tested.

**Completion criteria:** new validators can be added without duplicating traversal, reporting, and diagnostic-handling logic.

### Priority 3: Add Portable Integration and Regression Tests

**Objective:** verify real command behavior rather than relying only on isolated helper tests.

Tasks:

- Introduce a dedicated `tests/` directory.
- Use disposable temporary application-data directories.
- Test initialization and state persistence.
- Test tracking and status reporting.
- Test snapshot creation, comparison, and restoration.
- Test cancellation and safety-snapshot behavior.
- Test validation with present and absent host tools.
- Verify that read-only operations preserve fixture contents.

**Completion criteria:** complete CLI workflows are covered by automated tests and can run without touching personal configuration directories.

---

## 8. Engineering Rules

All future work must follow these principles:

1. Every feature must work before it is marked complete.
2. Every feature must include automated tests.
3. Tests must use disposable fixtures.
4. Personal dotfiles must never be used as test targets.
5. Inspection and auditing must remain read-only.
6. Configuration files must never be silently modified.
7. Restoration must create a safety snapshot before replacement.
8. No arbitrary configuration execution.
9. No unnecessary dependencies.
10. No background daemon or automatic monitoring.
11. No unsupported claims about format coverage or security.
12. Documentation must reflect the actual codebase.
13. Commit focused, verified changes.
14. Update this tracker when milestone status genuinely changes.

## 9. Development Commands

Run the following commands from the repository root.

Check compilation:

```bash
cargo check
```

Format the source:

```bash
cargo fmt
```

Verify formatting:

```bash
cargo fmt --check
```

Run automated tests:

```bash
cargo test
```

Build the optimized executable:

```bash
cargo build --release
```

Inspect the CLI:

```bash
cargo run -- --help
```

## 10. Progress Tracking

**Overall estimated completion: approximately 50%.**

This is a provisional planning estimate reflecting the existence of a functional CLI and several implemented subsystems, alongside substantial remaining work in architecture, portability, integration testing, validation coverage, and release engineering.

It must not be interpreted as:

- 50% test coverage.
- 50% of all possible configuration formats supported.
- A stable release being halfway through certification.
- A guarantee that every subsystem is production-ready.

The most meaningful near-term measure of progress is completion of the validation reliability milestone, followed by integration testing and release preparation.

---

**End of project status and roadmap.**
# DotPilot Project Tracker

**Version:** 0.1.0
**Estimated completion:** Not formally estimated
**Active milestone:** Validation reliability and broader format coverage

## Completed

- [x] Core CLI and local state
- [x] Dotfile tracking
- [x] Time tracking
- [x] Snapshot creation and listing
- [x] Snapshot history
- [x] Snapshot comparison
- [x] Snapshot restoration
- [x] Configuration profiles
- [x] Read-only diagnostics
- [x] Static configuration auditing
- [x] Native validation for JSON, TOML, shell, Lua, YAML and systemd
- [x] Validator diagnostics and bounded output
- [x] Regression tests for JSON and shell validation

## Remaining

- [x] Arbitrary file and directory comparison
- [x] Safe symbolic-link support
- [x] Extensible format analyzers
- [ ] Improved security analysis
- [ ] Improved performance analysis
- [x] Portable integration and regression tests
- [ ] CLI polish and documentation maintenance
- [ ] Release packaging
- [ ] v1.0.0 readiness

## Rules

1. Every feature must work.
2. Every feature must have automated tests.
3. Tests use disposable fixtures, never personal dotfiles.
4. No silent configuration modifications.
5. No unnecessary dependencies.
6. Commit and push verified milestones.
7. Update this tracker when milestone status genuinely changes.

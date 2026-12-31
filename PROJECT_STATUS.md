# DotPilot Project Tracker

**Version:** 0.1.0  
**Estimated completion:** 40%  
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

- [x] Initial native configuration validation engine
- [ ] Arbitrary file and directory comparison
- [ ] Safe symbolic-link support
- [ ] Extensible format analyzers
- [ ] Improved security analysis
- [ ] Improved performance analysis
- [ ] Portable integration and regression tests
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

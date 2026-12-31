use anyhow::{Context, Result, bail};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationKind {
    Json,
    Toml,
    Ini,
    Shell,
    Lua,
    Yaml,
    Systemd,
    Unsupported,
}

#[derive(Debug)]
pub struct ValidationResult {
    pub status: &'static str,
    pub diagnostics: Vec<String>,
}

pub struct FormatAnalyzer {
    pub kind: ValidationKind,
    pub extensions: &'static [&'static str],
    pub tool: &'static str,
    pub failure_status: &'static str,
    pub validate: fn(&Path) -> Result<ValidationResult>,
}

const JSON_SCRIPT: &str = "import json, sys\np = sys.argv[1]\ntry:\n    with open(p, encoding='utf-8') as f: json.load(f)\nexcept json.JSONDecodeError as e:\n    print(f'{p}:{e.lineno}:{e.colno}: JSON syntax error: {e.msg}', file=sys.stderr); sys.exit(1)\nexcept (UnicodeDecodeError, OSError) as e:\n    print(f'{p}: {e}', file=sys.stderr); sys.exit(1)\n";

const TOML_SCRIPT: &str = "import sys, tomllib\np = sys.argv[1]\ntry:\n    with open(p, 'rb') as f: tomllib.load(f)\nexcept tomllib.TOMLDecodeError as e:\n    print(f'{p}: TOML syntax error: {e}', file=sys.stderr); sys.exit(1)\nexcept OSError as e:\n    print(f'{p}: {e}', file=sys.stderr); sys.exit(1)\n";

const INI_SCRIPT: &str = "import configparser, sys\np = sys.argv[1]\nparser = configparser.ConfigParser(interpolation=None, strict=False)\ntry:\n    with open(p, encoding='utf-8') as f: parser.read_file(f)\nexcept configparser.Error as e:\n    print(f'{p}: INI syntax error: {e.message}', file=sys.stderr); sys.exit(1)\nexcept (UnicodeDecodeError, OSError) as e:\n    print(f'{p}: {e}', file=sys.stderr); sys.exit(1)\n";

pub static ANALYZERS: &[FormatAnalyzer] = &[
    FormatAnalyzer {
        kind: ValidationKind::Json,
        extensions: &["json"],
        tool: "python3",
        failure_status: "INVALID",
        validate: validate_json,
    },
    FormatAnalyzer {
        kind: ValidationKind::Toml,
        extensions: &["toml"],
        tool: "python3",
        failure_status: "INVALID",
        validate: validate_toml,
    },
    FormatAnalyzer {
        kind: ValidationKind::Ini,
        extensions: &["ini", "desktop", "directory"],
        tool: "python3",
        failure_status: "INVALID",
        validate: validate_ini,
    },
    FormatAnalyzer {
        kind: ValidationKind::Shell,
        extensions: &["sh", "bash"],
        tool: "bash",
        failure_status: "INVALID",
        validate: validate_shell,
    },
    FormatAnalyzer {
        kind: ValidationKind::Lua,
        extensions: &["lua"],
        tool: "luac",
        failure_status: "INVALID",
        validate: validate_lua,
    },
    FormatAnalyzer {
        kind: ValidationKind::Yaml,
        extensions: &["yaml", "yml"],
        tool: "yamllint",
        failure_status: "LINT FAILED",
        validate: validate_yaml,
    },
    FormatAnalyzer {
        kind: ValidationKind::Systemd,
        extensions: &[
            "service",
            "timer",
            "socket",
            "target",
            "mount",
            "automount",
            "path",
            "slice",
            "scope",
        ],
        tool: "systemd-analyze",
        failure_status: "INVALID",
        validate: validate_systemd,
    },
];

pub fn find_analyzer(path: &Path) -> Option<&'static FormatAnalyzer> {
    let ext = path
        .extension()
        .and_then(|v| v.to_str())?
        .to_ascii_lowercase();
    ANALYZERS
        .iter()
        .find(|a| a.extensions.contains(&ext.as_str()))
}

pub fn validation_kind(path: &Path) -> ValidationKind {
    find_analyzer(path).map_or(ValidationKind::Unsupported, |a| match a.kind {
        ValidationKind::Json => ValidationKind::Json,
        ValidationKind::Toml => ValidationKind::Toml,
        ValidationKind::Ini => ValidationKind::Ini,
        ValidationKind::Shell => ValidationKind::Shell,
        ValidationKind::Lua => ValidationKind::Lua,
        ValidationKind::Yaml => ValidationKind::Yaml,
        ValidationKind::Systemd => ValidationKind::Systemd,
        ValidationKind::Unsupported => ValidationKind::Unsupported,
    })
}

pub fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn executable_available_in_paths(name: &str, path_env: Option<&OsStr>) -> bool {
    path_env
        .map(|paths| std::env::split_paths(paths).any(|dir| is_executable_file(&dir.join(name))))
        .unwrap_or(false)
}

pub fn executable_available(name: &str) -> bool {
    executable_available_in_paths(name, std::env::var_os("PATH").as_deref())
}

pub fn python_has_tomllib() -> bool {
    Command::new("python3")
        .args(["-c", "import tomllib"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn validation_result(status: &'static str) -> ValidationResult {
    ValidationResult {
        status,
        diagnostics: Vec::new(),
    }
}

pub fn collect_diagnostics(output: &Output) -> Vec<String> {
    let mut combined = String::new();
    for bytes in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(bytes);
        if !text.trim().is_empty() {
            if !combined.is_empty() {
                combined.push('\n');
            }
            combined.push_str(text.trim());
        }
    }
    const MAX_BYTES: usize = 4096;
    const MAX_LINES: usize = 12;
    let truncated = combined.len() > MAX_BYTES;
    if truncated {
        let mut boundary = MAX_BYTES;
        while !combined.is_char_boundary(boundary) {
            boundary -= 1;
        }
        combined.truncate(boundary);
    }
    let mut lines: Vec<String> = combined
        .lines()
        .take(MAX_LINES)
        .map(str::to_owned)
        .collect();
    if truncated || combined.lines().count() > MAX_LINES {
        lines.push("... diagnostics truncated".to_owned());
    }
    lines
}

fn run_validator(
    program: &str,
    args: &[String],
    failure_status: &'static str,
) -> Result<ValidationResult> {
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("Could not run validator {program}"))?;
    let diagnostics = collect_diagnostics(&output);
    Ok(ValidationResult {
        status: if output.status.success() {
            "VALID"
        } else {
            failure_status
        },
        diagnostics,
    })
}

fn validate_json(path: &Path) -> Result<ValidationResult> {
    if !executable_available("python3") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (python3)"));
    }
    run_validator(
        "python3",
        &[
            "-c".into(),
            JSON_SCRIPT.into(),
            path.to_string_lossy().into_owned(),
        ],
        "INVALID",
    )
}

fn validate_toml(path: &Path) -> Result<ValidationResult> {
    if !executable_available("python3") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (python3)"));
    }
    if !python_has_tomllib() {
        return Ok(validation_result(
            "VALIDATOR UNAVAILABLE (python3 >= 3.11 / tomllib)",
        ));
    }
    run_validator(
        "python3",
        &[
            "-c".into(),
            TOML_SCRIPT.into(),
            path.to_string_lossy().into_owned(),
        ],
        "INVALID",
    )
}

fn validate_ini(path: &Path) -> Result<ValidationResult> {
    if !executable_available("python3") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (python3)"));
    }
    run_validator(
        "python3",
        &[
            "-c".into(),
            INI_SCRIPT.into(),
            path.to_string_lossy().into_owned(),
        ],
        "INVALID",
    )
}

fn validate_shell(path: &Path) -> Result<ValidationResult> {
    if !executable_available("bash") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (bash)"));
    }
    run_validator(
        "bash",
        &["-n".into(), path.to_string_lossy().into_owned()],
        "INVALID",
    )
}

fn validate_lua(path: &Path) -> Result<ValidationResult> {
    if !executable_available("luac") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (luac)"));
    }
    run_validator(
        "luac",
        &["-p".into(), path.to_string_lossy().into_owned()],
        "INVALID",
    )
}

fn validate_yaml(path: &Path) -> Result<ValidationResult> {
    if !executable_available("yamllint") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (yamllint)"));
    }
    run_validator(
        "yamllint",
        &[
            "-f".into(),
            "parsable".into(),
            path.to_string_lossy().into_owned(),
        ],
        "LINT FAILED",
    )
}

fn validate_systemd(path: &Path) -> Result<ValidationResult> {
    if !executable_available("systemd-analyze") {
        return Ok(validation_result("VALIDATOR UNAVAILABLE (systemd-analyze)"));
    }
    run_validator(
        "systemd-analyze",
        &["verify".into(), path.to_string_lossy().into_owned()],
        "INVALID",
    )
}

pub fn validate_file(path: &Path) -> Result<ValidationResult> {
    match find_analyzer(path) {
        Some(analyzer) => (analyzer.validate)(path),
        None => Ok(validation_result("UNSUPPORTED")),
    }
}

pub fn collect_validation_files(
    path: &Path,
    files: &mut Vec<PathBuf>,
    skipped: &mut usize,
) -> Result<()> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect {}", path.display()))?;
    if metadata.file_type().is_symlink() {
        *skipped += 1;
        return Ok(());
    }
    if metadata.is_file() {
        files.push(path.to_path_buf());
        return Ok(());
    }
    if !metadata.is_dir() {
        *skipped += 1;
        return Ok(());
    }
    let mut entries = fs::read_dir(path)?.collect::<std::io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        collect_validation_files(&entry.path(), files, skipped)?;
    }
    Ok(())
}

pub fn prepare_validation_target(path: &Path) -> Result<(Vec<PathBuf>, usize)> {
    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect {}", path.display()))?;
    if metadata.file_type().is_symlink() {
        bail!("Validation target must not be a symbolic link.");
    }
    if !metadata.is_file() && !metadata.is_dir() {
        bail!("Validation target must be a regular file or directory.");
    }
    let mut files = Vec::new();
    let mut skipped = 0usize;
    collect_validation_files(path, &mut files, &mut skipped)?;
    Ok((files, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_dir() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("dotpilot-val-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn registry_detects_all_supported_formats_and_unknowns() {
        assert_eq!(validation_kind(Path::new("a.json")), ValidationKind::Json);
        assert_eq!(validation_kind(Path::new("a.toml")), ValidationKind::Toml);
        assert_eq!(validation_kind(Path::new("a.ini")), ValidationKind::Ini);
        assert_eq!(
            validation_kind(Path::new("app.desktop")),
            ValidationKind::Ini
        );
        assert_eq!(validation_kind(Path::new("a.sh")), ValidationKind::Shell);
        assert_eq!(validation_kind(Path::new("a.lua")), ValidationKind::Lua);
        assert_eq!(validation_kind(Path::new("a.yaml")), ValidationKind::Yaml);
        assert_eq!(
            validation_kind(Path::new("a.service")),
            ValidationKind::Systemd
        );
        assert_eq!(
            validation_kind(Path::new("a.custom")),
            ValidationKind::Unsupported
        );
        assert_eq!(
            find_analyzer(Path::new("a.yaml")).unwrap().failure_status,
            "LINT FAILED"
        );
    }

    #[test]
    fn json_toml_and_ini_concise_diagnostics() {
        if !executable_available("python3") {
            return;
        }
        let dir = fixture_dir();
        let bad_json = dir.join("bad.json");
        fs::write(&bad_json, "{\"a\":}").unwrap();
        let res = validate_file(&bad_json).unwrap();
        assert_eq!(res.status, "INVALID");
        assert!(res.diagnostics[0].contains("JSON syntax error"));

        let good_ini = dir.join("good.ini");
        let bad_ini = dir.join("bad.ini");
        fs::write(&good_ini, "[Desktop Entry]\nName=Kitty\n").unwrap();
        fs::write(&bad_ini, "key_without_section=1\n").unwrap();
        assert_eq!(validate_file(&good_ini).unwrap().status, "VALID");
        let ires = validate_file(&bad_ini).unwrap();
        assert_eq!(ires.status, "INVALID");
        assert!(ires.diagnostics[0].contains("INI syntax error"));

        if python_has_tomllib() {
            let bad_toml = dir.join("bad.toml");
            fs::write(&bad_toml, "[broken\nx = 1\n").unwrap();
            let tres = validate_file(&bad_toml).unwrap();
            assert_eq!(tres.status, "INVALID");
            assert!(tres.diagnostics[0].contains("TOML syntax error"));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shell_unsupported_and_bounds() {
        let dir = fixture_dir();
        let custom = dir.join("notes.custom");
        fs::write(&custom, "plain text").unwrap();
        assert_eq!(validate_file(&custom).unwrap().status, "UNSUPPORTED");
        if executable_available("bash") {
            let sh = dir.join("bad.sh");
            fs::write(&sh, "if then\nfi\n").unwrap();
            assert_eq!(validate_file(&sh).unwrap().status, "INVALID");
        }
        let out = Output {
            status: std::process::ExitStatus::default(),
            stdout: vec![b'x'; 10_000],
            stderr: Vec::new(),
        };
        assert!(
            collect_diagnostics(&out)
                .last()
                .unwrap()
                .contains("truncated")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn checks_executable_bit_and_skips_symlinks() {
        let dir = fixture_dir();
        let tool = dir.join("fake-bin");
        fs::write(&tool, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o644)).unwrap();
        let path_env = std::ffi::OsString::from(&dir);
        assert!(!executable_available_in_paths("fake-bin", Some(&path_env)));
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(executable_available_in_paths("fake-bin", Some(&path_env)));

        fs::write(dir.join("b.json"), "{}").unwrap();
        fs::write(dir.join("a.json"), "{}").unwrap();
        symlink(dir.join("a.json"), dir.join("link.json")).unwrap();
        let (mut files, mut skipped) = (Vec::new(), 0);
        collect_validation_files(&dir, &mut files, &mut skipped).unwrap();
        assert_eq!(
            files,
            vec![dir.join("a.json"), dir.join("b.json"), dir.join("fake-bin")]
        );
        assert_eq!(skipped, 1);
        fs::remove_dir_all(dir).unwrap();
    }
}

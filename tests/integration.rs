use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

struct Sandbox {
    root: PathBuf,
    data_home: PathBuf,
    configs: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("dotpilot-it-{}-{nonce}", std::process::id()));
        let data_home = root.join("data");
        let configs = root.join("configs");
        fs::create_dir_all(&data_home).unwrap();
        fs::create_dir_all(&configs).unwrap();
        Self {
            root,
            data_home,
            configs,
        }
    }

    fn run(&self, args: &[&str], stdin_input: Option<&str>) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_dotpilot"));
        cmd.args(args)
            .env("XDG_DATA_HOME", &self.data_home)
            .env("NO_COLOR", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if stdin_input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let mut child = cmd.spawn().unwrap();
        if let Some(input) = stdin_input {
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
        }
        child.wait_with_output().unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn cli_lifecycle_track_time_profiles_and_doctor() {
    let sb = Sandbox::new();
    let waybar = sb.configs.join("waybar");
    fs::create_dir_all(&waybar).unwrap();
    fs::write(waybar.join("config.json"), "{\"layer\":\"top\"}").unwrap();

    assert!(sb.run(&["init"], None).status.success());
    assert!(
        sb.run(&["track", waybar.to_str().unwrap()], None)
            .status
            .success()
    );

    let status = String::from_utf8(sb.run(&["status"], None).stdout).unwrap();
    assert!(status.contains("waybar [available]"));

    assert!(sb.run(&["doctor"], None).status.success());
    assert!(
        sb.run(&["profile", "create", "rice"], None)
            .status
            .success()
    );
    assert!(
        sb.run(&["profile", "add", "rice", "waybar"], None)
            .status
            .success()
    );
    let show = String::from_utf8(sb.run(&["profile", "show", "rice"], None).stdout).unwrap();
    assert!(show.contains("waybar ->"));

    assert!(sb.run(&["time", "start", "waybar"], None).status.success());
    assert!(sb.run(&["time", "stop"], None).status.success());
    let report = String::from_utf8(sb.run(&["time", "report"], None).stdout).unwrap();
    assert!(report.contains("waybar: 0h 0m"));
}

#[test]
fn cli_snapshot_diff_restore_audit_and_validate() {
    let sb = Sandbox::new();
    let cfg = sb.configs.join("app.ini");
    fs::write(&cfg, "[General]\nmode=v1\n").unwrap();

    assert!(sb.run(&["init"], None).status.success());
    assert!(
        sb.run(&["track", cfg.to_str().unwrap(), "--name", "app"], None)
            .status
            .success()
    );
    assert!(sb.run(&["snapshot"], None).status.success());

    fs::write(&cfg, "[General]\nmode=v2\n").unwrap();
    let diff = String::from_utf8(sb.run(&["diff", "latest"], None).stdout).unwrap();
    assert!(diff.contains("-mode=v1") && diff.contains("+mode=v2"));

    // Cancel restore when confirmation is not 'restore'
    assert!(
        sb.run(&["restore", "latest"], Some("no\n"))
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(&cfg).unwrap(), "[General]\nmode=v2\n");

    // Confirm restore --yes and verify safety snapshot is created
    assert!(
        sb.run(&["restore", "latest", "--yes"], None)
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(&cfg).unwrap(), "[General]\nmode=v1\n");
    let snaps = String::from_utf8(sb.run(&["snapshots"], None).stdout).unwrap();
    assert!(snaps.contains("Saved snapshots: 2"));

    let hist = String::from_utf8(sb.run(&["history", "--limit", "5"], None).stdout).unwrap();
    assert!(hist.contains("SNAPSHOT"));
    assert!(
        sb.run(&["audit", sb.configs.to_str().unwrap()], None)
            .status
            .success()
    );
    assert!(
        sb.run(&["validate", sb.configs.to_str().unwrap()], None)
            .status
            .success()
    );
}

#[test]
fn cli_diff_paths_compares_arbitrary_directories() {
    let sb = Sandbox::new();
    let left = sb.configs.join("left");
    let right = sb.configs.join("right");
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    fs::write(left.join("theme.conf"), "color=dark\n").unwrap();
    fs::write(right.join("theme.conf"), "color=light\n").unwrap();

    let out = sb.run(
        &[
            "diff-paths",
            left.to_str().unwrap(),
            right.to_str().unwrap(),
        ],
        None,
    );
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("-color=dark") && stdout.contains("+color=light"));
    assert!(stdout.contains("Changes detected: 1"));
}

#[cfg(unix)]
#[test]
fn cli_preserves_symlinks_on_snapshot_and_restore_without_touching_external_target() {
    use std::os::unix::fs::symlink;
    let sb = Sandbox::new();
    let external = sb.root.join("external-secret.txt");
    fs::write(&external, "untouched-external").unwrap();

    let cfg_dir = sb.configs.join("hypr");
    fs::create_dir_all(&cfg_dir).unwrap();
    let link = cfg_dir.join("active-theme.conf");
    symlink(&external, &link).unwrap();

    assert!(sb.run(&["init"], None).status.success());
    assert!(
        sb.run(&["track", cfg_dir.to_str().unwrap()], None)
            .status
            .success()
    );
    assert!(sb.run(&["snapshot"], None).status.success());

    // Repoint symlink to another target, then restore
    fs::remove_file(&link).unwrap();
    symlink(sb.root.join("other.conf"), &link).unwrap();
    assert!(
        sb.run(&["restore", "latest", "--yes"], None)
            .status
            .success()
    );

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_link(&link).unwrap(), external);
    assert_eq!(fs::read_to_string(&external).unwrap(), "untouched-external");
}

#[cfg(unix)]
#[test]
fn cli_edit_snapshots_times_edits_and_validates() {
    use std::os::unix::fs::PermissionsExt;
    let sb = Sandbox::new();
    let cfg = sb.configs.join("settings.json");
    fs::write(&cfg, "{\"theme\":\"dark\"}\n").unwrap();

    let fake_editor = sb.root.join("fake-editor.sh");
    fs::write(
        &fake_editor,
        "#!/bin/sh\nprintf '{\"theme\":\"light\"}\n' > \"$1\"\n",
    )
    .unwrap();
    fs::set_permissions(&fake_editor, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(sb.run(&["init"], None).status.success());
    assert!(
        sb.run(
            &["track", cfg.to_str().unwrap(), "--name", "settings"],
            None
        )
        .status
        .success()
    );

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_dotpilot"));
    cmd.args(["edit", "settings"])
        .env("XDG_DATA_HOME", &sb.data_home)
        .env("DOTPILOT_EDITOR", &fake_editor)
        .env("NO_COLOR", "1");
    let out = cmd.output().unwrap();
    assert!(out.status.success());
    assert_eq!(fs::read_to_string(&cfg).unwrap(), "{\"theme\":\"light\"}\n");

    let snaps = String::from_utf8(sb.run(&["snapshots"], None).stdout).unwrap();
    assert!(snaps.contains("Saved snapshots: 1"));
    let report = String::from_utf8(sb.run(&["time", "report"], None).stdout).unwrap();
    assert!(report.contains("settings: 0h 0m"));
}

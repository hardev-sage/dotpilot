use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};

#[derive(Parser)]
#[command(name = "dotpilot", version, about = "A lightweight dotfiles companion")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize local DotPilot storage.
    Init,

    /// Register a configuration path.
    Track {
        path: PathBuf,
        #[arg(long)]
        name: Option<String>,
    },

    /// Show tracked configurations.
    Status,

    /// Diagnose tracked configuration paths without modifying them.
    Doctor,

    /// Create a snapshot of all registered configurations.
    Snapshot,

    /// List saved snapshots.
    Snapshots,

    /// Show a combined timeline of snapshots and work sessions.
    History {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },

    /// Compare a saved snapshot against current configurations.
    Diff { snapshot: String },

    /// Audit a configuration tree without modifying or executing it.
    Audit {
        path: PathBuf,
        #[arg(long, default_value = "balanced", value_parser = ["balanced", "security", "lightweight"])]
        profile: String,
    },

    /// Validate configuration files using available native validators.
    Validate { path: PathBuf },

    /// Restore configurations from a saved snapshot.
    Restore {
        snapshot: String,
        #[arg(long)]
        yes: bool,
    },

    /// Manage configuration profiles.
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },

    /// Manage dotfile time tracking.
    Time {
        #[command(subcommand)]
        command: TimeCommand,
    },
}

#[derive(Subcommand)]
enum ProfileCommand {
    /// Create a configuration profile.
    Create { name: String },

    /// List configuration profiles.
    List,

    /// Show a profile and its tracked configurations.
    Show { name: String },

    /// Add a tracked configuration to a profile.
    Add { name: String, tracked: String },

    /// Remove a tracked configuration from a profile.
    Remove { name: String, tracked: String },

    /// Delete a configuration profile.
    Delete { name: String },
}

#[derive(Subcommand)]
enum TimeCommand {
    /// Start tracking time on a registered dotfile.
    Start { name: String },

    /// Stop the active time-tracking session.
    Stop,

    /// Show accumulated time.
    Report,
}

#[derive(Serialize, Deserialize, Default)]
struct State {
    tracked: Vec<TrackedFile>,
    sessions: Vec<Session>,
    active: Option<ActiveSession>,
    #[serde(default)]
    profiles: Vec<Profile>,
}

#[derive(Serialize, Deserialize)]
struct Profile {
    name: String,
    entries: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct TrackedFile {
    name: String,
    path: PathBuf,
}

#[derive(Serialize, Deserialize)]
struct ActiveSession {
    name: String,
    started_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
struct Session {
    name: String,
    started_at: DateTime<Utc>,
    ended_at: DateTime<Utc>,
    seconds: i64,
}

#[derive(Serialize, Deserialize)]
struct SnapshotManifest {
    id: String,
    created_at: DateTime<Utc>,
    entries: Vec<SnapshotEntry>,
}

#[derive(Serialize, Deserialize)]
struct SnapshotEntry {
    name: String,
    original_path: PathBuf,
    stored_path: PathBuf,
}

// Terminal presentation layer. Respects NO_COLOR and redirected output.
fn terminal_color(code: &str, value: &str) -> String {
    use std::io::IsTerminal;

    if std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[{code}m{value}\x1b[0m")
    } else {
        value.to_owned()
    }
}

fn output_header(title: &str, subtitle: &str) {
    let title = terminal_color("1;38;5;180", title);
    let subtitle = terminal_color("2", subtitle);

    println!();
    println!("  {title}");
    println!("  {subtitle}");
    println!(
        "  {}",
        terminal_color("38;5;240", "────────────────────────────────────────")
    );
}

fn output_success(message: &str) {
    println!("  {} {message}", terminal_color("1;32", "✓"));
}

fn output_info(label: &str, value: &str) {
    println!("  {} {}", terminal_color("38;5;180", label), value);
}

fn output_section(title: &str) {
    println!();
    println!("  {}", terminal_color("1;38;5;180", title));
}

fn data_dir() -> Result<PathBuf> {
    Ok(dirs::data_dir()
        .context("Could not locate your local data directory")?
        .join("dotpilot"))
}

fn state_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("state.json"))
}

fn snapshots_dir() -> Result<PathBuf> {
    Ok(data_dir()?.join("snapshots"))
}

fn load_state() -> Result<State> {
    let path = state_path()?;

    if !path.exists() {
        return Ok(State::default());
    }

    let contents =
        fs::read_to_string(&path).with_context(|| format!("Could not read {}", path.display()))?;

    serde_json::from_str(&contents).context("DotPilot state file is invalid")
}

fn save_state(state: &State) -> Result<()> {
    let path = state_path()?;
    let parent = path.parent().context("Invalid state directory")?;

    fs::create_dir_all(parent)?;

    let temporary = parent.join("state.json.tmp");
    let contents = serde_json::to_vec_pretty(state)?;

    fs::write(&temporary, contents)?;
    fs::rename(&temporary, &path)?;

    Ok(())
}

fn validate_profile_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    {
        bail!(
            "Profile names must be 1-64 characters and contain only letters, numbers, '.', '_' or '-'"
        );
    }

    Ok(())
}

fn add_profile_entry(profile: &mut Profile, tracked_name: &str) -> Result<()> {
    if profile.entries.iter().any(|entry| entry == tracked_name) {
        bail!("'{tracked_name}' is already in profile '{}'", profile.name);
    }

    profile.entries.push(tracked_name.to_owned());
    Ok(())
}

fn remove_profile_entry(profile: &mut Profile, tracked_name: &str) -> bool {
    if let Some(index) = profile
        .entries
        .iter()
        .position(|entry| entry == tracked_name)
    {
        profile.entries.remove(index);
        true
    } else {
        false
    }
}

fn profile_create(name: String) -> Result<()> {
    validate_profile_name(&name)?;
    let mut state = load_state()?;

    if state.profiles.iter().any(|profile| profile.name == name) {
        bail!("Profile '{name}' already exists");
    }

    state.profiles.push(Profile {
        name: name.clone(),
        entries: Vec::new(),
    });

    save_state(&state)?;
    println!("Created profile: {name}");
    Ok(())
}

fn profile_list() -> Result<()> {
    let state = load_state()?;

    if state.profiles.is_empty() {
        println!("No profiles yet. Create one with: dotpilot profile create workstation");
        return Ok(());
    }

    println!("Configuration profiles: {}\\n", state.profiles.len());

    for profile in &state.profiles {
        println!(
            "{} ({} configurations)",
            profile.name,
            profile.entries.len()
        );
    }

    Ok(())
}

fn profile_show(name: &str) -> Result<()> {
    let state = load_state()?;
    let profile = state
        .profiles
        .iter()
        .find(|profile| profile.name == name)
        .with_context(|| format!("Profile '{name}' does not exist"))?;

    println!("Profile: {}", profile.name);
    println!("Configurations: {}", profile.entries.len());

    for entry in &profile.entries {
        if let Some(tracked) = state.tracked.iter().find(|item| item.name == *entry) {
            println!("  {} -> {}", entry, tracked.path.display());
        } else {
            println!("  {} [tracked configuration missing]", entry);
        }
    }

    Ok(())
}

fn profile_add(name: &str, tracked_name: &str) -> Result<()> {
    let mut state = load_state()?;

    if !state.tracked.iter().any(|item| item.name == tracked_name) {
        bail!("'{tracked_name}' is not tracked. Register it with 'dotpilot track' first.");
    }

    let profile = state
        .profiles
        .iter_mut()
        .find(|profile| profile.name == name)
        .with_context(|| format!("Profile '{name}' does not exist"))?;

    add_profile_entry(profile, tracked_name)?;
    save_state(&state)?;

    println!("Added '{tracked_name}' to profile '{name}'");
    Ok(())
}

fn profile_remove(name: &str, tracked_name: &str) -> Result<()> {
    let mut state = load_state()?;

    let profile = state
        .profiles
        .iter_mut()
        .find(|profile| profile.name == name)
        .with_context(|| format!("Profile '{name}' does not exist"))?;

    if !remove_profile_entry(profile, tracked_name) {
        bail!("'{tracked_name}' is not in profile '{name}'");
    }

    save_state(&state)?;
    println!("Removed '{tracked_name}' from profile '{name}'");
    Ok(())
}

fn profile_delete(name: &str) -> Result<()> {
    let mut state = load_state()?;

    let Some(index) = state
        .profiles
        .iter()
        .position(|profile| profile.name == name)
    else {
        bail!("Profile '{name}' does not exist");
    };

    state.profiles.remove(index);
    save_state(&state)?;

    println!("Deleted profile: {name}");
    Ok(())
}

fn initialize() -> Result<()> {
    let path = state_path()?;

    fs::create_dir_all(path.parent().context("Invalid data directory")?)?;

    if !path.exists() {
        save_state(&State::default())?;
    }

    fs::create_dir_all(snapshots_dir()?)?;

    output_header("DOTPILOT", "LINUX CONFIGURATION PLATFORM");
    output_success("Initialized successfully");
    output_info("Data directory:", &data_dir()?.display().to_string());

    Ok(())
}

fn track(path: PathBuf, name: Option<String>) -> Result<()> {
    let canonical = fs::canonicalize(&path)
        .with_context(|| format!("Path does not exist: {}", path.display()))?;

    let resolved_name = name
        .or_else(|| {
            canonical
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
        })
        .context("Could not determine a name for this path")?;

    if resolved_name.trim().is_empty() {
        bail!("The tracked name cannot be empty");
    }

    let mut state = load_state()?;

    if state.tracked.iter().any(|item| item.name == resolved_name) {
        bail!("A dotfile named '{resolved_name}' is already tracked");
    }

    if state.tracked.iter().any(|item| item.path == canonical) {
        bail!("This path is already tracked");
    }

    state.tracked.push(TrackedFile {
        name: resolved_name.clone(),
        path: canonical.clone(),
    });

    save_state(&state)?;

    output_success(&format!("Configuration tracked: {resolved_name}"));
    output_info("Path:", &canonical.display().to_string());

    Ok(())
}

fn status() -> Result<()> {
    let state = load_state()?;

    if state.tracked.is_empty() {
        println!("No dotfiles tracked yet.");
        println!("Try: dotpilot track ~/.config/waybar");
        return Ok(());
    }

    println!("Tracked configurations: {}\n", state.tracked.len());

    for item in &state.tracked {
        let status = if item.path.exists() {
            "available"
        } else {
            "missing"
        };

        println!("{} [{status}]", item.name);
        println!("  {}", item.path.display());
    }

    if let Some(active) = state.active {
        println!(
            "\nTimer running: {} since {}",
            active.name,
            active.started_at.to_rfc3339()
        );
    }

    Ok(())
}

fn format_duration(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let remaining = seconds % 60;

    format!("{hours}h {minutes}m {remaining}s")
}

fn time_start(name: String) -> Result<()> {
    let mut state = load_state()?;

    if state.active.is_some() {
        bail!("A timer is already running. Stop it first.");
    }

    if !state.tracked.iter().any(|item| item.name == name) {
        bail!("'{name}' is not tracked. Register it first.");
    }

    let started_at = Utc::now();

    state.active = Some(ActiveSession {
        name: name.clone(),
        started_at,
    });

    save_state(&state)?;

    output_success(&format!("Timer started for '{name}'"));
    output_info("Started at:", &started_at.to_rfc3339());

    Ok(())
}

fn time_stop() -> Result<()> {
    let mut state = load_state()?;

    let active = state.active.take().context("No active timer is running")?;

    let ended_at = Utc::now();
    let seconds = ended_at
        .signed_duration_since(active.started_at)
        .num_seconds()
        .max(0);

    state.sessions.push(Session {
        name: active.name.clone(),
        started_at: active.started_at,
        ended_at,
        seconds,
    });

    save_state(&state)?;

    output_success(&format!("Timer stopped for '{}'", active.name));
    output_info("Session duration:", &format_duration(seconds));

    Ok(())
}

fn time_report() -> Result<()> {
    let state = load_state()?;
    let mut totals: BTreeMap<String, i64> = BTreeMap::new();

    for session in &state.sessions {
        *totals.entry(session.name.clone()).or_default() += session.seconds;
    }

    if totals.is_empty() && state.active.is_none() {
        println!("No time-tracking sessions yet.");
        return Ok(());
    }

    println!("DotPilot time report\n");

    for (name, seconds) in totals {
        println!("{name}: {}", format_duration(seconds));
    }

    if let Some(active) = state.active {
        let elapsed = Utc::now()
            .signed_duration_since(active.started_at)
            .num_seconds()
            .max(0);

        println!(
            "\nCurrently running: {} ({})",
            active.name,
            format_duration(elapsed)
        );
    }

    Ok(())
}

#[cfg(unix)]
fn copy_entry(source: &Path, destination: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(source)
        .with_context(|| format!("Could not inspect {}", source.display()))?;

    let file_type = metadata.file_type();

    if file_type.is_symlink() {
        let target = fs::read_link(source)?;
        symlink(&target, destination)
            .with_context(|| format!("Could not copy symlink {}", source.display()))?;
    } else if file_type.is_file() {
        fs::copy(source, destination)
            .with_context(|| format!("Could not copy {}", source.display()))?;

        fs::set_permissions(
            destination,
            fs::Permissions::from_mode(metadata.permissions().mode()),
        )?;
    } else if file_type.is_dir() {
        fs::create_dir(destination)?;

        let mut children = fs::read_dir(source)?.collect::<std::io::Result<Vec<_>>>()?;

        children.sort_by_key(|entry| entry.file_name());

        for child in children {
            copy_entry(&child.path(), &destination.join(child.file_name()))?;
        }

        fs::set_permissions(
            destination,
            fs::Permissions::from_mode(metadata.permissions().mode()),
        )?;
    } else {
        bail!(
            "Unsupported special file in configuration: {}",
            source.display()
        );
    }

    Ok(())
}

fn create_snapshot() -> Result<()> {
    let state = load_state()?;

    if state.tracked.is_empty() {
        bail!("No configurations are tracked. Register one first.");
    }

    // Validate all paths before creating any snapshot data.
    for item in &state.tracked {
        if !fs::symlink_metadata(&item.path)
            .map(|metadata| {
                metadata.file_type().is_dir()
                    || metadata.file_type().is_file()
                    || metadata.file_type().is_symlink()
            })
            .unwrap_or(false)
        {
            bail!(
                "Configuration '{}' is missing or unsupported: {}",
                item.name,
                item.path.display()
            );
        }
    }

    let root = snapshots_dir()?;
    fs::create_dir_all(&root)?;

    let created_at = Utc::now();
    let base_id = created_at.format("%Y%m%dT%H%M%SZ").to_string();

    let mut id = base_id.clone();
    let mut suffix = 1;

    while root.join(&id).exists() {
        id = format!("{base_id}-{suffix}");
        suffix += 1;
    }

    let staging = root.join(format!(".{id}.tmp-{}", std::process::id()));
    let final_dir = root.join(&id);

    fs::create_dir(&staging)?;

    let result = (|| -> Result<()> {
        let entries_dir = staging.join("entries");
        fs::create_dir(&entries_dir)?;

        let mut entries = Vec::new();

        for (index, item) in state.tracked.iter().enumerate() {
            let stored_name = format!("{index:04}");
            let stored_path = PathBuf::from("entries").join(&stored_name);
            let destination = staging.join(&stored_path);

            copy_entry(&item.path, &destination)?;

            entries.push(SnapshotEntry {
                name: item.name.clone(),
                original_path: item.path.clone(),
                stored_path,
            });

            println!("Captured: {}", item.name);
        }

        let manifest = SnapshotManifest {
            id: id.clone(),
            created_at,
            entries,
        };

        let manifest_path = staging.join("manifest.json");
        let manifest_data = serde_json::to_vec_pretty(&manifest)?;

        fs::write(manifest_path, manifest_data)?;

        // Publish only after the entire snapshot has been written.
        fs::rename(&staging, &final_dir)?;

        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }

    result?;

    output_section("SNAPSHOT COMPLETE");
    output_success(&format!("Snapshot created: {id}"));
    output_info("Location:", &final_dir.display().to_string());

    Ok(())
}

fn list_snapshots() -> Result<()> {
    let root = snapshots_dir()?;

    if !root.exists() {
        println!("No snapshots found.");
        return Ok(());
    }

    let mut manifests = Vec::new();

    for entry in fs::read_dir(&root)? {
        let entry = entry?;

        if !entry.file_type()?.is_dir() {
            continue;
        }

        let manifest_path = entry.path().join("manifest.json");

        if !manifest_path.is_file() {
            continue;
        }

        let contents = fs::read_to_string(&manifest_path)?;
        let manifest: SnapshotManifest = serde_json::from_str(&contents)
            .with_context(|| format!("Invalid manifest: {}", manifest_path.display()))?;

        manifests.push(manifest);
    }

    manifests.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    if manifests.is_empty() {
        println!("No snapshots found.");
        return Ok(());
    }

    println!("Saved snapshots: {}\n", manifests.len());

    for snapshot in manifests {
        println!("{}", snapshot.id);
        println!("  Created: {}", snapshot.created_at.to_rfc3339());
        println!("  Configurations: {}", snapshot.entries.len());

        for entry in snapshot.entries {
            println!("    - {}", entry.name);
        }

        println!();
    }

    Ok(())
}

fn sort_history_events(events: &mut [(DateTime<Utc>, String, String)]) {
    events.sort_by(|a, b| b.0.cmp(&a.0));
}

fn history(limit: usize) -> Result<()> {
    let state = load_state()?;
    let mut events: Vec<(DateTime<Utc>, String, String)> = Vec::new();

    // Completed configuration work sessions.
    for session in &state.sessions {
        events.push((
            session.ended_at.clone(),
            "WORK SESSION".to_string(),
            format!("{} | {}", session.name, format_duration(session.seconds)),
        ));
    }

    // Snapshot creation events.
    let root = snapshots_dir()?;

    if root.is_dir() {
        for entry in fs::read_dir(&root)? {
            let entry = entry?;

            if !entry.file_type()?.is_dir() {
                continue;
            }

            let manifest_path = entry.path().join("manifest.json");

            if !manifest_path.is_file() {
                continue;
            }

            let contents = fs::read_to_string(&manifest_path)
                .with_context(|| format!("Could not read {}", manifest_path.display()))?;

            let manifest: SnapshotManifest = serde_json::from_str(&contents)
                .with_context(|| format!("Invalid manifest: {}", manifest_path.display()))?;

            let names = manifest
                .entries
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            let detail = if names.is_empty() {
                format!("{} | 0 configurations", manifest.id)
            } else {
                format!(
                    "{} | {} configuration(s): {}",
                    manifest.id,
                    manifest.entries.len(),
                    names
                )
            };

            events.push((manifest.created_at, "SNAPSHOT".to_string(), detail));
        }
    }

    sort_history_events(&mut events);

    println!("DotPilot History");
    println!("================");
    println!();

    if events.is_empty() {
        println!("No activity recorded yet.");
        println!("Create a snapshot or complete a work session to get started.");
        return Ok(());
    }

    let total = events.len();

    for (timestamp, kind, detail) in events.iter().take(limit) {
        println!("{}", timestamp.to_rfc3339());
        println!("  {kind}");
        println!("  {detail}");
        println!();
    }

    println!("Showing {} of {} events.", total.min(limit), total);

    Ok(())
}

// Snapshot comparison is strictly read-only. It never writes to tracked paths.
fn resolve_snapshot(snapshot: &str) -> Result<PathBuf> {
    let root = snapshots_dir()?;

    if snapshot == "latest" {
        if !root.is_dir() {
            bail!("No snapshots found.");
        }

        let mut candidates = Vec::new();

        for entry in fs::read_dir(&root)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }

            let manifest_path = entry.path().join("manifest.json");
            if !manifest_path.is_file() {
                continue;
            }

            let contents = fs::read_to_string(&manifest_path)?;
            let manifest: SnapshotManifest = serde_json::from_str(&contents)
                .with_context(|| format!("Invalid manifest: {}", manifest_path.display()))?;

            candidates.push((manifest.created_at, entry.path()));
        }

        candidates.sort_by(|a, b| b.0.cmp(&a.0));

        return candidates
            .into_iter()
            .next()
            .map(|(_, path)| path)
            .context("No valid snapshots found.");
    }

    let mut components = Path::new(snapshot).components();

    let valid_id = matches!(
        (components.next(), components.next()),
        (Some(std::path::Component::Normal(_)), None)
    );

    if !valid_id {
        bail!("Invalid snapshot ID.");
    }

    let path = root.join(snapshot);

    if !path.is_dir() || !path.join("manifest.json").is_file() {
        bail!("Snapshot '{snapshot}' was not found.");
    }

    Ok(path)
}

fn collect_tree(root: &Path, relative: &Path, output: &mut BTreeSet<PathBuf>) -> Result<()> {
    let metadata = fs::symlink_metadata(root)
        .with_context(|| format!("Could not inspect {}", root.display()))?;

    let file_type = metadata.file_type();

    if relative.as_os_str().is_empty() {
        if !file_type.is_dir() {
            output.insert(PathBuf::from("."));
        }
    } else {
        output.insert(relative.to_path_buf());
    }

    // Never follow symlinks during traversal.
    if file_type.is_dir() {
        let mut children = fs::read_dir(root)?.collect::<std::io::Result<Vec<_>>>()?;

        children.sort_by_key(|entry| entry.file_name());

        for child in children {
            let child_relative = relative.join(child.file_name());
            collect_tree(&child.path(), &child_relative, output)?;
        }
    } else if !file_type.is_file() && !file_type.is_symlink() {
        bail!("Unsupported special file: {}", root.display());
    }

    Ok(())
}

fn entry_path(root: &Path, relative: &Path) -> PathBuf {
    if relative == Path::new(".") {
        root.to_path_buf()
    } else {
        root.join(relative)
    }
}

fn as_text(bytes: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(bytes).ok()?;

    if text.chars().any(|character| {
        character.is_control() && !matches!(character, '\n' | '\r' | '\t' | '\u{000C}')
    }) {
        return None;
    }

    Some(text)
}

fn render_file_diff(old_label: &str, new_label: &str, old: &[u8], new: &[u8]) -> String {
    if old == new {
        return String::new();
    }

    match (as_text(old), as_text(new)) {
        (Some(old_text), Some(new_text)) => similar::TextDiff::from_lines(old_text, new_text)
            .unified_diff()
            .header(old_label, new_label)
            .to_string(),
        _ => format!("Binary or non-UTF-8 file changed:\n  - {old_label}\n  + {new_label}\n"),
    }
}

#[cfg(unix)]
fn permissions_changed(old: &fs::Metadata, new: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;

    old.permissions().mode() & 0o7777 != new.permissions().mode() & 0o7777
}

#[cfg(not(unix))]
fn permissions_changed(_old: &fs::Metadata, _new: &fs::Metadata) -> bool {
    false
}

fn diff_configuration(name: &str, snapshot_root: &Path, current_root: &Path) -> Result<usize> {
    let mut old_paths = BTreeSet::new();
    let mut new_paths = BTreeSet::new();

    collect_tree(snapshot_root, Path::new(""), &mut old_paths)
        .with_context(|| format!("Could not read saved configuration '{name}'"))?;

    collect_tree(current_root, Path::new(""), &mut new_paths)
        .with_context(|| format!("Could not read current configuration '{name}'"))?;

    let all_paths: BTreeSet<_> = old_paths.union(&new_paths).cloned().collect();
    let mut changes = 0;

    for relative in all_paths {
        let old_exists = old_paths.contains(&relative);
        let new_exists = new_paths.contains(&relative);

        let old_path = entry_path(snapshot_root, &relative);
        let new_path = entry_path(current_root, &relative);

        let display = if relative == Path::new(".") {
            name.to_string()
        } else {
            format!("{name}/{}", relative.display())
        };

        if !old_exists {
            println!("  + ADDED    {display}");
            changes += 1;
            continue;
        }

        if !new_exists {
            println!("  - REMOVED  {display}");
            changes += 1;
            continue;
        }

        let old_meta = fs::symlink_metadata(&old_path)?;
        let new_meta = fs::symlink_metadata(&new_path)?;

        let old_type = old_meta.file_type();
        let new_type = new_meta.file_type();

        if old_type.is_dir() && new_type.is_dir() {
            if permissions_changed(&old_meta, &new_meta) {
                println!("  ~ PERMISSIONS {display}");
                changes += 1;
            }
            continue;
        }

        if old_type.is_symlink() && new_type.is_symlink() {
            let old_target = fs::read_link(&old_path)?;
            let new_target = fs::read_link(&new_path)?;

            if old_target != new_target {
                println!("  ~ SYMLINK  {display}");
                println!("      snapshot -> {}", old_target.display());
                println!("      current  -> {}", new_target.display());
                changes += 1;
            }
            continue;
        }

        if old_type.is_file() && new_type.is_file() {
            let old_data = fs::read(&old_path)
                .with_context(|| format!("Could not read {}", old_path.display()))?;

            let new_data = fs::read(&new_path)
                .with_context(|| format!("Could not read {}", new_path.display()))?;

            let content_changed = old_data != new_data;
            let mode_changed = permissions_changed(&old_meta, &new_meta);

            if content_changed {
                println!("  ~ MODIFIED {display}");

                let old_label = format!("snapshot/{display}");
                let new_label = format!("current/{display}");

                let rendered = render_file_diff(&old_label, &new_label, &old_data, &new_data);

                if rendered.is_empty() {
                    println!("    Content differs.");
                } else {
                    for line in rendered.lines() {
                        println!("    {line}");
                    }
                }
            }

            if mode_changed {
                println!("  ~ PERMISSIONS {display}");
            }

            if content_changed || mode_changed {
                changes += 1;
            }

            continue;
        }

        println!("  ~ TYPE CHANGED {display}");
        changes += 1;
    }

    Ok(changes)
}

fn remove_entry(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;

    if metadata.file_type().is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn validate_stored_entry(snapshot_dir: &Path, relative: &Path) -> Result<PathBuf> {
    let components: Vec<_> = relative.components().collect();

    if components.is_empty()
        || components
            .iter()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        bail!("Unsafe stored path in snapshot: {}", relative.display());
    }

    let mut current = snapshot_dir.to_path_buf();

    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());

        let metadata = fs::symlink_metadata(&current)
            .with_context(|| format!("Missing snapshot entry: {}", current.display()))?;

        if index + 1 < components.len()
            && (!metadata.file_type().is_dir() || metadata.file_type().is_symlink())
        {
            bail!("Unsafe directory in snapshot path: {}", current.display());
        }
    }

    Ok(current)
}

fn replace_entry(source: &Path, destination: &Path, index: usize) -> Result<()> {
    let parent = destination
        .parent()
        .context("Tracked configuration has no parent directory")?;

    if !parent.is_dir() {
        bail!("Destination parent does not exist: {}", parent.display());
    }

    let suffix = format!("{}-{index}", std::process::id());
    let staged = parent.join(format!(".dotpilot-restore-{suffix}"));
    let backup = parent.join(format!(".dotpilot-backup-{suffix}"));

    if staged.exists()
        || fs::symlink_metadata(&staged).is_ok()
        || backup.exists()
        || fs::symlink_metadata(&backup).is_ok()
    {
        bail!("Temporary restore path already exists. Refusing to overwrite it.");
    }

    copy_entry(source, &staged)
        .with_context(|| format!("Could not stage {}", destination.display()))?;

    if let Err(error) = fs::rename(destination, &backup) {
        let _ = remove_entry(&staged);
        return Err(error).with_context(|| {
            format!(
                "Could not preserve existing configuration {}",
                destination.display()
            )
        });
    }

    if let Err(error) = fs::rename(&staged, destination) {
        let rollback = fs::rename(&backup, destination);
        let _ = remove_entry(&staged);

        if let Err(rollback_error) = rollback {
            bail!(
                "Restore failed for {}: {error}. Automatic rollback also failed: {rollback_error}. Original entry remains at {}",
                destination.display(),
                backup.display()
            );
        }

        return Err(error).with_context(|| {
            format!(
                "Could not install restored configuration {}",
                destination.display()
            )
        });
    }

    if let Err(error) = remove_entry(&backup) {
        eprintln!(
            "Warning: restored successfully, but temporary backup remains at {}: {error}",
            backup.display()
        );
    }

    Ok(())
}

fn restore_snapshot(snapshot: &str, yes: bool) -> Result<()> {
    let snapshot_dir = resolve_snapshot(snapshot)?;
    let manifest_path = snapshot_dir.join("manifest.json");

    let contents =
        fs::read_to_string(&manifest_path).context("Could not read snapshot manifest")?;

    let manifest: SnapshotManifest =
        serde_json::from_str(&contents).context("Snapshot manifest is invalid")?;

    let state = load_state()?;

    if state.tracked.is_empty() {
        bail!("No configurations are currently tracked.");
    }

    let mut restore_items = Vec::new();

    // Validate every source and destination before asking for confirmation.
    for tracked in &state.tracked {
        let saved = manifest
            .entries
            .iter()
            .find(|entry| entry.name == tracked.name)
            .with_context(|| {
                format!(
                    "Configuration '{}' is absent from this snapshot.",
                    tracked.name
                )
            })?;

        if saved.original_path != tracked.path {
            bail!(
                "Path mismatch for '{}'. Snapshot: {}; current: {}. Refusing restoration.",
                tracked.name,
                saved.original_path.display(),
                tracked.path.display()
            );
        }

        let source = validate_stored_entry(&snapshot_dir, &saved.stored_path)?;

        let metadata = fs::symlink_metadata(&tracked.path).with_context(|| {
            format!(
                "Current configuration '{}' is missing: {}",
                tracked.name,
                tracked.path.display()
            )
        })?;

        if !(metadata.file_type().is_file()
            || metadata.file_type().is_dir()
            || metadata.file_type().is_symlink())
        {
            bail!("Unsupported destination for '{}'.", tracked.name);
        }

        let parent = tracked
            .path
            .parent()
            .context("Tracked path has no parent directory")?;

        if !parent.is_dir() {
            bail!("Destination parent does not exist: {}", parent.display());
        }

        restore_items.push((tracked.name.clone(), source, tracked.path.clone()));
    }

    println!("DotPilot restore preview");
    println!("Snapshot: {}", manifest.id);
    println!("Created:  {}", manifest.created_at.to_rfc3339());
    println!();
    println!("The following configurations will be replaced:");

    for (name, _, destination) in &restore_items {
        println!("  {} -> {}", name, destination.display());
    }

    println!();
    println!("Detailed change preview");
    println!("=======================");

    for (name, source, destination) in &restore_items {
        println!();
        let changes = diff_configuration(name, source, destination)?;

        if changes == 0 {
            println!("  No changes detected for '{name}'.");
        } else {
            println!("  {changes} change(s) detected for '{name}'.");
        }
    }

    println!();
    println!("A safety snapshot will be created before restoration.");

    if !yes {
        println!();
        print!("Proceed with restoration? Type 'restore' to confirm: ");
        use std::io::{self, Write};
        io::stdout().flush()?;

        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;

        if answer.trim() != "restore" {
            println!("Restoration cancelled. No configuration was changed.");
            return Ok(());
        }
    }

    println!();
    println!("Creating safety snapshot...");
    create_snapshot()?;

    let safety_dir = resolve_snapshot("latest")?;
    let safety_manifest: SnapshotManifest =
        serde_json::from_slice(&fs::read(safety_dir.join("manifest.json"))?)?;

    println!("Safety snapshot: {}", safety_manifest.id);
    println!();

    for (index, (name, source, destination)) in restore_items.iter().enumerate() {
        replace_entry(source, destination, index).with_context(|| {
            format!(
                "Could not restore '{}'. Safety snapshot '{}' is available for recovery.",
                name, safety_manifest.id
            )
        })?;

        println!("Restored: {name}");
    }

    println!();
    println!("Restoration completed.");
    println!("Safety snapshot retained: {}", safety_manifest.id);

    Ok(())
}

fn diff_snapshot(snapshot: &str) -> Result<()> {
    let snapshot_dir = resolve_snapshot(snapshot)?;
    let manifest_path = snapshot_dir.join("manifest.json");

    let contents =
        fs::read_to_string(&manifest_path).context("Could not read snapshot manifest")?;

    let manifest: SnapshotManifest =
        serde_json::from_str(&contents).context("Snapshot manifest is invalid")?;

    let state = load_state()?;

    println!("DotPilot snapshot comparison");
    println!("Snapshot: {}", manifest.id);
    println!("Created:  {}", manifest.created_at.to_rfc3339());
    println!();

    let mut total_changes = 0;
    let mut compared = 0;

    for tracked in &state.tracked {
        let Some(saved) = manifest
            .entries
            .iter()
            .find(|entry| entry.name == tracked.name)
        else {
            println!("? {}: Not present in this snapshot", tracked.name);
            continue;
        };

        // Reject absolute paths and traversal components in manifest data.
        let mut components = saved.stored_path.components();
        let safe_relative =
            components.all(|component| matches!(component, std::path::Component::Normal(_)));

        if !safe_relative || saved.stored_path.as_os_str().is_empty() {
            bail!("Unsafe stored path in snapshot entry '{}'", saved.name);
        }

        let saved_path = snapshot_dir.join(&saved.stored_path);

        if !fs::symlink_metadata(&saved_path).is_ok() {
            bail!(
                "Snapshot data is missing for '{}': {}",
                saved.name,
                saved_path.display()
            );
        }

        if !fs::symlink_metadata(&tracked.path).is_ok() {
            println!("! {}: Current configuration is missing", tracked.name);
            total_changes += 1;
            compared += 1;
            continue;
        }

        println!("{}:", tracked.name);

        let changes = diff_configuration(&tracked.name, &saved_path, &tracked.path)?;

        if changes == 0 {
            println!("  No changes.");
        }

        total_changes += changes;
        compared += 1;
        println!();
    }

    println!("Configurations compared: {compared}");
    println!("Changes detected:        {total_changes}");

    if total_changes == 0 {
        println!("Everything matches this snapshot.");
    }

    Ok(())
}

#[cfg(test)]
mod diff_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        std::env::temp_dir().join(format!("dotpilot-test-{}-{nonce}", std::process::id()))
    }

    #[test]
    fn detects_text_changes() {
        let result = render_file_diff(
            "snapshot/config",
            "current/config",
            b"background=old\n",
            b"background=new\n",
        );

        assert!(result.contains("-background=old"));
        assert!(result.contains("+background=new"));
    }

    #[test]
    fn detects_binary_changes() {
        let result = render_file_diff("snapshot/image", "current/image", &[0, 1, 2], &[0, 1, 3]);

        assert!(result.contains("Binary or non-UTF-8 file changed"));
    }

    #[test]
    fn detects_utf8_control_bytes_as_binary() {
        let result = render_file_diff("snapshot/data", "current/data", &[0, 1, 2], &[0, 1, 3]);

        assert!(result.contains("Binary or non-UTF-8 file changed"));
    }

    #[test]
    fn collects_nested_files() {
        let root = temporary_directory();

        fs::create_dir_all(root.join("nested")).unwrap();
        fs::write(root.join("root.txt"), "root").unwrap();
        fs::write(root.join("nested/file.txt"), "nested").unwrap();

        let mut paths = BTreeSet::new();
        let result = collect_tree(&root, Path::new(""), &mut paths);

        assert!(result.is_ok());
        assert!(paths.contains(Path::new("root.txt")));
        assert!(paths.contains(Path::new("nested")));
        assert!(paths.contains(Path::new("nested/file.txt")));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn detects_added_and_removed_files() {
        let root = temporary_directory();
        let old = root.join("old");
        let current = root.join("current");

        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&current).unwrap();

        fs::write(old.join("removed.txt"), "old").unwrap();
        fs::write(current.join("added.txt"), "new").unwrap();

        let changes = diff_configuration("test", &old, &current).unwrap();

        assert_eq!(changes, 2);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn detects_modified_file_contents() {
        let root = temporary_directory();
        let old = root.join("old");
        let current = root.join("current");

        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&current).unwrap();

        fs::write(old.join("config.txt"), "before\n").unwrap();
        fs::write(current.join("config.txt"), "after\n").unwrap();

        let changes = diff_configuration("test", &old, &current).unwrap();

        assert_eq!(changes, 1);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn detects_file_permission_changes() {
        use std::os::unix::fs::PermissionsExt;

        let root = temporary_directory();
        let old = root.join("old");
        let current = root.join("current");

        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&current).unwrap();

        fs::write(old.join("script.sh"), "#!/bin/sh\n").unwrap();
        fs::write(current.join("script.sh"), "#!/bin/sh\n").unwrap();

        fs::set_permissions(old.join("script.sh"), fs::Permissions::from_mode(0o644)).unwrap();

        fs::set_permissions(current.join("script.sh"), fs::Permissions::from_mode(0o755)).unwrap();

        let changes = diff_configuration("test", &old, &current).unwrap();

        assert_eq!(changes, 1);
        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_symlinks_during_traversal() {
        use std::os::unix::fs::symlink;

        let root = temporary_directory();
        let outside = temporary_directory();

        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "outside").unwrap();

        symlink(&outside, root.join("external-link")).unwrap();

        let mut paths = BTreeSet::new();
        collect_tree(&root, Path::new(""), &mut paths).unwrap();

        assert!(paths.contains(Path::new("external-link")));
        assert!(!paths.contains(Path::new("external-link/secret.txt")));

        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(&outside).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn detects_symlink_target_changes() {
        use std::os::unix::fs::symlink;

        let root = temporary_directory();
        let old = root.join("old");
        let current = root.join("current");

        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&current).unwrap();

        symlink("first-target", old.join("link")).unwrap();
        symlink("second-target", current.join("link")).unwrap();

        let changes = diff_configuration("test", &old, &current).unwrap();

        assert_eq!(changes, 1);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn staging_failure_preserves_existing_configuration() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let missing_source = root.join("missing-snapshot.txt");
        let destination = root.join("current.txt");

        fs::write(&destination, "original configuration").unwrap();

        let result = replace_entry(&missing_source, &destination, 1001);

        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(&destination).unwrap(),
            "original configuration"
        );

        assert!(
            !root
                .join(format!(".dotpilot-restore-{}-1001", std::process::id()))
                .exists()
        );

        assert!(
            !root
                .join(format!(".dotpilot-backup-{}-1001", std::process::id()))
                .exists()
        );

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn missing_destination_cleans_staged_copy() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let source = root.join("snapshot.txt");
        let destination = root.join("missing-current.txt");

        fs::write(&source, "snapshot content").unwrap();

        let result = replace_entry(&source, &destination, 1002);

        assert!(result.is_err());
        assert!(!destination.exists());

        assert!(
            !root
                .join(format!(".dotpilot-restore-{}-1002", std::process::id()))
                .exists()
        );

        assert!(
            !root
                .join(format!(".dotpilot-backup-{}-1002", std::process::id()))
                .exists()
        );

        assert_eq!(fs::read_to_string(&source).unwrap(), "snapshot content");

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn safely_replaces_an_entry_in_temporary_directory() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let source = root.join("snapshot.txt");
        let destination = root.join("current.txt");

        fs::write(&source, "snapshot content").unwrap();
        fs::write(&destination, "current content").unwrap();

        replace_entry(&source, &destination, 999).unwrap();

        assert_eq!(
            fs::read_to_string(&destination).unwrap(),
            "snapshot content"
        );

        assert!(
            !root
                .join(format!(".dotpilot-backup-{}-999", std::process::id()))
                .exists()
        );

        fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn doctor_accepts_readable_file() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let file = root.join("config.toml");
        fs::write(&file, "theme = \"dark\"\n").unwrap();

        assert!(diagnose_path(&file).is_ok());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn doctor_reports_missing_path() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let missing = root.join("missing.conf");
        let result = diagnose_path(&missing);

        assert!(result.unwrap_err().contains("missing or inaccessible"));

        fs::remove_dir_all(&root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn doctor_detects_broken_symlink() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        let link = root.join("broken-link");
        symlink(root.join("does-not-exist"), &link).unwrap();

        let result = diagnose_path(&link);

        assert!(result.unwrap_err().contains("broken symlink"));

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn doctor_accepts_readable_directory() {
        let root = temporary_directory();
        fs::create_dir_all(&root).unwrap();

        assert!(diagnose_path(&root).is_ok());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn history_events_are_sorted_newest_first() {
        let older = DateTime::parse_from_rfc3339("2026-12-29T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let newer = DateTime::parse_from_rfc3339("2026-12-30T10:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        let mut events = vec![
            (older, "SNAPSHOT".to_string(), "older".to_string()),
            (newer, "WORK SESSION".to_string(), "newer".to_string()),
        ];

        sort_history_events(&mut events);

        assert_eq!(events[0].2, "newer");
        assert_eq!(events[1].2, "older");
    }
}

fn diagnose_path(path: &Path) -> std::result::Result<(), String> {
    let link_metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("missing or inaccessible path: {error}"))?;

    let metadata = fs::metadata(path).map_err(|error| {
        if link_metadata.file_type().is_symlink() {
            format!("broken symlink: {error}")
        } else {
            format!("cannot inspect path: {error}")
        }
    })?;

    if metadata.is_file() {
        fs::File::open(path).map_err(|error| format!("unreadable file: {error}"))?;
        return Ok(());
    }

    if metadata.is_dir() {
        let mut entries =
            fs::read_dir(path).map_err(|error| format!("unreadable directory: {error}"))?;

        if let Some(entry) = entries.next() {
            entry.map_err(|error| format!("cannot read directory entry: {error}"))?;
        }

        return Ok(());
    }

    Err("unsupported filesystem object".to_string())
}

fn doctor() -> Result<()> {
    let state = load_state()?;

    println!("DotPilot Doctor");
    println!("===============");
    println!();

    if state.tracked.is_empty() {
        println!("No configurations are tracked yet.");
        println!("Use `dotpilot track <path>` to register one.");
        return Ok(());
    }

    let mut healthy = 0usize;
    let mut issues = 0usize;

    for tracked in &state.tracked {
        match diagnose_path(&tracked.path) {
            Ok(()) => {
                healthy += 1;
                println!("[OK]    {} ({})", tracked.name, tracked.path.display());
            }
            Err(reason) => {
                issues += 1;
                println!("[ISSUE] {} ({})", tracked.name, tracked.path.display());
                println!("        {reason}");
            }
        }
    }

    println!();
    println!("========== SUMMARY ==========");
    println!("Tracked configurations: {}", state.tracked.len());
    println!("Healthy:                {healthy}");
    println!("Issues:                 {issues}");

    if issues == 0 {
        println!();
        println!("All tracked configurations look healthy.");
    } else {
        println!();
        println!("Some configurations need attention.");
    }

    Ok(())
}

#[derive(Debug)]
struct AuditFinding {
    severity: &'static str,
    category: &'static str,
    path: String,
    line: usize,
    evidence: String,
    recommendation: &'static str,
}

const AUDIT_MAX_FILE_SIZE: u64 = 1024 * 1024;

fn audit_text(path: &str, contents: &str, profile: &str, findings: &mut Vec<AuditFinding>) {
    let security_checks = profile != "lightweight";
    let performance_checks = profile != "security";

    for (index, original) in contents.lines().enumerate() {
        let line = original.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let lower = line.to_ascii_lowercase();
        let line_number = index + 1;

        let mut add = |severity, category, recommendation| {
            findings.push(AuditFinding {
                severity,
                category,
                path: path.to_owned(),
                line: line_number,
                evidence: line.chars().take(180).collect(),
                recommendation,
            });
        };

        if security_checks {
            let remote_fetch = lower.contains("curl") || lower.contains("wget");
            let shell_pipe =
                lower.contains('|') && (lower.contains("sh") || lower.contains("bash"));

            if remote_fetch && shell_pipe {
                add(
                    "HIGH",
                    "REMOTE EXECUTION",
                    "Review the downloaded content and its source before executing it.",
                );
            }

            if lower.contains("rm -rf") {
                add(
                    "HIGH",
                    "DESTRUCTIVE COMMAND",
                    "Review the target expansion and ensure the deletion is intentional.",
                );
            }

            if lower.contains("chmod 777") {
                add(
                    "HIGH",
                    "PERMISSIONS",
                    "Prefer the narrowest permissions required by the file.",
                );
            }

            let path_assignment = lower.starts_with("path=") || lower.starts_with("export path=");

            if path_assignment && !line.contains("$PATH") && !line.contains("${PATH}") {
                add(
                    "MEDIUM",
                    "PATH OVERRIDE",
                    "Check whether replacing the existing PATH is intentional.",
                );
            }

            if line.contains("/home/") {
                add(
                    "LOW",
                    "HARDCODED HOME",
                    "Consider using $HOME or an XDG directory where appropriate.",
                );
            }

            if lower.contains("sudo ") || lower.starts_with("sudo\t") {
                add(
                    "MEDIUM",
                    "PRIVILEGED COMMAND",
                    "Check why elevated privileges are needed and whether they are necessary.",
                );
            }
        }

        if performance_checks {
            if lower.contains("interval: 1")
                || lower.contains("interval = 1")
                || lower.contains("interval=1")
            {
                add(
                    "MEDIUM",
                    "FREQUENT POLLING",
                    "Review whether a one-second polling interval is necessary.",
                );
            }

            if lower.contains("exec-once") || lower.contains("exec =") {
                add(
                    "INFO",
                    "STARTUP COMMAND",
                    "Review startup commands and avoid launching duplicate processes.",
                );
            }

            if lower.contains("blur") {
                add(
                    "INFO",
                    "GRAPHICS EFFECT",
                    "Review blur usage if GPU resources are limited.",
                );
            }

            if lower.contains("animation") {
                add(
                    "INFO",
                    "ANIMATION",
                    "Review animation settings if smooth performance is a priority.",
                );
            }

            if lower.contains("shadow") {
                add(
                    "INFO",
                    "SHADOW EFFECT",
                    "Review shadow effects if graphics performance is constrained.",
                );
            }
        }
    }
}

fn audit_scan_file(
    root: &Path,
    path: &Path,
    profile: &str,
    findings: &mut Vec<AuditFinding>,
    scanned: &mut usize,
    skipped: &mut usize,
) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;

    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        *skipped += 1;
        return Ok(());
    }

    if metadata.len() > AUDIT_MAX_FILE_SIZE {
        *skipped += 1;
        return Ok(());
    }

    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(_) => {
            *skipped += 1;
            return Ok(());
        }
    };

    *scanned += 1;

    let display_path = if root.is_dir() {
        path.strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string()
    } else {
        path.display().to_string()
    };

    audit_text(&display_path, &contents, profile, findings);
    Ok(())
}

fn audit_walk(
    root: &Path,
    current: &Path,
    profile: &str,
    findings: &mut Vec<AuditFinding>,
    scanned: &mut usize,
    skipped: &mut usize,
) -> Result<()> {
    let metadata = fs::symlink_metadata(current)?;

    if metadata.file_type().is_symlink() {
        *skipped += 1;
        return Ok(());
    }

    if metadata.file_type().is_file() {
        return audit_scan_file(root, current, profile, findings, scanned, skipped);
    }

    if !metadata.file_type().is_dir() {
        *skipped += 1;
        return Ok(());
    }

    let mut entries = fs::read_dir(current)?.collect::<std::io::Result<Vec<_>>>()?;

    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        audit_walk(root, &entry.path(), profile, findings, scanned, skipped)?;
    }

    Ok(())
}

fn audit_path(path: &Path, profile: &str) -> Result<()> {
    if !matches!(profile, "balanced" | "security" | "lightweight") {
        bail!("Unknown audit profile: {profile}");
    }

    let metadata = fs::symlink_metadata(path)
        .with_context(|| format!("Could not inspect {}", path.display()))?;

    if metadata.file_type().is_symlink() {
        bail!("Audit root must not be a symbolic link.");
    }

    if !metadata.file_type().is_file() && !metadata.file_type().is_dir() {
        bail!("Audit target must be a regular file or directory.");
    }

    let mut findings = Vec::new();
    let mut scanned = 0usize;
    let mut skipped = 0usize;

    audit_walk(
        path,
        path,
        profile,
        &mut findings,
        &mut scanned,
        &mut skipped,
    )?;

    output_header("DOTPILOT CONFIG AUDIT", "READ-ONLY STATIC ANALYSIS");
    output_info("Target:", &path.display().to_string());
    output_info("Profile:", profile);
    output_info("Files scanned:", &scanned.to_string());
    output_info("Files skipped:", &skipped.to_string());

    let high = findings
        .iter()
        .filter(|item| item.severity == "HIGH")
        .count();
    let medium = findings
        .iter()
        .filter(|item| item.severity == "MEDIUM")
        .count();
    let low = findings
        .iter()
        .filter(|item| item.severity == "LOW")
        .count();
    let info = findings
        .iter()
        .filter(|item| item.severity == "INFO")
        .count();

    output_section("FINDINGS");
    output_info("HIGH:", &high.to_string());
    output_info("MEDIUM:", &medium.to_string());
    output_info("LOW:", &low.to_string());
    output_info("INFO:", &info.to_string());

    for finding in &findings {
        println!();
        println!(
            "  {} [{}] {}",
            terminal_color(
                match finding.severity {
                    "HIGH" => "1;31",
                    "MEDIUM" => "1;33",
                    "LOW" => "33",
                    _ => "36",
                },
                finding.severity,
            ),
            finding.category,
            finding.path
        );
        println!("  Line: {}", finding.line);
        println!("  Evidence: {}", finding.evidence);
        println!("  Review: {}", finding.recommendation);
    }

    output_section("RESULT");

    if findings.is_empty() {
        output_success("No configured checks were triggered.");
    } else {
        output_info("Total findings:", &findings.len().to_string());
    }

    println!();
    println!("  Static analysis is advisory, not a security certification.");
    println!("  DotPilot did not execute or modify any scanned file.");

    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum ValidationKind {
    Json,
    Toml,
    Shell,
    Lua,
    Yaml,
    Systemd,
    Unsupported,
}

fn validation_kind(path: &Path) -> ValidationKind {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match extension.as_str() {
        "json" => ValidationKind::Json,
        "toml" => ValidationKind::Toml,
        "sh" | "bash" => ValidationKind::Shell,
        "lua" => ValidationKind::Lua,
        "yaml" | "yml" => ValidationKind::Yaml,
        "service" | "timer" | "socket" | "target" | "mount" | "automount" | "path" | "slice"
        | "scope" => ValidationKind::Systemd,
        _ => ValidationKind::Unsupported,
    }
}

fn executable_available(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|directory| {
                let candidate = directory.join(name);
                candidate.is_file()
            })
        })
        .unwrap_or(false)
}

#[derive(Debug)]
struct ValidationResult {
    status: &'static str,
    diagnostics: Vec<String>,
}

fn validation_result(status: &'static str) -> ValidationResult {
    ValidationResult {
        status,
        diagnostics: Vec::new(),
    }
}

fn collect_diagnostics(output: &std::process::Output) -> Vec<String> {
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

    const MAX_DIAGNOSTIC_BYTES: usize = 4096;
    const MAX_DIAGNOSTIC_LINES: usize = 12;

    let truncated = combined.len() > MAX_DIAGNOSTIC_BYTES;
    if truncated {
        let mut boundary = MAX_DIAGNOSTIC_BYTES;
        while !combined.is_char_boundary(boundary) {
            boundary -= 1;
        }
        combined.truncate(boundary);
    }

    let mut lines: Vec<String> = combined
        .lines()
        .take(MAX_DIAGNOSTIC_LINES)
        .map(|line| line.to_owned())
        .collect();

    if truncated || combined.lines().count() > MAX_DIAGNOSTIC_LINES {
        lines.push("... diagnostics truncated".to_owned());
    }

    lines
}

fn validate_file(path: &Path) -> Result<ValidationResult> {
    let kind = validation_kind(path);

    if kind == ValidationKind::Unsupported {
        return Ok(validation_result("UNSUPPORTED"));
    }

    let (program, args, failure_status): (&str, Vec<String>, &'static str) = match kind {
        ValidationKind::Json => {
            if !executable_available("python3") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (python3)"));
            }

            (
                "python3",
                vec![
                    "-c".into(),
                    "import json,sys; json.load(open(sys.argv[1], encoding='utf-8'))".into(),
                    path.to_string_lossy().into_owned(),
                ],
                "INVALID",
            )
        }
        ValidationKind::Toml => {
            if !executable_available("python3") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (python3)"));
            }

            (
                "python3",
                vec![
                    "-c".into(),
                    "import sys,tomllib; tomllib.load(open(sys.argv[1], 'rb'))".into(),
                    path.to_string_lossy().into_owned(),
                ],
                "INVALID",
            )
        }
        ValidationKind::Shell => {
            if !executable_available("bash") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (bash)"));
            }

            (
                "bash",
                vec!["-n".into(), path.to_string_lossy().into_owned()],
                "INVALID",
            )
        }
        ValidationKind::Lua => {
            if !executable_available("luac") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (luac)"));
            }

            (
                "luac",
                vec!["-p".into(), path.to_string_lossy().into_owned()],
                "INVALID",
            )
        }
        ValidationKind::Yaml => {
            if !executable_available("yamllint") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (yamllint)"));
            }

            (
                "yamllint",
                vec![
                    "-f".into(),
                    "parsable".into(),
                    path.to_string_lossy().into_owned(),
                ],
                "LINT FAILED",
            )
        }
        ValidationKind::Systemd => {
            if !executable_available("systemd-analyze") {
                return Ok(validation_result("VALIDATOR UNAVAILABLE (systemd-analyze)"));
            }

            (
                "systemd-analyze",
                vec!["verify".into(), path.to_string_lossy().into_owned()],
                "INVALID",
            )
        }
        ValidationKind::Unsupported => return Ok(validation_result("UNSUPPORTED")),
    };

    let output = std::process::Command::new(program)
        .args(&args)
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

fn collect_validation_files(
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

fn validate_path(path: &Path) -> Result<()> {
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

    let mut valid = 0usize;
    let mut invalid = 0usize;
    let mut lint_failed = 0usize;
    let mut unsupported = 0usize;
    let mut unavailable = 0usize;

    output_header("DOTPILOT VALIDATION", "NATIVE CONFIGURATION CHECKS");
    output_info("Target:", &path.display().to_string());

    for file in &files {
        let result = validate_file(file)?;
        let display = file.display().to_string();

        println!();
        println!("  [{}] {}", result.status, display);

        for diagnostic in &result.diagnostics {
            println!("      {diagnostic}");
        }

        match result.status {
            "VALID" => valid += 1,
            "INVALID" => invalid += 1,
            "LINT FAILED" => lint_failed += 1,
            "UNSUPPORTED" => unsupported += 1,
            _ => unavailable += 1,
        }
    }

    output_section("SUMMARY");
    output_info("Files examined:", &files.len().to_string());
    output_info("Valid:", &valid.to_string());
    output_info("Invalid:", &invalid.to_string());
    output_info("Lint failed:", &lint_failed.to_string());
    output_info("Unsupported:", &unsupported.to_string());
    output_info("Validator unavailable:", &unavailable.to_string());
    output_info("Skipped:", &skipped.to_string());

    println!();
    println!("  Validation does not modify configuration files.");
    println!("  Unsupported formats are not considered validated.");
    println!("  YAML lint failures may include style issues, not only syntax errors.");

    Ok(())
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_directory() -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        let directory = std::env::temp_dir().join(format!(
            "dotpilot-validation-{}-{unique}",
            std::process::id()
        ));

        fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn detects_supported_formats() {
        assert_eq!(
            validation_kind(Path::new("config.json")),
            ValidationKind::Json
        );
        assert_eq!(
            validation_kind(Path::new("config.toml")),
            ValidationKind::Toml
        );
        assert_eq!(
            validation_kind(Path::new("script.sh")),
            ValidationKind::Shell
        );
        assert_eq!(
            validation_kind(Path::new("config.lua")),
            ValidationKind::Lua
        );
        assert_eq!(
            validation_kind(Path::new("config.yaml")),
            ValidationKind::Yaml
        );
        assert_eq!(
            validation_kind(Path::new("example.service")),
            ValidationKind::Systemd
        );
    }

    #[test]
    fn rejects_unknown_extensions() {
        assert_eq!(
            validation_kind(Path::new("config.custom")),
            ValidationKind::Unsupported
        );
    }

    #[test]
    fn reports_json_parser_diagnostics_without_modifying_file() {
        if !executable_available("python3") {
            return;
        }

        let directory = fixture_directory();
        let file = directory.join("broken.json");
        let original = r#"{"name":}"#;
        fs::write(&file, original).unwrap();

        let result = validate_file(&file).unwrap();

        assert_eq!(result.status, "INVALID");
        assert!(!result.diagnostics.is_empty());
        assert!(
            result.diagnostics.iter().any(|line| {
                line.contains("JSON") || line.contains("json") || line.contains("line")
            }),
            "Expected useful JSON parser diagnostics: {:?}",
            result.diagnostics
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), original);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reports_valid_json_without_diagnostics() {
        if !executable_available("python3") {
            return;
        }

        let directory = fixture_directory();
        let file = directory.join("valid.json");
        fs::write(&file, r#"{"name":"dotpilot","enabled":true}"#).unwrap();

        let result = validate_file(&file).unwrap();

        assert_eq!(result.status, "VALID");
        assert!(result.diagnostics.is_empty());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reports_shell_syntax_errors_with_diagnostics() {
        if !executable_available("bash") {
            return;
        }

        let directory = fixture_directory();
        let file = directory.join("broken.sh");
        fs::write(&file, "if then\n  echo broken\nfi\n").unwrap();

        let result = validate_file(&file).unwrap();

        assert_eq!(result.status, "INVALID");
        assert!(!result.diagnostics.is_empty());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn unsupported_files_are_not_run() {
        let directory = fixture_directory();
        let file = directory.join("notes.custom");
        fs::write(&file, "ordinary text").unwrap();

        let result = validate_file(&file).unwrap();

        assert_eq!(result.status, "UNSUPPORTED");
        assert!(result.diagnostics.is_empty());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn diagnostics_are_bounded() {
        let output = std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: vec![b'x'; 10_000],
            stderr: Vec::new(),
        };

        let diagnostics = collect_diagnostics(&output);

        assert!(diagnostics.len() <= 13);
        assert!(diagnostics.last().unwrap().contains("truncated"));
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init => initialize(),
        Command::Track { path, name } => track(path, name),
        Command::Status => status(),
        Command::Doctor => doctor(),
        Command::Snapshot => create_snapshot(),
        Command::Snapshots => list_snapshots(),
        Command::History { limit } => history(limit),
        Command::Diff { snapshot } => diff_snapshot(&snapshot),
        Command::Audit { path, profile } => audit_path(&path, &profile),
        Command::Validate { path } => validate_path(&path),
        Command::Restore { snapshot, yes } => restore_snapshot(&snapshot, yes),
        Command::Profile { command } => match command {
            ProfileCommand::Create { name } => profile_create(name),
            ProfileCommand::List => profile_list(),
            ProfileCommand::Show { name } => profile_show(&name),
            ProfileCommand::Add { name, tracked } => profile_add(&name, &tracked),
            ProfileCommand::Remove { name, tracked } => profile_remove(&name, &tracked),
            ProfileCommand::Delete { name } => profile_delete(&name),
        },
        Command::Time { command } => match command {
            TimeCommand::Start { name } => time_start(name),
            TimeCommand::Stop => time_stop(),
            TimeCommand::Report => time_report(),
        },
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;

    #[test]
    fn detects_security_review_patterns() {
        let input = r#"
curl https://example.invalid/script.sh | bash
rm -rf "$HOME/cache"
chmod 777 file
export PATH=/custom/bin
sudo systemctl restart example
"#;

        let mut findings = Vec::new();
        audit_text("sample.conf", input, "balanced", &mut findings);

        assert!(findings.iter().any(|f| f.category == "REMOTE EXECUTION"));
        assert!(findings.iter().any(|f| f.category == "DESTRUCTIVE COMMAND"));
        assert!(findings.iter().any(|f| f.category == "PERMISSIONS"));
        assert!(findings.iter().any(|f| f.category == "PATH OVERRIDE"));
        assert!(findings.iter().any(|f| f.category == "PRIVILEGED COMMAND"));
    }

    #[test]
    fn security_profile_excludes_performance_checks() {
        let mut findings = Vec::new();

        audit_text(
            "hyprland.conf",
            "blur = true\nanimation = enabled\ninterval = 1\n",
            "security",
            &mut findings,
        );

        assert!(findings.is_empty());
    }

    #[test]
    fn lightweight_profile_includes_performance_checks() {
        let mut findings = Vec::new();

        audit_text(
            "hyprland.conf",
            "blur = true\nanimation = enabled\ninterval = 1\n",
            "lightweight",
            &mut findings,
        );

        assert!(findings.iter().any(|f| f.category == "GRAPHICS EFFECT"));
        assert!(findings.iter().any(|f| f.category == "ANIMATION"));
        assert!(findings.iter().any(|f| f.category == "FREQUENT POLLING"));
    }

    #[test]
    fn preserves_existing_path_when_appending() {
        let mut findings = Vec::new();

        audit_text(
            "shell.conf",
            "export PATH=\"$HOME/bin:$PATH\"\n",
            "security",
            &mut findings,
        );

        assert!(!findings.iter().any(|f| f.category == "PATH OVERRIDE"));
    }

    #[test]
    fn clean_configuration_has_no_findings() {
        let mut findings = Vec::new();

        audit_text(
            "config.conf",
            "background = #252522\nfont_size = 12\n",
            "balanced",
            &mut findings,
        );

        assert!(findings.is_empty());
    }
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn profile_names_accept_portable_identifiers() {
        assert!(validate_profile_name("workstation-2026").is_ok());
        assert!(validate_profile_name("my_rice.v2").is_ok());
        assert!(validate_profile_name("").is_err());
        assert!(validate_profile_name("two words").is_err());
        assert!(validate_profile_name("name/with/slash").is_err());
    }

    #[test]
    fn profile_membership_rejects_duplicates_and_removes_entries() {
        let mut profile = Profile {
            name: "workstation".to_owned(),
            entries: vec!["waybar".to_owned()],
        };

        assert!(add_profile_entry(&mut profile, "kitty").is_ok());
        assert!(add_profile_entry(&mut profile, "kitty").is_err());
        assert!(remove_profile_entry(&mut profile, "waybar"));
        assert!(!remove_profile_entry(&mut profile, "missing"));
        assert_eq!(profile.entries, vec!["kitty"]);
    }

    #[test]
    fn old_state_without_profiles_deserializes() {
        let json = r#"{"tracked":[],"sessions":[],"active":null}"#;
        let state: State = serde_json::from_str(json).expect("legacy state should load");
        assert!(state.profiles.is_empty());
    }
}

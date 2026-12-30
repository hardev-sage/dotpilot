use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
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

    /// Create a snapshot of all registered configurations.
    Snapshot,

    /// List saved snapshots.
    Snapshots,

    /// Manage dotfile time tracking.
    Time {
        #[command(subcommand)]
        command: TimeCommand,
    },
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

fn initialize() -> Result<()> {
    let path = state_path()?;

    fs::create_dir_all(path.parent().context("Invalid data directory")?)?;

    if !path.exists() {
        save_state(&State::default())?;
    }

    fs::create_dir_all(snapshots_dir()?)?;

    println!("DotPilot initialized.");
    println!("Data: {}", data_dir()?.display());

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

    println!("Tracked: {resolved_name}");
    println!("Path: {}", canonical.display());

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

    println!("Timer started for '{name}'.");
    println!("Started at: {}", started_at.to_rfc3339());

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

    println!("Timer stopped for '{}'.", active.name);
    println!("Session duration: {}", format_duration(seconds));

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

    println!("\nSnapshot created: {id}");
    println!("Location: {}", final_dir.display());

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

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init => initialize(),
        Command::Track { path, name } => track(path, name),
        Command::Status => status(),
        Command::Snapshot => create_snapshot(),
        Command::Snapshots => list_snapshots(),
        Command::Time { command } => match command {
            TimeCommand::Start { name } => time_start(name),
            TimeCommand::Stop => time_stop(),
            TimeCommand::Report => time_report(),
        },
    }
}

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};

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

fn state_path() -> Result<PathBuf> {
    let base = dirs::data_dir().context("Could not locate your local data directory")?;

    Ok(base.join("dotpilot").join("state.json"))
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

    println!("DotPilot initialized.");
    println!("Data: {}", path.display());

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

fn time_start(name: String) -> Result<()> {
    let mut state = load_state()?;

    if state.active.is_some() {
        bail!("A timer is already running. Stop it first.");
    }

    if !state.tracked.iter().any(|item| item.name == name) {
        bail!("'{name}' is not tracked. Register it with 'dotpilot track' first.");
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

fn format_duration(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let remaining = seconds % 60;

    format!("{hours}h {minutes}m {remaining}s")
}

fn time_report() -> Result<()> {
    let state = load_state()?;
    let mut totals: BTreeMap<String, i64> = BTreeMap::new();

    for session in &state.sessions {
        *totals.entry(session.name.clone()).or_default() += session.seconds;
    }

    if totals.is_empty() && state.active.is_none() {
        println!("No time-tracking sessions yet.");
        println!("Start one with: dotpilot time start waybar");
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

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init => initialize(),
        Command::Track { path, name } => track(path, name),
        Command::Status => status(),
        Command::Time { command } => match command {
            TimeCommand::Start { name } => time_start(name),
            TimeCommand::Stop => time_stop(),
            TimeCommand::Report => time_report(),
        },
    }
}

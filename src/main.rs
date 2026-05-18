// Unlicense — cochranblock.org
// Contributors: GotEmCoach, KOVA, Claude Opus 4.6
//! tmux-harness — AI orchestration via tmux + Claude Code.
//! LangChain replacement. Zero Python. Zero cloud.
//! Each pane = one AI agent siloed to a project directory.

use clap::Parser;
use std::process::Command;

const DEFAULT_SESSION: &str = "kova-c2";

#[derive(Parser)]
#[command(name = "tmux-harness", about = "AI fleet orchestration via tmux. LangChain is dead.")]
enum Cmd {
    /// Initialize a new fleet session with project panes
    Init {
        /// Session name
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Config file listing projects (one per line: name:/path/to/dir)
        #[arg(short, long, default_value = "fleet.toml")]
        config: String,
    },
    /// Dispatch a task to a single pane (with retry + backoff)
    Dispatch {
        /// Window name or index
        window: String,
        /// The task message
        message: String,
        /// Session name
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Open a live-follow split in C2 window 0 and snap focus back to C2.
        /// Split auto-closes when target returns IDLE.
        #[arg(short, long)]
        follow: bool,
    },
    /// Broadcast a task to all panes (staggered)
    Broadcast {
        /// The task message
        message: String,
        /// Seconds between each pane
        #[arg(short = 'g', long, default_value = "5")]
        stagger: u64,
        /// Session name
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Sponge mesh broadcast — skip rate-limited panes, retry with backoff
    Sponge {
        message: String,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Show fleet status — which panes are working, idle, or stuck
    Status {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Peek at a pane's recent output
    Peek {
        window: String,
        #[arg(short, long, default_value = "20")]
        lines: usize,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Live-follow a pane's output in-place (clears + redraws every second).
    /// Auto-exits after the target returns IDLE (following at least one tick of work).
    /// Typically invoked inside a tmux split by `dispatch --follow`.
    Follow {
        /// Window name or index to follow
        window: String,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Lines of scrollback to render
        #[arg(short, long, default_value = "60")]
        lines: usize,
        /// Run forever — do not auto-close when target IDLEs
        #[arg(long)]
        no_auto_close: bool,
    },
    /// Open a live-follow split on a pane in C2 window 0 WITHOUT dispatching.
    /// Snaps focus back to C2. Split auto-closes when target IDLEs.
    Watch {
        /// Window name or index to watch
        window: String,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Split size as percentage of C2 window width
        #[arg(short, long, default_value = "40")]
        pct: u16,
    },
    /// Start the unblock daemon — auto-approves permission prompts + flushes pasted text
    Unblock {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Watch every live tmux session (overrides --session)
        #[arg(short, long)]
        all: bool,
        /// Detect and log dialogs but never send keys. Use this to verify the
        /// heuristic against your live tmux setup before letting the daemon fire.
        #[arg(short = 'n', long)]
        dry_run: bool,
        /// Poll interval in seconds
        #[arg(short = 'i', long, default_value = "3")]
        interval: u64,
    },
    /// QA sweep — send compile + test + clippy to all panes
    Qa {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Export fleet layout as markdown
    Layout {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Switch to mobile mode — compact status, bottom bar, hide idle windows
    Mobile {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Switch to desktop mode — full status bar, top position
    Desktop {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Focus a project window, hide all others. Auto-return to C2 when command finishes.
    Focus {
        /// Window name or index
        window: String,
        /// Optional command to run (auto-returns to C2 on completion)
        #[arg(short, long)]
        cmd: Option<String>,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Return to C2 and minimize all project windows
    Home {
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Push a task onto a pane's backlog stack
    Push {
        /// Window name
        window: String,
        /// Task description
        task: String,
    },
    /// Pop the top task from a pane's backlog and dispatch it
    Pop {
        /// Window name
        window: String,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
    },
    /// Show a pane's backlog stack (top = next)
    Backlog {
        /// Window name (omit for all panes)
        window: Option<String>,
    },
    /// Clear a pane's backlog
    Clear {
        /// Window name
        window: String,
    },
    /// Drain: pop and dispatch all tasks from a pane's backlog (staggered, waits for idle)
    Drain {
        /// Window name
        window: String,
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Seconds to wait between polling for idle
        #[arg(short = 'i', long, default_value = "10")]
        interval: u64,
    },
    /// Scaffold a fleet.toml by scanning for git repos in a directory
    Scaffold {
        /// Directory to scan for git projects
        #[arg(short, long, default_value = "~")]
        dir: String,
        /// Output file
        #[arg(short, long, default_value = "fleet.toml")]
        output: String,
        /// Session name to embed in config
        #[arg(short, long, default_value = DEFAULT_SESSION)]
        session: String,
        /// Max depth to scan
        #[arg(long, default_value = "1")]
        depth: usize,
    },
}

fn main() -> anyhow::Result<()> {
    let cmd = Cmd::parse();
    match cmd {
        Cmd::Init { session, config } => init::f0(&session, &config),
        Cmd::Dispatch { window, message, session, follow } => dispatch::f10(&session, &window, &message, follow),
        Cmd::Broadcast { message, stagger, session } => broadcast::f20(&session, &message, stagger),
        Cmd::Sponge { message, session } => sponge::f30(&session, &message),
        Cmd::Status { session } => status::f40(&session),
        Cmd::Peek { window, lines, session } => peek::f50(&session, &window, lines),
        Cmd::Follow { window, session, lines, no_auto_close } => follow::f55(&session, &window, lines, !no_auto_close),
        Cmd::Watch { window, session, pct } => follow::f56(&session, &window, pct),
        Cmd::Unblock { session, all, dry_run, interval } => unblock::f60(&session, all, dry_run, interval),
        Cmd::Qa { session } => qa::f70(&session),
        Cmd::Layout { session } => layout::f80(&session),
        Cmd::Mobile { session } => mode::f90(&session),
        Cmd::Desktop { session } => mode::f91(&session),
        Cmd::Focus { window, cmd, session } => focus::f100(&session, &window, cmd.as_deref()),
        Cmd::Home { session } => focus::f101(&session),
        Cmd::Push { window, task } => backlog::f110(&window, &task),
        Cmd::Pop { window, session } => backlog::f111(&window, &session),
        Cmd::Backlog { window } => backlog::f112(window.as_deref()),
        Cmd::Clear { window } => backlog::f113(&window),
        Cmd::Drain { window, session, interval } => backlog::f114(&window, &session, interval),
        Cmd::Scaffold { dir, output, session, depth } => scaffold::f120(&dir, &output, &session, depth),
    }
}

/// f1: Run a tmux command, return stdout
fn tmux(args: &[&str]) -> anyhow::Result<String> {
    let out = Command::new("tmux").args(args).output()?;
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// f2: Send keys to a pane
fn send_keys(session: &str, window: &str, msg: &str) -> anyhow::Result<()> {
    let target = format!("{}:{}", session, window);
    if msg.is_empty() {
        // Empty msg = just press Enter (used to flush [Pasted text] blocks).
        Command::new("tmux")
            .args(["send-keys", "-t", &target, "Enter"])
            .status()?;
    } else {
        // C-u clears any pre-filled suggestion in Claude Code's input box before we
        // type. Without it, post-2026 builds concatenate auto-fill text onto our
        // keystrokes and produce garbage prompts on freshly-spawned panes.
        Command::new("tmux")
            .args(["send-keys", "-t", &target, "C-u", msg, "Enter"])
            .status()?;
    }
    Ok(())
}

/// f3: Capture pane output
/// Capture the pane's currently visible region (no scrollback).
///
/// Earlier versions used `-S -<lines>` to also pull scrollback, which made
/// has_approval_prompt false-fire when an operator pane (e.g. C2 running
/// `tmux-harness peek` or `capture-pane`) had OTHER panes' dialog text in
/// its own scrollback. Visible-only is what reflects current pane state.
/// The `_lines` parameter is retained for call-site compatibility.
fn capture_pane(session: &str, window: &str, _lines: usize) -> anyhow::Result<String> {
    let out = Command::new("tmux")
        .args(["capture-pane", "-t", &format!("{}:{}", session, window), "-p"])
        .output()?;
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// f4: Check if pane is idle (at shell prompt or Claude Code empty prompt)
fn is_idle(session: &str, window: &str) -> bool {
    capture_pane(session, window, 30)
        .map(|s| {
            // Strip trailing blank lines (Claude Code leaves empty terminal space below prompt)
            let non_empty: Vec<&str> = s.lines().rev().skip_while(|l| l.trim().is_empty()).collect();
            non_empty.iter().take(6).any(|l| l.contains("❯"))
        })
        .unwrap_or(false)
}

/// f5: Check if pane has stuck pasted text
fn has_pasted_text(session: &str, window: &str) -> bool {
    capture_pane(session, window, 10)
        .map(|s| s.contains("Pasted text"))
        .unwrap_or(false)
}

/// f6: Check if pane hit rate limit
fn is_rate_limited(session: &str, window: &str) -> bool {
    capture_pane(session, window, 10)
        .map(|s| s.contains("Rate limit"))
        .unwrap_or(false)
}

/// f7: Check if pane has any approval prompt (permission, plan, trust, allow).
///
/// Gate on TWO conditions:
///   1. "Esc to cancel" (the dialog footer) appears in the visible region,
///      AND everything below it is either blank or a task-list line (the
///      Claude Code UI renders the active TodoWrite plan below the dialog
///      footer with markers like "✔", "◼", "◻", "N tasks ..."). The
///      task-list-or-blank rule preserves the original recursive-fire guard:
///      a shell pane that echoed `capture-pane` output has a bash prompt
///      below the echoed footer, which won't match task-list shape, so it
///      still rejects. Idle Claude panes end with "esc to interrupt" or
///      "? for shortcuts" — no "Esc to cancel" at all.
///   2. One of the prompt phrases ("Do you want to proceed", etc) appears
///      somewhere in the visible pane.
fn has_approval_prompt(session: &str, window: &str) -> bool {
    match capture_pane(session, window, 0) {
        Ok(s) => visible_has_approval_prompt(&s),
        Err(_) => false,
    }
}

fn visible_has_approval_prompt(visible: &str) -> bool {
    // Claude Code's dialog mode REPLACES the normal input bar — so the
    // lowercase "esc to interrupt" footer can't legitimately appear in the
    // same pane render as the dialog's "Esc to cancel". If both are visible,
    // the dialog text is echoed scrollback from another pane.
    if visible.contains("esc to interrupt") {
        return false;
    }
    let lines: Vec<&str> = visible.lines().collect();
    let footer_idx = match lines.iter().rposition(|l| l.contains("Esc to cancel")) {
        Some(i) => i,
        None => return false,
    };
    for line in &lines[footer_idx + 1..] {
        if !is_task_list_or_blank(line) {
            return false;
        }
    }
    visible.contains("Do you want to proceed")
        || visible.contains("Would you like to proceed")
        || visible.contains("Yes, auto-accept")
        || visible.contains("Yes, and don")
        || visible.contains("Yes, allow")
        || visible.contains("Trust this folder")
}

/// Lines Claude Code renders for the active TodoWrite plan beneath the dialog
/// footer. Anything not matching this shape (e.g. a bash `$` prompt left by
/// echoed `capture-pane` output) means we're not looking at a real dialog.
fn is_task_list_or_blank(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return true;
    }
    // Task rows: "✔ done", "◼ in-progress", "◻ open" (sometimes with a
    // leading "  ◼" indent — trim already stripped it).
    if let Some(first) = trimmed.chars().next() {
        if first == '✔' || first == '◼' || first == '◻' {
            return true;
        }
    }
    // Header row: "N tasks (X done, Y in progress, Z open)".
    if trimmed.contains(" tasks ")
        && (trimmed.contains("done") || trimmed.contains("in progress") || trimmed.contains("open"))
    {
        return true;
    }
    // Overflow indicator when the plan has more rows than fit: "  … +3 more".
    if trimmed.starts_with("…") || trimmed.starts_with("...") {
        return true;
    }
    false
}

/// f8: Detect which option to pick. Returns "1" for most prompts,
/// "2" for "allow from this project" prompts (broader permission).
fn pick_option(session: &str, window: &str) -> &'static str {
    let text = capture_pane(session, window, 15).unwrap_or_default();
    // If there's a "Yes, allow" option that grants project-wide access, pick that
    if text.contains("2. Yes, allow") || text.contains("2. Yes, and don") {
        "2"
    } else {
        "1"
    }
}

mod init {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct FleetConfig {
        session: Option<String>,
        pane: Vec<PaneConfig>,
    }

    #[derive(Deserialize)]
    struct PaneConfig {
        name: String,
        dir: String,
    }

    pub fn expand_tilde(path: &str) -> String {
        if let Some(rest) = path.strip_prefix("~/") {
            if let Some(home) = dirs::home_dir() {
                return format!("{}/{}", home.display(), rest);
            }
        }
        path.to_string()
    }

    /// f0: Initialize fleet from config — parse fleet.toml, create session + windows, start claude
    pub fn f0(session_arg: &str, config: &str) -> anyhow::Result<()> {
        let content = std::fs::read_to_string(config)
            .map_err(|e| anyhow::anyhow!("cannot read {}: {}", config, e))?;

        let fleet: FleetConfig = toml::from_str(&content)
            .map_err(|e| anyhow::anyhow!("parse {}: {}", config, e))?;

        let session = fleet.session.as_deref().unwrap_or(session_arg);

        // Bail if session already exists
        let check = Command::new("tmux")
            .args(["has-session", "-t", session])
            .stderr(std::process::Stdio::null())
            .status()?;
        if check.success() {
            anyhow::bail!("session '{}' exists — kill first: tmux kill-session -t {}", session, session);
        }

        // Create session with window 0 as C2
        Command::new("tmux")
            .args(["new-session", "-d", "-s", session, "-n", "C2"])
            .status()?;
        eprintln!("[init] session '{}'", session);

        let mut created = 0u16;
        for pane in &fleet.pane {
            let dir = expand_tilde(&pane.dir);

            if !std::path::Path::new(&dir).is_dir() {
                eprintln!("[init] SKIP {} — not found: {}", pane.name, dir);
                continue;
            }

            Command::new("tmux")
                .args(["new-window", "-t", session, "-n", &pane.name, "-c", &dir])
                .status()?;

            // Start claude in this pane
            send_keys(session, &pane.name, "claude")?;
            created += 1;
            eprintln!("[init] w{} {} → {}", created, pane.name, dir);

            // Stagger 2s to avoid rate limits on claude startup
            std::thread::sleep(std::time::Duration::from_secs(2));
        }

        // Return to C2
        let _ = Command::new("tmux")
            .args(["select-window", "-t", &format!("{}:0", session)])
            .status();

        eprintln!("[init] fleet ready — {} panes", created);
        Ok(())
    }
}

mod dispatch {
    use super::*;
    /// f10: Dispatch with retry + backoff. If `follow`, also open a live split
    /// in C2 window 0 before sending (snaps focus back to C2).
    ///
    /// Accept-detection: snapshot BEFORE send, snapshot AFTER, and only declare
    /// "accepted" if a Claude activity glyph (✻/✶/✽/●) or a tool-block header
    /// appears that was NOT in the pre-snapshot. Prevents false positives from
    /// stale glyphs left over from a prior dispatch.
    pub fn f10(session: &str, window: &str, message: &str, follow: bool) -> anyhow::Result<()> {
        if follow {
            if let Err(e) = super::follow::open_split(session, window, 40) {
                eprintln!("[w{}] follow split failed: {} — continuing with plain dispatch", window, e);
            }
        }
        let max_retries = 10;
        let base_delay = std::time::Duration::from_secs(3);

        for attempt in 1..=max_retries {
            // Snapshot BEFORE send so we can diff for fresh activity markers
            let before = capture_pane(session, window, 30).unwrap_or_default();
            let before_count = activity_count(&before);

            send_keys(session, window, message)?;
            std::thread::sleep(base_delay);

            // Long multi-line pastes often land as a "Pasted text #N +K lines"
            // block in Claude Code that needs an explicit Enter to submit.
            // Poll a few times (message may take >1s to render the paste block).
            for _ in 0..3 {
                if has_pasted_text(session, window) {
                    send_keys(session, window, "")?;
                    std::thread::sleep(std::time::Duration::from_secs(2));
                } else {
                    break;
                }
            }

            if is_rate_limited(session, window) {
                let backoff = base_delay * attempt;
                eprintln!("[w{}] rate limited — backing off {:?} (attempt {}/{})", window, backoff, attempt, max_retries);
                std::thread::sleep(backoff);
                send_keys(session, window, "")?;
                continue;
            }

            if has_approval_prompt(session, window) {
                let option = pick_option(session, window);
                let target = format!("{}:{}", session, window);
                // C-u guards against false-positive approval detection: if the heuristic
                // misfired (e.g. matched against auto-fill suggestion text), C-u clears the
                // input box so the option digit doesn't get concatenated and submitted as
                // a prompt — which is what produced the "endlessly typing 1" feedback loop.
                let _ = Command::new("tmux").args(["send-keys", "-t", &target, "C-u", option]).status();
                std::thread::sleep(std::time::Duration::from_millis(300));
                let _ = Command::new("tmux").args(["send-keys", "-t", &target, "Enter"]).status();
                continue;
            }

            let after = capture_pane(session, window, 30).unwrap_or_default();
            let after_count = activity_count(&after);
            if after_count > before_count {
                eprintln!("[w{}] accepted on attempt {} (+{} activity marker(s))",
                          window, attempt, after_count - before_count);
                return Ok(());
            }

            if is_idle(session, window) {
                // Message never submitted — try pressing Enter again
                send_keys(session, window, "")?;
                std::thread::sleep(base_delay);
            }
        }

        eprintln!("[w{}] sent after {} attempts (no fresh activity detected)", window, max_retries);
        Ok(())
    }

    /// Count Claude Code activity markers (glyphs + tool-block headers).
    /// A post-send snapshot with a *higher* count than pre-send = new activity.
    fn activity_count(s: &str) -> usize {
        let markers = ['✻', '✶', '✽', '●'];
        let glyph_count: usize = s.chars().filter(|c| markers.contains(c)).count();
        // Count tool-block headers that look like "● Bash(", "● Edit(", "● Read("
        let tool_headers = s.matches("● Bash(").count()
            + s.matches("● Edit(").count()
            + s.matches("● Read(").count()
            + s.matches("● Write(").count()
            + s.matches("● Grep(").count();
        glyph_count + tool_headers
    }
}

mod broadcast {
    use super::*;
    /// f20: Staggered broadcast
    pub fn f20(session: &str, message: &str, stagger: u64) -> anyhow::Result<()> {
        let windows = tmux(&["list-windows", "-t", session, "-F", "#{window_index}:#{window_name}"])?;
        for line in windows.lines() {
            let idx = line.split(':').next().unwrap_or("0");
            if idx == "0" { continue; } // skip dispatcher
            if line.contains("unblock") { continue; }
            if !is_idle(session, idx) {
                eprintln!("[w{}] busy — skip", idx);
                continue;
            }
            dispatch::f10(session, idx, message, false)?;
            std::thread::sleep(std::time::Duration::from_secs(stagger));
        }
        eprintln!("broadcast complete");
        Ok(())
    }
}

mod sponge {
    use super::*;

    /// Jittered sleep: base_ms ± 50%
    fn jittered_sleep(base_ms: u64) {
        let jitter = (base_ms / 2) as i64;
        let offset = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos() as i64 % (jitter * 2 + 1)) - jitter;
        let ms = (base_ms as i64 + offset).max(500) as u64;
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }

    /// f30: Sponge mesh — circuit breaker + exponential backoff + jitter
    pub fn f30(session: &str, message: &str) -> anyhow::Result<()> {
        let windows = tmux(&["list-windows", "-t", session, "-F", "#{window_index}:#{window_name}"])?;
        let panes: Vec<String> = windows.lines()
            .filter_map(|l| {
                let idx = l.split(':').next().unwrap_or("0").to_string();
                if idx == "0" || l.contains("unblock") { None } else { Some(idx) }
            })
            .collect();

        let mut pending = panes.clone();
        let mut sent: Vec<String> = Vec::new();
        let mut consecutive_fails = 0u32;

        // First pass — circuit breaker: 3 consecutive rate limits = account-wide, stop
        for idx in &panes {
            if consecutive_fails >= 3 {
                eprintln!("[circuit breaker] account-wide rate limit detected — pausing first pass");
                break;
            }
            // Only send to idle panes — don't dump text into active/rate-limited Claude
            if !is_idle(session, idx) && !is_rate_limited(session, idx) {
                eprintln!("[w{}] busy — skipping", idx);
                continue;
            }
            send_keys(session, idx, message)?;
            jittered_sleep(3000);

            if is_rate_limited(session, idx) {
                consecutive_fails += 1;
                eprintln!("[w{}] rate limited ({} consecutive)", idx, consecutive_fails);
            } else {
                if has_pasted_text(session, idx) {
                    send_keys(session, idx, "")?;
                }
                consecutive_fails = 0;
                sent.push(idx.clone());
                eprintln!("[w{}] accepted", idx);
            }
        }

        // Build pending list: everything not sent
        pending.retain(|idx| !sent.contains(idx));

        if pending.is_empty() {
            eprintln!("sponge complete — all {} panes accepted", sent.len());
            return Ok(());
        }

        eprintln!("{} sent, {} pending — entering retry with exponential backoff", sent.len(), pending.len());

        // Retry passes — exponential backoff (30s, 60s, 120s, 240s, 480s)
        for retry in 0..5u32 {
            if pending.is_empty() { break; }
            let base_ms = 30_000 * 2u64.pow(retry);
            eprintln!("retry {} — backoff ~{}s before trying {} panes...", retry + 1, base_ms / 1000, pending.len());
            jittered_sleep(base_ms);

            // Trickle: one pane at a time with stagger, stop on consecutive fails
            consecutive_fails = 0;
            let mut newly_sent = Vec::new();
            for idx in &pending {
                if consecutive_fails >= 2 {
                    eprintln!("[circuit breaker] still rate limited — aborting retry {}", retry + 1);
                    break;
                }
                // Check if rate limit cleared before sending
                if is_rate_limited(session, idx) {
                    consecutive_fails += 1;
                    continue;
                }
                if !is_idle(session, idx) {
                    eprintln!("[w{}] busy — skip", idx);
                    continue;
                }
                send_keys(session, idx, message)?;
                jittered_sleep(5000);

                if is_rate_limited(session, idx) {
                    consecutive_fails += 1;
                    eprintln!("[w{}] still limited", idx);
                } else {
                    if has_pasted_text(session, idx) {
                        send_keys(session, idx, "")?;
                    }
                    consecutive_fails = 0;
                    newly_sent.push(idx.clone());
                    eprintln!("[w{}] accepted on retry {}", idx, retry + 1);
                }
            }
            pending.retain(|idx| !newly_sent.contains(idx));
            sent.extend(newly_sent);
        }

        if pending.is_empty() {
            eprintln!("sponge complete — all {} panes accepted", sent.len());
        } else {
            eprintln!("sponge done — {}/{} accepted, {} still pending: {:?}",
                sent.len(), sent.len() + pending.len(), pending.len(), pending);
        }
        Ok(())
    }
}

mod status {
    use super::*;
    /// f40: Fleet status
    pub fn f40(session: &str) -> anyhow::Result<()> {
        let windows = tmux(&["list-windows", "-t", session, "-F", "#{window_index}:#{window_name}"])?;
        println!("{:<5} {:<22} {:<6}", "WIN", "NAME", "STATE");
        println!("{}", "-".repeat(35));
        for line in windows.lines() {
            let parts: Vec<&str> = line.splitn(2, ':').collect();
            if parts.len() < 2 { continue; }
            let (idx, name) = (parts[0], parts[1]);
            let state = if is_idle(session, idx) { "IDLE" } else { "WORK" };
            println!("{:<5} {:<22} {:<6}", idx, name, state);
        }
        Ok(())
    }
}

mod follow {
    use super::*;

    /// f55: Live-render loop for a target pane. Clears + redraws capture-pane snapshot
    /// every second. If `auto_close`, exits once content has been seen changing AND
    /// then stable for 4 consecutive ticks at an IDLE prompt (handles fast-returning
    /// commands that flip past the "working" state faster than the 1s poll).
    pub fn f55(session: &str, window: &str, lines: usize, auto_close: bool) -> anyhow::Result<()> {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut saw_work = false;
        let mut last_hash: u64 = 0;
        let mut stable_idle_ticks = 0u32;

        loop {
            // Clear screen (ANSI) + draw header
            print!("\x1b[2J\x1b[H");
            println!("\x1b[1;36m── c2:{} live (auto-close: {}) ──\x1b[0m", window, auto_close);
            let snap = capture_pane(session, window, lines).unwrap_or_default();
            print!("{}", snap);
            use std::io::Write;
            let _ = std::io::stdout().flush();

            if auto_close {
                let mut hasher = DefaultHasher::new();
                snap.hash(&mut hasher);
                let h = hasher.finish();
                let changed = last_hash != 0 && h != last_hash;
                last_hash = h;

                if changed {
                    saw_work = true;
                    stable_idle_ticks = 0;
                } else if saw_work && is_idle(session, window) {
                    stable_idle_ticks += 1;
                    if stable_idle_ticks >= 4 {
                        println!("\n\x1b[1;32m✔ {} IDLE + stable — closing\x1b[0m", window);
                        std::thread::sleep(std::time::Duration::from_secs(2));
                        return Ok(());
                    }
                }
            }

            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    /// f56: Open a follow split in C2 window 0 on the given pane, then snap focus
    /// back to the C2 pane (0.0). No dispatch — just watching.
    pub fn f56(session: &str, window: &str, pct: u16) -> anyhow::Result<()> {
        open_split(session, window, pct)
    }

    /// Shared helper: split C2 window 0 horizontally, run `tmux-harness follow`
    /// inside the new pane, then return focus to the C2 pane (0.0).
    pub fn open_split(session: &str, window: &str, pct: u16) -> anyhow::Result<()> {
        let exe = std::env::current_exe()
            .map_err(|e| anyhow::anyhow!("cannot locate tmux-harness binary: {}", e))?;
        let exe_str = exe.to_string_lossy().to_string();
        let c2_target = format!("{}:0", session);
        let size = format!("{}%", pct);

        // Verify C2 window exists
        let wins = tmux(&["list-windows", "-t", session, "-F", "#{window_index}"])?;
        if !wins.lines().any(|l| l.trim() == "0") {
            anyhow::bail!("C2 window (index 0) not found in session '{}'", session);
        }

        // Build the command the split will run
        let follow_cmd = format!(
            "{} follow {} -s {}",
            shell_escape(&exe_str),
            shell_escape(window),
            shell_escape(session),
        );

        // Split FROM pane 0.0 every time so new splits don't nest inside an
        // existing follow pane.
        //
        // Layout picks based on @mobile tmux user option:
        //   desktop (default): -h split + main-vertical → C2 left, followers right
        //   mobile (@mobile=on): -v split + main-horizontal → C2 top, followers below
        // Narrow phone terminals can't fit two readable columns side-by-side.
        let c2_pane = format!("{}:0.0", session);
        let _ = size;

        // Detect orientation from the C2 window geometry. Terminal cells are
        // ~2:1 tall-to-wide, so `width >= 2 * height` is the landscape threshold.
        // Landscape → C2 left, followers right (main-vertical).
        // Portrait  → C2 top,  followers below (main-horizontal).
        let dims = tmux(&["display-message", "-p", "-t", &c2_target, "#{window_width} #{window_height}"])
            .unwrap_or_default();
        let (w, h) = {
            let mut it = dims.trim().split_whitespace();
            let w: u32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(200);
            let h: u32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(50);
            (w, h)
        };
        let landscape = w >= 2 * h;

        let (split_dir, layout, size_opt, size_axis_val) = if landscape {
            ("-h", "main-vertical",   "main-pane-width",  w)
        } else {
            ("-v", "main-horizontal", "main-pane-height", h)
        };

        let status = Command::new("tmux")
            .args(["split-window", split_dir, "-t", &c2_pane, &follow_cmd])
            .status()?;
        if !status.success() {
            anyhow::bail!("tmux split-window failed (exit {})", status.code().unwrap_or(-1));
        }

        let _ = Command::new("tmux")
            .args(["select-layout", "-t", &c2_target, layout])
            .status();

        // Size the main (C2) pane to half the window along the appropriate axis
        let main = (size_axis_val / 2).max(15);
        let _ = Command::new("tmux")
            .args(["set-window-option", "-t", &c2_target, size_opt, &main.to_string()])
            .status();
        let _ = Command::new("tmux")
            .args(["select-layout", "-t", &c2_target, layout])
            .status();

        // Snap focus back to the C2 pane
        let _ = Command::new("tmux")
            .args(["select-pane", "-t", &c2_pane])
            .status();

        eprintln!("[follow] split on {} ({} {}x{} {}) — focus returned to C2",
                  window, if landscape { "landscape" } else { "portrait" }, w, h, layout);
        Ok(())
    }

    /// Minimal single-quote shell escape for embedding paths/args in a tmux split command.
    fn shell_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        out.push('\'');
        for ch in s.chars() {
            if ch == '\'' {
                out.push_str("'\\''");
            } else {
                out.push(ch);
            }
        }
        out.push('\'');
        out
    }
}

mod peek {
    use super::*;
    /// f50: Peek at pane — strips Claude Code chrome and tmux noise
    pub fn f50(session: &str, window: &str, lines: usize) -> anyhow::Result<()> {
        let content = capture_pane(session, window, lines)?;
        let cleaned: Vec<&str> = content
            .lines()
            .filter(|l| !is_chrome(l))
            .collect();
        // Strip trailing blank lines
        let trimmed: Vec<&str> = cleaned.into_iter().rev()
            .skip_while(|l| l.trim().is_empty())
            .collect::<Vec<_>>().into_iter().rev().collect();
        for line in &trimmed {
            println!("{}", line);
        }
        // Detect stale chrome filter — repeated identical non-empty lines = unstripped noise
        let mut counts = std::collections::HashMap::new();
        for line in &trimmed {
            let t = line.trim();
            if !t.is_empty() {
                *counts.entry(t).or_insert(0u32) += 1;
            }
        }
        if let Some((line, n)) = counts.iter().find(|(_, n)| **n >= 3) {
            let preview: String = line.chars().take(40).collect();
            eprintln!("[peek] WARNING: chrome filter may be stale — \"{}\" repeated {}x", preview, n);
        }
        Ok(())
    }

    /// Lines that are Claude Code banner/chrome or tmux noise
    fn is_chrome(line: &str) -> bool {
        let t = line.trim();
        if t.is_empty() { return false; } // keep blanks between real content
        // Box-drawing separator lines (────...)
        if t.chars().all(|c| c == '─' || c == '━') { return true; }
        // Claude Code banner art
        if t.contains('▐') || t.contains('▛') || t.contains('▜') || t.contains('▝') || t.contains('▘') { return true; }
        // Claude Code version + model line
        if t.contains("Claude Code v") { return true; }
        if t.contains("context") && (t.contains("Opus") || t.contains("Sonnet") || t.contains("Haiku")) { return true; }
        // Hints
        if t == "? for shortcuts" { return true; }
        if t.starts_with("Tip:") { return true; }
        false
    }
}

mod unblock {
    use super::*;
    /// f60: Unblock daemon — self-kills older instances, tracks cooldowns.
    /// When `all` is true, walks every live tmux session each tick instead of one.
    /// When `dry_run` is true, logs detections but never sends keys (use to
    /// verify the heuristic against your live tmux setup before going live).
    pub fn f60(session: &str, all: bool, dry_run: bool, interval: u64) -> anyhow::Result<()> {
        use std::collections::HashMap;
        use std::time::Instant;

        // Gemini Man: write PID to lockfile, kill old instance via lockfile, take over.
        // Dry-run mode skips lockfile management entirely so it can run alongside a
        // live daemon without disturbing it.
        let my_pid = std::process::id();
        if !dry_run {
            let lockfile = dirs::home_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
                .join(".kova")
                .join("unblock.pid");

            if let Ok(old_pid_str) = std::fs::read_to_string(&lockfile) {
                if let Ok(old_pid) = old_pid_str.trim().parse::<u32>() {
                    if old_pid != my_pid {
                        let _ = Command::new("kill").arg(old_pid.to_string()).status();
                        eprintln!("[unblock] killed old instance pid={}", old_pid);
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }
                }
            }

            if let Some(parent) = lockfile.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&lockfile, my_pid.to_string());
        }

        let scope = if all { "all sessions".to_string() } else { format!("session {}", session) };
        let mode = if dry_run { " DRY-RUN" } else { "" };
        eprintln!("unblock daemon running{} ({}, {}s interval, pid={})", mode, scope, interval, my_pid);

        // Cooldown keyed on (session:window, prompt-hash). A different prompt in
        // the same pane approves immediately. Same prompt still there after
        // approval → brief backoff so we don't spam Enter into a stuck dialog.
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut cooldowns: HashMap<(String, u64), Instant> = HashMap::new();
        let same_prompt_cooldown = 5;

        loop {
            let sessions: Vec<String> = if all {
                match tmux(&["list-sessions", "-F", "#{session_name}"]) {
                    Ok(s) => s.lines().map(|l| l.to_string()).collect(),
                    Err(_) => Vec::new(),
                }
            } else {
                vec![session.to_string()]
            };

            for sess in &sessions {
                let windows = match tmux(&["list-windows", "-t", sess, "-F", "#{window_index}"]) {
                    Ok(w) => w,
                    Err(_) => continue,
                };
                for idx in windows.lines() {
                    let now = Instant::now();
                    let pane_id = format!("{}:{}", sess, idx);

                    if has_approval_prompt(sess, idx) {
                        // Confirm: if the pane was just rendering bash output ending
                        // in dialog footer text and is about to redraw a Claude Code
                        // idle UI on top of it, the prompt evaporates within ~100ms.
                        // Real dialogs persist until the user (or we) answer them.
                        std::thread::sleep(std::time::Duration::from_millis(900));
                        if !has_approval_prompt(sess, idx) {
                            continue;
                        }
                        let snap = capture_pane(sess, idx, 0).unwrap_or_default();
                        let mut h = DefaultHasher::new();
                        snap.hash(&mut h);
                        let key = (pane_id.clone(), h.finish());

                        if let Some(last) = cooldowns.get(&key) {
                            if now.duration_since(*last).as_secs() < same_prompt_cooldown {
                                continue;
                            }
                        }
                        let option = pick_option(sess, idx);
                        if dry_run {
                            eprintln!("[{}] DRY-RUN would approve (option {})", pane_id, option);
                        } else {
                            let target = pane_id.clone();
                            // C-u prevents a false approval-prompt detection from typing the
                            // digit into the input box. Harmless on real dialogs.
                            let _ = Command::new("tmux").args(["send-keys", "-t", &target, "C-u", option]).status();
                            std::thread::sleep(std::time::Duration::from_millis(300));
                            let _ = Command::new("tmux").args(["send-keys", "-t", &target, "Enter"]).status();
                            eprintln!("[{}] approved (option {})", pane_id, option);
                        }
                        cooldowns.insert(key, now);
                    }
                    if is_rate_limited(sess, idx) {
                        let rl_key = (format!("rl_{}", pane_id), 0u64);
                        if let Some(last) = cooldowns.get(&rl_key) {
                            if now.duration_since(*last).as_secs() < 60 {
                                continue;
                            }
                        }
                        if dry_run {
                            eprintln!("[{}] DRY-RUN would press Enter (rate limit retry)", pane_id);
                        } else {
                            send_keys(sess, idx, "")?;
                            eprintln!("[{}] rate limited — retry (cooldown 60s)", pane_id);
                        }
                        cooldowns.insert(rl_key, now);
                    }
                    if has_pasted_text(sess, idx) {
                        if dry_run {
                            eprintln!("[{}] DRY-RUN would flush pasted text", pane_id);
                        } else {
                            send_keys(sess, idx, "")?;
                            eprintln!("[{}] flushed pasted text", pane_id);
                        }
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(interval));
        }
    }
}

mod qa {
    use super::*;
    /// f70: QA sweep
    pub fn f70(session: &str, ) -> anyhow::Result<()> {
        broadcast::f20(session, "QA: cargo build --release && cargo clippy -- -D warnings && git status. Report PASS or FAIL.", 5)
    }
}

mod layout {
    use super::*;
    /// f80: Export layout as markdown
    pub fn f80(session: &str) -> anyhow::Result<()> {
        let windows = tmux(&["list-windows", "-t", session, "-F", "#{window_index}|#{window_name}|#{pane_current_path}"])?;
        println!("| Window | Name | Directory |");
        println!("|--------|------|-----------|");
        for line in windows.lines() {
            let parts: Vec<&str> = line.splitn(3, '|').collect();
            if parts.len() >= 3 {
                println!("| {} | {} | {} |", parts[0], parts[1], parts[2]);
            }
        }
        Ok(())
    }
}

mod mode {
    use super::*;

    /// f90: Mobile mode — fat-finger friendly, compact, bottom bar
    pub fn f90(session: &str) -> anyhow::Result<()> {
        let cmds: &[&[&str]] = &[
            // Status bar to bottom (thumb reachable)
            &["set", "-t", session, "-g", "status-position", "bottom"],
            // Double-height status bar (bigger tap targets)
            &["set", "-t", session, "-g", "status", "2"],
            // Compact left — just emoji + short label
            &["set", "-t", session, "-g", "status-left", "#[fg=#00d4aa,bold] 🚀 K "],
            // Compact right
            &["set", "-t", session, "-g", "status-right", "#[fg=#d4a017] %H:%M "],
            // Wider tab format for tap targets
            &["set", "-t", session, "-g", "window-status-format", "#[fg=#6b2fa0,bg=#0a0a0a]  #W  "],
            &["set", "-t", session, "-g", "window-status-current-format", "#[fg=#0a0a0a,bg=#00d4aa,bold]  #W  "],
            // Hide idle windows — only show C2 + windows with activity
            &["set", "-t", session, "-g", "window-status-format",
              "#{?window_activity_flag,#[fg=#d4a017,bg=#0a0a0a]  #W  ,#{?#{==:#I,0},#[fg=#6b2fa0,bg=#0a0a0a]  #W  ,}}"],
            // Tag mobile mode
            &["set", "-t", session, "-g", "@mobile", "on"],
        ];
        for args in cmds {
            let _ = Command::new("tmux").args(*args).status();
        }
        eprintln!("mobile mode — bottom bar, compact tabs, idle windows hidden");
        Ok(())
    }

    /// f91: Desktop mode — full status bar, top position, all windows visible
    pub fn f91(session: &str) -> anyhow::Result<()> {
        let cmds: &[&[&str]] = &[
            &["set", "-t", session, "-g", "status-position", "top"],
            &["set", "-t", session, "-g", "status", "1"],
            &["set", "-t", session, "-g", "status-left", "#[fg=#00d4aa,bold] KOVA "],
            &["set", "-t", session, "-g", "status-right", "#[fg=#6b2fa0]⬥ #[fg=#d4a017]%H:%M"],
            &["set", "-t", session, "-g", "window-status-format", "#[fg=#6b2fa0,bg=#0a0a0a] #W "],
            &["set", "-t", session, "-g", "window-status-current-format", "#[fg=#0a0a0a,bg=#00d4aa,bold] #W "],
            &["set", "-t", session, "-g", "@mobile", "off"],
        ];
        for args in cmds {
            let _ = Command::new("tmux").args(*args).status();
        }
        eprintln!("desktop mode — top bar, all windows visible");
        Ok(())
    }
}

mod focus {
    use super::*;

    /// f100: Focus a project window. Optional command auto-returns to C2.
    pub fn f100(session: &str, window: &str, cmd: Option<&str>) -> anyhow::Result<()> {
        // Select the target window
        let target = format!("{}:{}", session, window);
        let status = Command::new("tmux")
            .args(["select-window", "-t", &target])
            .stderr(std::process::Stdio::null())
            .status()?;
        if !status.success() {
            anyhow::bail!("window '{}' not found in session '{}'", window, session);
        }

        if let Some(c) = cmd {
            // Run command, then auto-return to C2
            let wrapped = format!("{} ; tmux select-window -t {}:0", c, session);
            send_keys(session, window, &wrapped)?;
            eprintln!("[{}] dispatched — auto-return to C2 on completion", window);
        } else {
            eprintln!("[{}] focused — use `tmux-harness home` to return", window);
        }
        Ok(())
    }

    /// f101: Return to C2 window
    pub fn f101(session: &str) -> anyhow::Result<()> {
        Command::new("tmux")
            .args(["select-window", "-t", &format!("{}:0", session)])
            .status()?;
        eprintln!("home — C2");
        Ok(())
    }
}

mod backlog {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn stack_dir() -> PathBuf {
        let dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")).join(".tmux-harness/backlog");
        let _ = fs::create_dir_all(&dir);
        dir
    }

    fn stack_file(window: &str) -> PathBuf {
        stack_dir().join(format!("{}.stack", window))
    }

    fn read_stack(window: &str) -> Vec<String> {
        fs::read_to_string(stack_file(window))
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.to_string())
            .collect()
    }

    fn write_stack(window: &str, tasks: &[String]) {
        let _ = fs::write(stack_file(window), tasks.join("\n"));
    }

    /// f110: Push task onto pane backlog (top of stack = last line)
    pub fn f110(window: &str, task: &str) -> anyhow::Result<()> {
        let mut stack = read_stack(window);
        stack.push(task.to_string());
        write_stack(window, &stack);
        eprintln!("[{}] pushed ({} in backlog)", window, stack.len());
        Ok(())
    }

    /// f111: Pop top task and dispatch to pane
    pub fn f111(window: &str, session: &str) -> anyhow::Result<()> {
        let mut stack = read_stack(window);
        if stack.is_empty() {
            eprintln!("[{}] backlog empty", window);
            return Ok(());
        }
        let task = stack.pop().unwrap();
        write_stack(window, &stack);
        eprintln!("[{}] popped: {} ({} remaining)", window, task, stack.len());
        dispatch::f10(session, window, &task, false)
    }

    /// f112: Show backlog (one pane or all)
    pub fn f112(window: Option<&str>) -> anyhow::Result<()> {
        if let Some(w) = window {
            let stack = read_stack(w);
            if stack.is_empty() {
                println!("[{}] (empty)", w);
            } else {
                println!("[{}] {} tasks:", w, stack.len());
                for (i, t) in stack.iter().rev().enumerate() {
                    let marker = if i == 0 { ">" } else { " " };
                    println!("  {} {}", marker, t);
                }
            }
        } else {
            let dir = stack_dir();
            let mut any = false;
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("stack") {
                        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("?");
                        let stack = read_stack(name);
                        if !stack.is_empty() {
                            any = true;
                            let top = stack.last().unwrap();
                            println!("[{}] {} tasks — next: {}", name, stack.len(), top);
                        }
                    }
                }
            }
            if !any {
                println!("all backlogs empty");
            }
        }
        Ok(())
    }

    /// f113: Clear a pane's backlog
    pub fn f113(window: &str) -> anyhow::Result<()> {
        let count = read_stack(window).len();
        let _ = fs::remove_file(stack_file(window));
        eprintln!("[{}] cleared {} tasks", window, count);
        Ok(())
    }

    /// f114: Drain — pop all tasks, dispatch one at a time, wait for idle between each
    pub fn f114(window: &str, session: &str, interval: u64) -> anyhow::Result<()> {
        loop {
            let stack = read_stack(window);
            if stack.is_empty() {
                eprintln!("[{}] backlog drained", window);
                return Ok(());
            }
            // Wait for pane to be idle before popping
            eprintln!("[{}] waiting for idle ({} remaining)...", window, stack.len());
            loop {
                if is_idle(session, window) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(interval));
            }
            f111(window, session)?;
        }
    }
}

mod scaffold {
    use super::init::expand_tilde;
    use std::fs;
    use std::path::Path;

    /// f120: Scaffold fleet.toml by scanning for git repos
    pub fn f120(dir: &str, output: &str, session: &str, depth: usize) -> anyhow::Result<()> {
        let root = expand_tilde(dir);
        let root = Path::new(&root);
        if !root.is_dir() {
            anyhow::bail!("not a directory: {}", root.display());
        }

        let mut panes: Vec<(String, String)> = Vec::new();
        scan_git_repos(root, depth, 0, &mut panes)?;
        // Deduplicate by name — keep shortest path (closest to home)
        panes.sort_by(|a, b| a.1.len().cmp(&b.1.len()));
        let mut seen = std::collections::HashSet::new();
        panes.retain(|(name, _)| seen.insert(name.clone()));
        panes.sort_by(|a, b| a.0.cmp(&b.0));

        if panes.is_empty() {
            eprintln!("no git repos found in {} (depth={})", root.display(), depth);
            return Ok(());
        }

        let home = dirs::home_dir().unwrap_or_default();
        let home_str = home.to_string_lossy();

        let mut toml = format!("session = \"{}\"\n\n", session);
        for (name, path) in &panes {
            // Collapse home dir to ~
            let short = if path.starts_with(home_str.as_ref()) {
                format!("~{}", &path[home_str.len()..])
            } else {
                path.clone()
            };
            toml.push_str(&format!("[[pane]]\nname = \"{}\"\ndir = \"{}\"\n\n", name, short));
        }

        fs::write(output, &toml)?;
        eprintln!("[scaffold] {} repos → {}", panes.len(), output);
        for (name, _) in &panes {
            eprintln!("  {}", name);
        }
        Ok(())
    }

    fn scan_git_repos(dir: &Path, max_depth: usize, current: usize, out: &mut Vec<(String, String)>) -> anyhow::Result<()> {
        if current > max_depth { return Ok(()); }
        let entries = fs::read_dir(dir)?;
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() { continue; }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            if name.starts_with('.') { continue; }
            if path.join(".git").is_dir() {
                out.push((name, path.to_string_lossy().to_string()));
            } else if current < max_depth {
                scan_git_repos(&path, max_depth, current + 1, out)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod approval_prompt_tests {
    use super::visible_has_approval_prompt;

    #[test]
    fn dialog_with_task_list_below_footer_fires() {
        // Real c2:5 capture: Claude Code permission dialog with the active
        // TodoWrite plan rendered below the "Esc to cancel" footer.
        let capture = "\
 Do you want to proceed?
 ❯ 1. Yes
   2. Yes, and don't ask again for: lscpu
   3. No

 Esc to cancel · Tab to amend

  2 tasks (1 done, 1 in progress, 0 open)
  ✔ Audit current model state (sizes, recent runs, sample quality)
  ◼ Recommend next training step
";
        assert!(visible_has_approval_prompt(capture));
    }

    #[test]
    fn dialog_with_no_tasks_still_fires() {
        let capture = "\
 Do you want to proceed?
 ❯ 1. Yes
   2. No

 Esc to cancel · Tab to amend
";
        assert!(visible_has_approval_prompt(capture));
    }

    #[test]
    fn idle_claude_pane_does_not_fire() {
        let capture = "\
● Some output line
❯
─────────────────────
  esc to interrupt
";
        assert!(!visible_has_approval_prompt(capture));
    }

    #[test]
    fn echoed_dialog_in_working_claude_pane_does_not_fire() {
        // Operator pane (a Claude Code pane) whose tool output echoed
        // another pane's dialog text — "Esc to cancel" is in scrollback,
        // but the live Claude UI footer "esc to interrupt" is still
        // visible below. Mutual-exclusion guard rejects.
        let capture = "\
[tool output]
 Esc to cancel · Tab to amend
  2 tasks (1 done, 1 in progress, 0 open)
  ◼ work
[more output]
❯
  esc to interrupt
";
        assert!(!visible_has_approval_prompt(capture));
    }

    #[test]
    fn echoed_dialog_in_bash_pane_does_not_fire() {
        // Bash shell that ran `tmux capture-pane -p` and now sits at a
        // shell prompt below the echoed footer. No task-list shape
        // between footer and prompt, so the post-footer scan rejects.
        let capture = "\
 Do you want to proceed?
 Esc to cancel · Tab to amend
user@host:~$
";
        assert!(!visible_has_approval_prompt(capture));
    }

    #[test]
    fn missing_prompt_phrase_does_not_fire() {
        // "Esc to cancel" alone is not enough — needs a prompt phrase too.
        let capture = "\
some text
 Esc to cancel · Tab to amend
";
        assert!(!visible_has_approval_prompt(capture));
    }
}

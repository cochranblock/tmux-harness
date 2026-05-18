<!-- Unlicense — cochranblock.org -->

# Proof of Artifacts

*Visual and structural evidence that this project works, ships, and is real.*

> This is not a demo repo. This is production software running a fleet of AI agents from a single terminal.

## What It Does

You have 15 projects. You open 15 tmux panes. Each pane runs `claude` in a project directory. tmux-harness dispatches tasks, monitors progress, retries on rate limits, approves permission prompts, and reports status. That's it.

No LangChain. No Python. No vector databases. No prompt chains. No API wrappers. Just tmux + claude + a ~500 KB Rust binary.

## Architecture

```
┌─────────────────────────────────────────────────┐
│  tmux session "c2"                              │
│                                                 │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐        │
│  │ window 0 │  │ window 1 │  │ window 2 │  ...  │
│  │ C2 (hub) │  │ kova     │  │ cochran  │        │
│  └─────────┘  └─────────┘  └─────────┘        │
│       │            │             │               │
│       └──── tmux-harness binary ───┘               │
│             dispatch / peek / unblock            │
│             backlog / sponge / qa                │
└─────────────────────────────────────────────────┘
       │
  ~/.tmux-harness/backlog/*.stack  (file-backed LIFO)
```

### Subsystems

- **Dispatch**: Send task → retry on rate limit → flush pasted text → approve permissions → verify accepted
- **Broadcast**: Staggered dispatch to all panes (default 5s between each)
- **Sponge mesh**: First pass hits everyone, rate-limited panes get retried with exponential backoff
- **Unblock daemon**: Polls every 3s, auto-approves permission prompts + flushes stuck text
- **QA sweep**: Broadcasts compile + clippy + test to all panes

## Build Output

| Metric | Value |
|--------|-------|
| Binary size (release) | 493KB (opt-level='z', LTO, strip, panic=abort) |
| Lines of code | 668 (single file) |
| Functions | 31 |
| Types/Enums | 1 (Cmd enum with 15 variants) |
| Subcommands | 15 (init, dispatch, broadcast, sponge, status, peek, unblock, qa, layout, mobile, desktop, focus, home, push, pop, backlog, clear, drain) |
| Direct dependencies | 5 (clap, serde, serde_json, anyhow, dirs) |
| Optional dependencies | 1 (exopack — test gate) |
| Infrastructure cost | $0 |
| External services | Zero |
| Database | Zero — file-backed stacks only |
| Cloud dependencies | Zero |
| Language | Rust 2024 edition |
| Total commits | 10 |
| Release profile | opt-level='z', lto=true, codegen-units=1, panic='abort', strip=true |
| Tests | Via exopack triple_sims gate (optional feature) |
| QA | `tmux-harness qa` broadcasts build+clippy+status to all panes |

## Named Inventions & Techniques

| Name | Type | Description |
|------|------|-------------|
| Sponge Mesh Broadcast | Invention | Rate-limit-aware retry mesh — first pass saturates, retries with exponential backoff, self-healing fleet broadcast |
| Backlog Stack Pattern | Invention | File-backed LIFO per pane — push/pop/drain decouples task creation from execution, filesystem is the queue |
| Unblock Daemon | Technique | Auto-approves permission prompts, plan prompts (sends "1" then Enter), flushes pasted text, handles rate limits — with per-window cooldowns |
| Dispatch with Retry | Technique | 10-attempt dispatch with 3s base delay, exponential backoff on rate limit, pasted text flush, permission auto-approve |
| Mobile/Desktop Mode | Technique | Runtime tmux reconfiguration — bottom bar + hidden idle windows (mobile) vs top bar + all visible (desktop) |
| Focus/Home Navigation | Technique | Single-pane focus with optional auto-return command, C2 hub pattern |
| Fleet QA Sweep | Technique | Broadcast build+clippy+status to all panes, collect pass/fail |

## Comparisons

| Feature | tmux-harness | LangChain | CrewAI |
|---------|-----------|-----------|--------|
| Binary size | 493KB | ~200MB (Python + deps) | ~150MB |
| Language | Rust | Python | Python |
| Infrastructure | tmux (pre-installed) | Docker, Redis, etc. | Docker, etc. |
| Agent isolation | tmux panes (OS-level) | Python threads | Python threads |
| Rate limit handling | Sponge mesh + backoff | Manual | Manual |
| Task queue | File-backed stacks | Redis/Celery | In-memory |
| Cloud dependency | Zero | AWS/GCP/Azure | AWS/GCP/Azure |
| Setup time | `cargo install` | pip install + config + infra | pip install + config |

### Why not LangChain (alt view)

| | LangChain | tmux-harness |
|---|-----------|------------|
| Language | Python | Rust |
| Size | 50+ MB with deps | ~500 KB |
| Agents | API wrappers | Full Claude Code instances |
| Tool access | Limited | Everything (filesystem, git, ssh, cargo) |
| Isolation | Shared process | Separate tmux panes |
| Cost | API tokens per call | Claude subscription (flat rate) |
| Setup | pip install, .env, chains, prompts | tmux + claude |

## Install

```bash
# From source (not yet on crates.io)
git clone https://github.com/cochranblock/tmux-harness
cd tmux-harness
cargo install --path .
```

## Fleet Config

Define your fleet in `fleet.toml`:

```toml
session = "c2"

[[pane]]
name = "pixel-forge"
dir = "~/pixel-forge"

[[pane]]
name = "cochranblock"
dir = "~/cochranblock"

[[pane]]
name = "kova"
dir = "~/kova"
```

Then spin it up:

```bash
tmux-harness init -c fleet.toml
```

Creates the tmux session, one window per pane, `cd`s to each dir, and starts `claude` in every pane (2s stagger to avoid rate limits). Skips any pane whose directory doesn't exist.

## CLI Commands

```bash
# Dispatch a task to one pane (retry + backoff)
tmux-harness dispatch pixel-forge "fix the build error"

# Broadcast to all panes (staggered)
tmux-harness broadcast "update docs and push"

# Sponge mesh — handles rate limits automatically
tmux-harness sponge "run cargo audit and fix vulnerabilities"

# Check fleet status
tmux-harness status

# Peek at a pane
tmux-harness peek pixel-forge

# Start the unblock daemon (auto-approves prompts)
tmux-harness unblock

# QA sweep — build + clippy + test all panes
tmux-harness qa

# Export fleet layout
tmux-harness layout

# Mobile/desktop mode switching
tmux-harness mobile    # compact bottom bar, hide idle
tmux-harness desktop   # full top bar, all visible

# Focus a window (auto-return to C2 when done)
tmux-harness focus cochranblock -c "cargo build"
tmux-harness home      # return to C2

# Task backlog (queue work for later)
tmux-harness push cochranblock "fix nav CSS"
tmux-harness push cochranblock "add dark mode"
tmux-harness backlog             # show all backlogs
tmux-harness pop cochranblock    # pop top task and dispatch
tmux-harness drain cochranblock  # auto-dispatch all, wait for idle between
tmux-harness clear cochranblock  # clear backlog
```

## How to Verify

```bash
# Clone, build, run. That's it.
git clone https://github.com/cochranblock/tmux-harness
cd tmux-harness
cargo build --release
ls -lh target/release/tmux-harness   # 493KB
cp target/release/tmux-harness ~/bin/

# Fleet operations
tmux-harness status -s c2            # see what's running
tmux-harness dispatch kova "cargo check"  # send task to a pane
tmux-harness broadcast "git pull"    # broadcast to all panes
tmux-harness push kova "fix the bug" # queue a task
tmux-harness drain kova              # auto-dispatch backlog
```

## Related Projects

- [kova](https://github.com/cochranblock/kova) — Augment engine. Local AI, distributed C2, tokenized commands.
- [approuter](https://github.com/cochranblock/approuter) — Reverse proxy + Cloudflare tunnel manager. One binary replaces nginx + certbot + cloudflared.
- [pixel-forge](https://github.com/cochranblock/pixel-forge) — AI pixel art generator. Deterministic sprites from text prompts.
- [cochranblock](https://github.com/cochranblock/cochranblock) — The company site.

---

*Part of the [CochranBlock](https://cochranblock.org) zero-cloud architecture. All source under the Unlicense.*
<!-- COCHRANBLOCK-BRAND-FOOTER:START - generated by cochranblock/scripts/brand-stamp.sh -->

---

<sub>&#9656; **THE COCHRAN BLOCK, LLC** &#183; CAGE `1CQ66` &#183; UEI `W7X3HAQL9CF9` &#183; UNLICENSE &#183; [cochranblock.org](https://cochranblock.org)</sub>
<!-- COCHRANBLOCK-BRAND-FOOTER:END -->

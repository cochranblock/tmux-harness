# tmux-harness

**LangChain is dead. tmux is free.**

AI fleet orchestration via tmux + Claude Code. Each pane is a siloed AI agent working on a project directory. Zero Python. Zero cloud. Zero dependencies beyond tmux and claude.

Part of the [CochranBlock](https://cochranblock.org) ecosystem — veteran-owned, zero-cloud infrastructure.

## What it does

You have 15 projects. You open 15 tmux panes. Each pane runs `claude` in a project directory. tmux-harness dispatches tasks, monitors progress, retries on rate limits, approves permission prompts, and reports status. That's it.

No LangChain. No Python. No vector databases. No prompt chains. No API wrappers. Just tmux + claude + a ~500 KB Rust binary.

## Install

```bash
# From source (not yet on crates.io)
git clone https://github.com/cochranblock/tmux-harness
cd tmux-harness
cargo install --path .
```

## Usage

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

## Architecture

- **Dispatch**: Send task → retry on rate limit → flush pasted text → approve permissions → verify accepted
- **Broadcast**: Staggered dispatch to all panes (default 5s between each)
- **Sponge mesh**: First pass hits everyone, rate-limited panes get retried with exponential backoff
- **Unblock daemon**: Polls every 3s, auto-approves permission prompts + flushes stuck text
- **QA sweep**: Broadcasts compile + clippy + test to all panes

## Why not LangChain?

| | LangChain | tmux-harness |
|---|-----------|------------|
| Language | Python | Rust |
| Size | 50+ MB with deps | ~500 KB |
| Agents | API wrappers | Full Claude Code instances |
| Tool access | Limited | Everything (filesystem, git, ssh, cargo) |
| Isolation | Shared process | Separate tmux panes |
| Cost | API tokens per call | Claude subscription (flat rate) |
| Setup | pip install, .env, chains, prompts | tmux + claude |

## Part of the CochranBlock ecosystem

tmux-harness is one piece of a zero-cloud stack built entirely in Rust:

- **[kova](https://github.com/cochranblock/kova)** — Augment engine. Local AI, distributed C2, tokenized commands.
- **[approuter](https://github.com/cochranblock/approuter)** — Reverse proxy + Cloudflare tunnel manager. One binary replaces nginx + certbot + cloudflared.
- **[pixel-forge](https://github.com/cochranblock/pixel-forge)** — AI pixel art generator. Deterministic sprites from text prompts.
- **[cochranblock](https://github.com/cochranblock/cochranblock)** — The company site. 15MB binary serves everything. [$10/month total infrastructure](https://cochranblock.org/openbooks).

**Need a fractional CTO who ships?** [cochranblock.org/deploy](https://cochranblock.org/deploy)

## Live stats

- [Velocity dashboard](https://cochranblock.org/codeskillz) — commit activity across all repos
- [Traffic analytics](https://cochranblock.org/barz) — live Cloudflare + git data
- [Open books](https://cochranblock.org/openbooks) — real costs, public

## License

Unlicense — public domain. [cochranblock.org](https://cochranblock.org)

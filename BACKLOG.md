# tmux-harness Backlog

Prioritized. Top = most important.

1. **Publish to crates.io** — `cargo install tmux-harness` doesn't work yet. Needs metadata review, test that package builds clean from registry.
4. **Pane detection hardening** — idle/rate-limit/permission detection relies on string matching (`❯`, `Rate limit`, `Pasted text`, `Do you want to proceed`). Fragile if Claude Code changes prompts.
5. **Error propagation in broadcast** — broadcast/sponge skip dispatcher (window 0) and unblock windows by name, but don't validate that target windows exist.
6. **Backlog persistence** — backlog uses plain text `.stack` files in `~/.tmux-harness/backlog/`. Works, but no locking — concurrent push/pop could race.
7. **Tests** — no test suite yet. Binary compiles, commands are manually tested against live tmux sessions.
8. **Session flag docs** — README usage examples don't show `-s` flag for non-default sessions.

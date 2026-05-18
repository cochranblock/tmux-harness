#!/usr/bin/env bash
# send-feedback.sh — send /feedback to the C2 pane and submit the body.
#
# Default target is the C2 window of the kova-c2 session (kova-c2:0).
# Override with TMUX_TARGET=session:window if your fleet differs.
#
# Usage:
#   scripts/send-feedback.sh                      # uses default body
#   scripts/send-feedback.sh "your feedback here" # custom body
set -euo pipefail

TARGET="${TMUX_TARGET:-kova-c2:0}"
BODY="${1:-my linkedin feedback loop}"

if ! tmux has-session -t "${TARGET%%:*}" 2>/dev/null; then
  echo "error: tmux session '${TARGET%%:*}' not found" >&2
  exit 1
fi

capture() { tmux capture-pane -t "$TARGET" -p -S -30; }

# 1) Trigger the /feedback slash command.
tmux send-keys -t "$TARGET" "/feedback" Enter
sleep 1.2

# 2) Type the feedback body. send-keys -l sends the literal string (no key parsing),
#    which keeps slashes/spaces/punctuation intact.
tmux send-keys -t "$TARGET" -l "$BODY"
sleep 0.4

# 3) Submit. Short messages send on first Enter; longer ones may render as a
#    "[Pasted text]" block that needs a second Enter to commit.
tmux send-keys -t "$TARGET" Enter
sleep 1.0

for _ in 1 2 3; do
  if capture | grep -q "Pasted text"; then
    tmux send-keys -t "$TARGET" Enter
    sleep 1.0
  else
    break
  fi
done

# 4) Confirmation screen: "Press Enter to confirm and submit" / "Enter to submit".
#    Press Enter to commit the report.
for _ in 1 2 3; do
  if capture | grep -qiE "Enter to (submit|confirm)|confirm and submit|Submit Feedback / Bug Report"; then
    tmux send-keys -t "$TARGET" Enter
    sleep 1.2
    break
  fi
  sleep 0.4
done

# 5) Post-submit screen: "Press Enter to open your browser ... or any other key to close."
#    We do NOT want to open a browser, so send a non-Enter key (Escape) to close.
for _ in 1 2 3; do
  if capture | grep -qiE "open your browser|draft a GitHub issue|any other key to close"; then
    tmux send-keys -t "$TARGET" Escape
    sleep 0.4
    break
  fi
  sleep 0.4
done

echo "sent /feedback → $TARGET: $BODY"

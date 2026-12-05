#!/usr/bin/env bash
# budgeted-run.sh — run a command under a time budget: SIGINT at the budget,
# so nextest cancels the tests it is running and still writes its junit
# report, and SIGKILL a grace period later if it has not exited.
#
#   scripts/budgeted-run.sh <budget> <grace> <command>...
#
# <budget> and <grace> are `sleep` durations (`105m`, `30s`). The exit status
# is the command's own, 124 when the budget's SIGINT ended the run, or 137
# when the grace's SIGKILL did: `timeout`'s codes.
#
# Not `timeout --signal=INT --kill-after`: on the ubuntu-26.04 hosted image
# that ended nextest at the budget with 137 within two seconds, before it
# printed a line, so a leg that ran out of time reported nothing. The signal
# goes to the command alone; nextest passes it to its tests.
set -uo pipefail
budget=${1:?usage: budgeted-run.sh <budget> <grace> <command>...}
grace=${2:?usage: budgeted-run.sh <budget> <grace> <command>...}
shift 2
[ $# -gt 0 ] || { echo "budgeted-run.sh: no command" >&2; exit 2; }

# Job control: each background job leads its own process group, and a
# background job does not ignore SIGINT as it would without it.
set -m
stage=$(mktemp)
"$@" &
pid=$!
(
  sleep "$budget"
  echo budget > "$stage"
  kill -INT "$pid" 2>/dev/null
  sleep "$grace"
  echo grace > "$stage"
  kill -KILL "$pid" 2>/dev/null
) < /dev/null > /dev/null 2>&1 &
watchdog=$!
disown "$watchdog"
wait "$pid"
rc=$?
kill -- -"$watchdog" 2>/dev/null
case $(cat "$stage") in
  budget) rc=124 ;;
  grace) rc=137 ;;
esac
rm -f "$stage"
exit "$rc"

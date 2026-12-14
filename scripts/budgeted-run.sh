#!/usr/bin/env bash
# budgeted-run.sh — run a command under a time budget: SIGINT at the budget,
# so nextest cancels the tests it is running and still writes its junit
# report, and SIGKILL to the command's process group a grace period later if
# it has not exited.
#
#   scripts/budgeted-run.sh <budget> <grace> <command>...
#
# <budget> and <grace> are `sleep` durations (`105m`, `30s`). The exit status
# is the command's own, 124 when the budget's SIGINT ended the run, or 137
# when the grace's SIGKILL did: `timeout`'s codes. A SIGINT or SIGTERM sent to
# this script is passed on to the command, as `timeout` does.
#
# Not `timeout --signal=INT --kill-after`: on the ubuntu-26.04 hosted image
# that returned 137 within two seconds of the budget, before nextest printed
# a line, so a leg that ran out of time reported nothing; GNU coreutils'
# `timeout` 9.4 runs the same nextest to a clean 124 with its report. Why the
# hosted one differs was not measured. The suspect is uutils coreutils, which
# Ubuntu ships as its coreutils from 25.10. Once the image has a `timeout`
# known to do this, this script can go.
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
  kill -KILL -- -"$pid" 2>/dev/null || kill -KILL "$pid" 2>/dev/null
) < /dev/null > /dev/null 2>&1 &
watchdog=$!
disown "$watchdog"

# shellcheck disable=SC2329  # called from the traps below
forward() {
  kill -"$1" "$pid" 2>/dev/null
  kill -- -"$watchdog" 2>/dev/null
}
trap 'forward INT' INT
trap 'forward TERM' TERM

# A trapped signal returns `wait` early; wait again until the command is gone.
while :; do
  wait "$pid" 2>/dev/null
  rc=$?
  kill -0 "$pid" 2>/dev/null || break
done
kill -- -"$watchdog" 2>/dev/null
case $(cat "$stage") in
  budget) rc=124 ;;
  grace) rc=137 ;;
esac
rm -f "$stage"
exit "$rc"

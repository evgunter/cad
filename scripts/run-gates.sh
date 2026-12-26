#!/usr/bin/env bash
# run-gates.sh [--selftest] — run every gate in scripts/gates/ (each
# `*.sh` but lib.sh) and the payload-rung sweep
# (scripts/payload-rung-sweep.py), each in its own log group, and exit 1
# if any was red.
# ci.yml's `lint` job runs it plain; nightly.yml's `gate-selftests` job
# runs it with --selftest.
#
# Under --selftest a gate passes only when its output carries its own
# `<gate> selftest OK` line, which lib.sh's harness prints after the last
# case. A gate that ignored the flag would scan the repo plainly and
# exit 0, and that is not a self-test.
#
# The gates run GATE_JOBS at a time (default: one per CPU). Each is a
# single-threaded scan of the tree that writes no file another reads (its
# scratch is mktemp or PID-keyed) and reads the view cache below only once
# it is complete, so they are independent. Each gate's
# output is held until it finishes and then printed whole, in name order,
# the sweep last, so the log reads as a serial run would.
set -u

mode=plain
case "${1:-}" in
  "") ;;
  --selftest) mode=selftest ;;
  *) printf 'usage: %s [--selftest]\n' "$0" >&2; exit 2 ;;
esac

group() { [ -n "${GITHUB_ACTIONS:-}" ] && printf '::group::%s\n' "$*"; true; }
endgroup() { [ -n "${GITHUB_ACTIONS:-}" ] && printf '::endgroup::\n'; true; }
fail() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then printf '::error::%s\n' "$*"; else printf 'ERROR: %s\n' "$*"; fi
  rc=1
}

# A gate whose pin or count only falls compares against GATE_BASE. ci.yml's
# `lint` job sets it; a local plain run left without one compares against
# the merge base with origin/main (lib.sh, "WHAT A RATCHET COMPARES WITH": a
# tip of main would read a count main lowered as a rise).
if [ "$mode" = plain ] && [ -z "${GATE_BASE:-}" ] \
    && GATE_BASE=$(git -C "$(dirname "$0")" merge-base HEAD origin/main 2>/dev/null); then
  export GATE_BASE
  printf 'GATE_BASE unset: comparing with %s, the merge base with origin/main\n' "$GATE_BASE"
fi

jobs_max=${GATE_JOBS:-$(nproc 2>/dev/null || echo 1)}
case "$jobs_max" in ''|*[!0-9]*|0) printf 'GATE_JOBS must be a positive integer, not %s\n' "$jobs_max" >&2; exit 2 ;; esac
held=$(mktemp -d) || exit 2
trap 'rm -rf "$held"' EXIT

# THE VIEW CACHE (lib.sh, "THE VIEW CACHE"): a plain run reads the tree
# once, into the views every gate's reader would otherwise rebuild, and
# every gate reads them from there. A self-test reads its own fixtures,
# so it is handed no cache. A cache that could not be built is a red,
# and the gates then read the tree directly.
unset GATE_VIEW_CACHE
rc=0
if [ "$mode" = plain ]; then
  mkdir "$held/view-cache" || exit 2
  start=$SECONDS
  if (cd "$(dirname "$0")/.." && bash -c '. scripts/gates/lib.sh && gate_view_cache_build "$1"' view-cache "$held/view-cache"); then
    export GATE_VIEW_CACHE=$held/view-cache
    printf 'view cache: %s files, built in %s s\n' "$(wc -l < "$held/view-cache/index")" "$((SECONDS - start))"
  else
    fail "the view cache could not be built (above); every gate reads the tree directly"
  fi
else
  # The Python gates' shared lexer and the ratchets' shared comparison are
  # no gates of their own, so their tables run here, beside the gates that
  # use them.
  for shared in rust_strip census_ratchet; do
    status=0
    out=$(python3 "$(dirname "$0")/gates/$shared.py" --selftest 2>&1) || status=$?
    printf '%s\n' "$out"
    if [ "$status" != 0 ] || ! grep -q "^$shared selftest OK" <<<"$out"; then
      fail "scripts/gates/$shared.py --selftest failed"
    fi
  done
fi

# NAME COMMAND... — one gate, its output and exit status written under
# $held/NAME.
run_one() {
  local name=$1 start=$SECONDS status=0
  shift
  "$@" >"$held/$name.out" 2>&1 || status=$?
  printf '%s\n' "$((SECONDS - start))" >"$held/$name.secs"
  printf '%s\n' "$status" >"$held/$name.status"
}

gates=()
for g in "$(dirname "$0")"/gates/*.sh; do
  [ "$(basename "$g" .sh)" = lib ] && continue
  gates+=("$g")
done
# The gates in the order they start, which is by name but for the one that
# reads the whole tree by both routes: it takes longest, and started by
# name it would run on alone after the rest.
starting=()
for g in "${gates[@]}"; do
  case "$g" in
    */view-cache-agrees.sh) starting=("$g" ${starting[@]+"${starting[@]}"}) ;;
    *) starting+=("$g") ;;
  esac
done

# The payload-rung sweep reads the façade's curated lists against every
# crate they carry, and has readers of its own, so it is not a gate file.
# It runs here so that a local run asks all that ci.yml's gates step does.
sweep=$(dirname "$0")/payload-rung-sweep.py
if [ "$mode" = plain ]; then ask=--check flag=(); else ask=--selftest flag=(--selftest); fi

# start NAME COMMAND... — in the background, once fewer than GATE_JOBS run.
start() {
  while [ "$(jobs -rp | wc -l)" -ge "$jobs_max" ]; do wait -n; done
  run_one "$@" &
}

start payload-rung-sweep python3 "$sweep" "$ask"
for g in "${starting[@]}"; do
  start "$(basename "$g" .sh)" bash "$g" ${flag[@]+"${flag[@]}"}
done
wait

for g in "${gates[@]}"; do
  name=$(basename "$g" .sh)
  if [ "$mode" = plain ]; then group "$g"; else group "$g --selftest"; fi
  cat "$held/$name.out" 2>/dev/null
  status=$(cat "$held/$name.status" 2>/dev/null || echo missing)
  if [ "$mode" = plain ]; then
    [ "$status" = 0 ] || fail "$g failed"
  elif [ "$status" != 0 ]; then
    fail "$g --selftest failed (exit $status)"
  elif ! grep -qF "$name selftest OK" "$held/$name.out"; then
    fail "$g --selftest exited 0 without printing '$name selftest OK': it did not run its self-test"
  fi
  printf '%s: %s s\n' "$g" "$(cat "$held/$name.secs" 2>/dev/null || echo '?')"
  endgroup
done

group "$sweep $ask"
cat "$held/payload-rung-sweep.out" 2>/dev/null
[ "$(cat "$held/payload-rung-sweep.status" 2>/dev/null || echo missing)" = 0 ] || fail "$sweep $ask failed"
printf '%s: %s s\n' "$sweep" "$(cat "$held/payload-rung-sweep.secs" 2>/dev/null || echo '?')"
endgroup
exit "$rc"

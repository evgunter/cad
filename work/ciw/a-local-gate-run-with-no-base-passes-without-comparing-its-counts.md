---
id: a-local-gate-run-with-no-base-passes-without-comparing-its-counts
kind: issue
title: A local run of the count gates with GATE_BASE unset prints OK and compares nothing, so a lane reports a gate green that hosted CI reds
status: open
opened: 2026-12-23
priority: P3
cost: E
---


**What happens.** The ratcheted gates (`engine-leaves.sh`, `reader-door-catches.sh`,
`cover-kind-match.sh`, `lever-doors.sh` and the rest that read `gate_base_tree` in
`scripts/gates/lib.sh`) compare their counts with the tree `GATE_BASE` names. Only
`.github/workflows/ci.yml`'s lint step sets it. Run by hand, each prints `OK`, with "no base given
(GATE_BASE unset), so no count was compared with one" inside the line, and exits 0.

**What it cost.** PR 9878's lane ran the gates locally at `8f7e223264` and reported them clean; the
hosted lint job on that head reds two of them (`RAISED ambiguous Placed: 0 -> 1`,
`RAISED logged crates/topo/src/pcurves_rings.rs: 1 -> 2`). In busy mode a PR merges on its local
run, so nothing would have caught these before main.

**Fix (small).** With `GATE_BASE` unset and outside CI, take `git merge-base origin/main HEAD` as the
base, and say which was used; a run that finds no base says NOT COMPARED rather than OK. The
self-tests' cases with an empty `GATE_BASE` move with it.

**Until then**, a local gate run is `GATE_BASE=$(git merge-base origin/main HEAD) bash scripts/gates/<gate>.sh`.

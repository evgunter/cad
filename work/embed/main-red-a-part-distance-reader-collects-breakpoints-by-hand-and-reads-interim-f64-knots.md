---
id: main-red-a-part-distance-reader-collects-breakpoints-by-hand-and-reads-interim-f64-knots
kind: issue
title: main red since PRs 10484 and 10580: the part-distance reader collects breakpoints by hand and reads interim f64 knots, and region.rs holds a fifth libm scope pinned at four, so three source gates fail on every PR
status: open
opened: 2026-12-24
priority: P1
cost: E
refs: [10484, 10580]
---


Found by SSIARITH lane `ssiarith/narrow-rung-one-walk` on 2026-12-24: the
lane's PR 10620 changes only `work/`, and its `lint (fmt, clippy, gates)`
job failed on these two gates over its merge with main (run 51589165752).

## What fails

On main since PR 10484 (`embed/a-heads-side-is-asked-once`, merged as
`5f830823749`; its first parent does not hold the line), both gates fail
locally on main `077fd09b20`:

- `scripts/gates/breakpoints-by-hand.sh`: `crates/topo/src/clearance/part_distance.rs`,
  `sectors` (~:2635), `let mut ends = knots.knots().to_vec()` and its
  `dedup()`. The gate asks for `knots.breakpoints()`.
- `scripts/gates/knots-f64-interim.sh`: topo's interim f64 knot readers
  rose 34 → 36. The same `sectors` reads `net.knots_v_f64_interim()` and
  `net.knots_u_f64_interim()`.

- `scripts/gates/system-libm-calls.sh`: `crates/topo/src/region.rs`
  holds 5 `allow`/`expect` scopes of `clippy::disallowed_methods`, and
  `scripts/gates/system-libm-scopes.counts` pins 4. Main gained the
  fifth at PR 10580's merge `077fd09b204`
  (`embed/a-torus-faces-side-is-read-in-milliseconds`), whose first
  parent holds 4. The new scope is on `decided_clear` (~:690).

Every PR's `gate ok` is red until this is fixed, because the gates step
runs over the merge with main.

## Fix

Read the breakpoints through `KnotVector::breakpoints` and the knots
through the held values (`knot_values` or `structure()`), as the gates'
own messages say. For the libm gate, re-pin the count with the scope's
reason, or fold the scope into one that is already pinned.
Alternatively, record the two readers in the gate's
baseline with the reason, if that is what was meant.

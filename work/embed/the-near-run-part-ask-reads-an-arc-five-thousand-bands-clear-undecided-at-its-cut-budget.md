---
id: the-near-run-part-ask-reads-an-arc-five-thousand-bands-clear-undecided-at-its-cut-budget
kind: issue
title: On embed/near-run, the part ask beside a shared arc reads a curved stranger edge 5e-5 (five thousand bands) clear of the other face undecided at its 4096 cuts once the revolved notch is turned or mirrored
status: closed
closed: 2026-12-14
opened: 2026-12-06
priority: P1
cost: M
rides_with: the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs
---

**Closed: re-measured, no longer reproduces** (2026-12-14). On `embed/near-run` at `8c73139c26` and again at `1c3d2264e3` (main `3f4a1d915d` merged), `revolved_notch_bodies::rows::the_revolved_notch_is_embedded_across_its_convex_corners_arc_in_every_pose`, which reads `the_revolved_notch(clear(), pose)` as built, turned and mirrored across a generic plane, pinned pair by pair (`S`,`P` among them) and every pair, reads `Embedded` in every pose at both scalars at ε 1e-9, and passes in the ε 1e-6 and 1e-12 subsets. The part ask's readings it cites (`by_placement`, the carrier floors, the plane part) were rebuilt after `966048e69c`.


## Finding

Measured 2026-12-06 on `embed/notch-trace-probe` (gate profile, both
scalars, ε 1e-6, 1e-9 and 1e-12), with `embed/near-run` `966048e69c` and
`embed/no-run-gate` `bbb8bad3b4` each merged locally with main `d257156bd7`.
The fixture is the revolved notch (`the_revolved_notch(clear(), pose)`,
`crates/topo/src/revolved_notch_bodies/rows.rs`, copied to
`crates/topo/src/notch_trace_probe/rows.rs`).

| reading | main | `near-run`, `no-run-gate` |
|---|---|---|
| mirrored, `S` against `P` | `Pairs{65536}` (its own row) | `Budget { RunCuts { 4096 } }`, 0 splits |
| mirrored, every pair | `Pairs` on `S`,`P` | `RunCuts` on `back`,`S` |
| turned, every pair | `Depth` on `P`,`T` | `RunCuts` on `back`,`S` |
| as built, `S`,`P` | `Embedded` | `Embedded` |

`back` against `S` is `Embedded` on main in every pose. The refusal comes
from the part ask before the walk (`clearance::part_distance::ask`,
`Read::Undecided`), logged by the probe:

- mirrored `S`,`P`: side `S`, stranger edge 3v1, the arc `B2–B1` (`r = 2`,
  θ −1.2 to −0.9), which stands `t ≈ 5e-5` over `P`: 5,000 bands at 1e-9;
- turned, `back`,`S`: side `back`, stranger edge 11v1, `P3–P2` (`r = 2`,
  `z = 0`), 5e-5 under `S`'s outer rims.

Not traced: which reading inside `distance_to_face` stays undecided on a
circle edge against a posed cone or plane. The cell walk's own refusals on
this body come from `Hull::Jet::support` losing its cancellation off the
axes (`a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone.md`);
whether the part ask leans on the same enclosure is the first thing to read.
Reproduction: on the merged tree with the probe's `notch_trace_probe`
module, `PROBE_ROWS=notch PROBE_PAIR="notch mirrored:S,P" CAD_TOLERANCE_EPS=1e-9 cargo test -p topo --lib notch_trace_probe_table -- --ignored --nocapture`;
the side and stranger came from an `eprintln!` at `ask`'s two budget
returns, which is not on the probe branch (main has no `part_distance`).

---
id: two-fills-that-meet-clear-of-every-wall-escalate-a-second-order-link-at-1e-6-since-pr-12111
kind: issue
title: Since PR 12111 two fills that meet clear of every wall refuse their fillet at 1e-6, a link's second-order wedge read in band
status: open
opened: 2026-12-31
priority: P2
cost: M
---



## What

SECTARMS's PR 12111 (`b1915d886bf`, "A touching pair speaks for the rays that both its sectors hold") turned `a_grown_fillet_beside_another_piece::two_fills_that_meet_clear_of_every_wall_are_said` red at ε 1e-6 in the 12-30 nightly. It passes at the merge's first parent `ea04d42367a` and fails at the merge (GREEN lane B, round 16, bisected locally over the 264 merges between the 12-29 and 12-30 nightlies). It reads the same on main `2c3afab539c`.

The two posts' feet are filleted on the two balls, and the fillet now refuses before the pair is said:

```text
BlendRefusal { verb: Fillet, error: Escalated { site: Link { meet: Edge(EdgeKey(5v1)), crescent: First }, decision: ContactSecondOrder, source: Indeterminate { margin: MarginDiag(Value(4.64957265125e-6, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate: "geom_brep::WedgeRead::SecondOrder" }
```

The margin, 4.6e-6, is between the band's zero and its escalation edge, so the wedge's second-order read is undecided where before the merge the fillet built. The row is pinned at that reading at 1e-6 (`crates/sweep/tests/a_grown_fillet_beside_another_piece.rs`, `two_fills_that_meet_clear_of_every_wall_are_said`); the default and least ε pass.

## Done when

The fillets build at 1e-6 as they did before the merge and the pair is said, or the refusal is shown to be the right reading and the row's doc says so; the pin comes out either way.

```sh
CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact a_grown_fillet_beside_another_piece::two_fills_that_meet_clear_of_every_wall_are_said
```

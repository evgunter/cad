---
id: main-red-a-torus-section-read-square-refuses-on-a-ring-homing-escalation-at-the-default-eps
kind: issue
title: main red: sweep section_end_poses' torus-square lever row escalates its ring homing at the default ε
status: open
opened: 2026-12-11
priority: P1
cost: E
---



Filed by `oneround/apex-gap` (PR 9008), whose slow-set step selected
the row because the PR edits its file.

`crates/sweep/tests/section_end_poses.rs`
`a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
is red at the default ε (1e-9) on main: run on main at `2c357c9f08`
(PR 9008's merge base after its first merge of main; debug, 205 s), and
on PR 9008's run 48892520807 (slow-set job, 43 s). Every square-pose run at `h = 0`, in both orders
and every op, ends:

```
h0 ab U: got Some(Join(BooleanJoin(RingHoming(Escalated { loop: LoopKey(12v1), decision: Plane, escalation: Margin, diag: Indeterminate { margin: MarginDiag(Value(1.000000108688064e-9, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: Some("point_in_loop_plane") } }))))
```

(`h0 ab I`, `h0 ab S`, `h0 ba U/I/S` the same.) The ring homing's
`point_in_loop_plane` reads a margin `1.0000001·10⁻⁹`, a hair past the
zero band. No cause is named here. No row names this test at the
default ε: `main-red-eleven-…` (closed) names the Boolean
sibling `a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds`;
the split sibling's red at 1e-12 is held by
`work/sectcone/conic-pairs-on-the-value-moved-two-band-edge-refusals-and-boss-unions-section.md`;
`orbit`'s `the-torus-square-lever-row-reads-one-tilt-one-order` is about
the row's scope.

Settles when the row is green at the default ε on main, or the change
that moved it is named and the row re-stated on its behaviour.

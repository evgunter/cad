---
id: the-pose-screens-clear-margin-sits-on-the-band-edge-so-the-lanes-log-it-differently
kind: issue
title: The pose's clear screen reads clear − reach where reach is the band's escalation width, so at a zero gap the margin sits on the band's edge: f64 logs it Negative and the box lane logs nothing
status: closed
opened: 2026-12-13
priority: P1
cost: E
closed: 2026-12-15
---


Found by BOXFINISH's lane-partings unit (2026-12-13) by a run on main
`6de718b296` with the unit's other repairs probed in. This is where
`axis_projection` parts at the nominal once its two earlier partings
are repaired (`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`
pins it here). The site is `geom-brep`'s `curve_pair/pose.rs`,
`Polish::closest`, at its first line: `decide(row::CLEAR,
Margin::of(self.clear − self.reach), band)`.

**What was run.** A print at that site, in the `Union` row of
`axis_projection` at the nominal, logged 53 calls at each lane, every
one reading:

- `f64`: `clear 0.0`, `reach 1e-8`, so the margin is exactly
  `−1e-8`;
- the box lane (`Sym<Interval>`, a zero-width box): `clear` in
  `[0, 2.1e-15]` and `reach` in `[9.99999999999999e-9,
  1.0000001998401456e-8]`.

`reach` is `ℓ`, the run along the first carrier within the band's
escalation of the second's plane. On these pairs it is the escalation
width itself, `1e-8`. So the margin is built to sit on the band's own
edge. `f64` reads `|m| ≥ escalate` and decides `curve_pair_pose_clear`
Negative. The enclosure straddles the edge, so that lane is
indeterminate and logs nothing.

The flow is the same in both lanes: only a Positive returns early. But
`f64` logs 53 rows that the box lane does not have, so the two records
part (`curve_pair_pose_clear` 53:0 over the row).

**Two final states, either of which makes both lanes log alike:**

1. Read the screen as a strict order of two lengths, `clear > reach`,
   outside the band (an exact order on `Band::least()`, as an order is
   read elsewhere). It decides where the two lengths part, which they
   always do here except at a true tie, and logs alike at both lanes.
2. Keep the banded decision, but take the margin off the band's edge
   by construction: compare `clear` against `reach` plus a margin of
   the screen's own, so that a zero gap is a definite Negative at
   every scalar.

Which is right turns on what the screen certifies (module docs, "The
gap's lower bound"), and that is cpair's to say. The pin in the parity
test points here.

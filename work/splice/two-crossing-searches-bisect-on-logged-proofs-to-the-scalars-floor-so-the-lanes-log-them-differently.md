---
id: two-crossing-searches-bisect-on-logged-proofs-to-the-scalars-floor-so-the-lanes-log-them-differently
kind: issue
title: An end root's spread and a line's closed crossing are bisected on logged proofs down to the scalar's own floor, where f64 decides and an enclosure straddles
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by the sweep of `a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently`
(2026-12-23). **Read off the code, not measured**: no witness of
`the_lanes_record_alike_at_the_nominal_interval` parts here today.

- `curve_face/end_root.rs`, `Pivot::window`: the spread is the root of
  `excess`, bisected `HALVINGS` times, each step a `prove` under
  `curve_face_end_root_spread`. The steps close on the root, so the last
  ones ask the sign of a number that is all rounding. `f64` logs a verdict
  for each; an enclosure straddles and logs an escalation.
- `curve_face/line_patch.rs`, `Walk::closed`: a crossing's region is cut
  until `spline_face_line_narrow_spread` no longer proves its ends apart.
  Where that happens is the scalar's resolution, so the lanes cut a
  different number of times, and log each cut.

Neither answer is wrong: the spread is bracketed from above, and every
region kept holds the crossing. What differs is the record, so a leaf at
its own witness could not certify.

`cross::every_scalar` halves to adjacent scalars by exact order too. Its
readers are written for an enclosure's bracket being a stretch
(`Place::decide_each`), and it is not part of this row.

**A repair to weigh.** The door that answers proved or not proved and
records nothing, which
`work/attempts/a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past.md`
plans for the searches it lists.

- 2026-12-23: **the rule that governs both** is ERROR-DESIGN E6's, a
  search's probes are not questions of the body. In `Pivot::window` the
  spread rests on the proof at its last `hi` alone, and the proof at the
  window's own end is recorded before the bisection starts. In
  `Walk::closed` each region kept rests on the signs that kept it, so it is
  only the asking whether to go on that is no question of the body. Taking
  either off the record moves what a leaf certifies on, so each owes its
  own argument and its own rows.

- 2026-12-23, found by the review of PR 10148, **read off the code, not
  measured**: `curve_face/composite/walk.rs`, `closed`, is a search of the
  same shape. On its shallow arm each end that is not decided past the band
  steps outward up to `WIDENINGS` times, each step a `decide` under
  `spline_composite_bracket_band` (`BRACKET_BAND`). The bracket rests on
  the last ends alone, so the undecided steps before them stay on the node
  under an answer. The bisection after it, and a joined bracket's halving
  toward the span's end, do the same. The arm is taken only at rounded
  scalars, so it is the witness's record that carries them, and not an
  `Interval` leaf's.

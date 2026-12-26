---
id: a-sym-box-of-no-width-leaves-one-tangent-line-run-fewer-than-f64-in-band
kind: issue
title: A Sym box of no width leaves one tangent line's run fewer than f64 does, where the member is in band
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by the review of PR 11310, in the whole gate. A box of no width at
`Sym<Interval>` should leave the record that `f64` leaves at that number. In two
poses it leaves one `BooleanSiteRead::TangentLineRun`
(`crates/topo/src/line_runs.rs`) fewer, where the member stands in the band:

- a bore with a pocket, the plug's side running far into the pocket and past the
  bore's wall above it (`pocketed`, in
  `crates/sweep/tests/a_recorded_line_in_a_face_is_confirmed_with_its_sides.rs`);
- the same family with the plug's side leaning slightly.

It is older than that PR. Which run is not read, and why, was not looked for, and
nor was a box that certifies or fails to by it.

Done when the two leave one record at that number, or the difference is shown to
be allowed.

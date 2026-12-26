---
id: boolean-conjunctions-of-two-readings-escalate-on-the-first-where-the-second-decides-false
kind: issue
title: Conjunctions of two fallible readings (a? && b?) in offset_axial, fan and the flush walk refuse on the first escalation where the second decides
status: open
opened: 2026-10-13
priority: P2
cost: M
---

## What

`a? && b?` returns the left reading's escalation even where the right
one would decide `false` and settle it (and `a? || b?` where the right
decides `true`), so the answer depends on which is written first. The
rule to follow is `boolean::sectors`' `every_holds` / `any_holds`: read
both, and let a decided answer drop the other's escalation.

`sectors.rs` now follows it, and the tangent-germ side tests, `rim_wedge`'s
seam cover and `solid_contain`'s seat tests no longer have the shape.
These sites still do (read from the code, 2026-12-24; none
is measured on a fixture, and none is checked for whether its order can
change an answer):

- `crates/topo/src/offset_axial.rs`: the two carrier holds
  (`!chart_moves(ca.distance, band)? && !chart_moves(cb.distance, band)?`)
  and the four coaxial screens (`!sine(..)? || !on_axis(..)?`: cylinder,
  cone, sphere, torus);
- `crates/topo/src/boolean/fan.rs`: `straight` and `crossed`
  (`along(..)? && along(..)?`);
- `crates/editor-core/src/names/emit_topo.rs` `walk_cover`:
  `!ahead(hi, start)? || !ahead(end, lo)?` and
  `!ahead(lo, start)? && !ahead(end, hi)?`.

A search cannot see a conjunction built up across statements
(`let a = x?; if !a { return }; let b = y?;`).

Found by CONTACTHOLD's one-tangent-interiors-reading lane and the review
of PR 5006 (2026-10-13). The full first list is in this file's history.

## Read 2026-12-26 (nothing run)

Whether each site's order can change an answer, by reading:

- **`offset_axial.rs` `classify`, the four coaxial screens: yes.** With the
  axis's sine in band and the centre decided off the axis, `!sine(..)?`
  returns `ReplaceFaceError::Escalated` before `on_axis` is read.
  `is_axial_in` turns `TogetherNotAxial` into `Ok(false)`, which sends the
  body to the general door, but passes `Escalated` on as an error. So the
  order costs a route, not only a different refusal.
- **`offset_axial.rs`, the two carrier holds: likely not alone.** The same
  edge loop then reads `chart_moves(ca.distance, band)?` and
  `chart_moves(cb.distance, band)?` separately for `offset_restate::restate`,
  so a distance in band refuses there whatever the hold said.
- **`emit_topo.rs` `walk_cover`: likely not.** In the overlap test, a
  stretch's `hi` in band of `start` leaves its `lo` short of `end`, so the
  second reading does not decide it. In the `within` test, `lo` in band of
  `start` with `hi` short of `end` would decide `false`, but the walk below
  asks `ahead(lo, at)?` with `at = start` first, the same reading, and
  refuses there.
- **`fan.rs` `fans_overlap`**: not settled. `strictly` reads the same
  bounds with `?` before `straight` and `crossed`, so it may refuse first.

The coaxial screens are the ones to fix first.

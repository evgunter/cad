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

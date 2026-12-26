---
id: a-wall-that-is-not-shown-to-be-one-surface-is-refused-as-a-seam-of-two
kind: issue
title: An edge inside one spline wall that is not shown smooth is refused in the words of a seam between two surfaces
status: open
opened: 2026-12-26
priority: P2
cost: E
---

From the second review of PR 10966. `describe_edges` asks `inside_one_record`
first (`crates/topo/src/boolean/ops.rs`). Where that says only "not shown", the
edge goes on to `must_carry_reading`, which asks how two surfaces curve against
each other and has no reading for a spline. The refusal is then
`LeverArm(Seam)` with margin `Invalid`: whether the edge is between faces wide
enough to measure their angle. What failed is another thing: the edge is on the
wall's own seam, is no line of its chart, ends on a crease line, or lies in a
strip whose bend has no bound. The words name none of these, and the recourse
(move the geometry so that the faces run farther) reaches none of them.

A bend that is read and is not past the band is refused with its own margin, and
the words fit it: "none curves tightly there".

What cures it: `geom_brep::one_smooth_line` says which condition was not met,
and the refusal names it as a limit of the kernel, as `MustCarryRung::Span`
does.

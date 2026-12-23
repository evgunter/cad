---
id: a-pair-stops-splitting-when-the-larger-faces-cell-is-at-the-floor
kind: issue
title: A pair stops splitting when either cell is at 2^-40 of its own face, so a 3e-8 m sphere against a 1 m plane is refused with the sphere never split
status: open
opened: 2026-12-23
priority: P1
cost: E
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 13 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Test:** `crates/sweep/tests/contact_edge_must_carry.rs`,
`the_contact_recourse_is_followable_at_each_site_kind`, 24 pairs, eight
corners of a unit die filleted at `3·Kε`.

Each pair is a flat about 1 m across and a sphere corner of radius `3·10⁻⁸` m,
sharing a vertex. The walk splits the flat 40 times and stops at the floor,
`2⁻⁴⁰` of its area, with the sphere's cell still its whole face. The two part
by 30 ε at the sphere's reach.

Measured: all 24 are `Embedded` with the floor at `2⁻⁹⁰` and the pair budget
unchanged.

## Next

The ruling (2026-12-23): prefer going on with the smaller face's cell when the
larger one's is at the floor, over a larger constant. Measure first what that
costs on bodies that refuse anyway. No new length may gate the proof.

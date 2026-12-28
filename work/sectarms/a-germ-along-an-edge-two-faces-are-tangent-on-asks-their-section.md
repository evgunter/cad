---
id: a-germ-along-an-edge-two-faces-are-tangent-on-asks-their-section
kind: issue
title: A Boolean whose join leaves along an edge a spline wall is tangent to a plane on asks the two surfaces' section for the germ
status: open
opened: 2026-12-26
priority: P1
cost: M
---

A bar standing on `y = 0`, a loft of degree 2 at `z = 0, 1, 2` with
half-widths 1, 1.4 and 1, its two lower corners rounded at radius 0.3 with a
wall tangent to that plane; and a box whose face lies in the plane. At ε 1e-6,
1e-9 and 1.37e-12 the split and seven of the twelve Booleans build
(`crates/sweep/tests/a_plane_tangent_to_a_lofts_wall.rs`). These five refuse:

| Box | Operation |
| --- | --- |
| on the bar's side | box ∩ bar, box ∖ bar, bar ∪ box |
| on the other | bar ∪ box, box ∪ bar |

`GermSectionUnbuilt { .. Spent(section_search_cells, 200000) }`: a germ of the
join runs along the edge that the wall and the box's face are tangent on, and
`boolean/join.rs` `germ_branch` asks the two surfaces' section which component
it lies on. The surfaces are tangent all along that component, so the search
spends its cells.

**The next stop, seen with the germ sent to the edge by hand** (a probe, not
kept): `EdgeCarrierUnsupported { site: GermFrame }`, from `germ_locus`, which
has no frame for a spline edge of one solid.

What the germ should be is likely the shared edge's own curve, since the wall
is read to touch the plane nowhere else (`SectionTable::stands`). Not designed.

A step with a fillet tangent to its floor meets the same refusal in seven of
its twelve, and in an eighth, step ∪ box below, `Escalated { LeverArm(Seam) }`
with an invalid margin (`WedgeRead::Arm`), which is not traced.

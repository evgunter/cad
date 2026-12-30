---
id: a-lofts-halves-refuse-their-union-beside-its-planes-on-the-section-budget
kind: issue
title: Two halves of a loft whose walls are planes can refuse their union on the section's work budget, where nets build it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Found (the second review of PR 11433, 2026-12-29)

A two-section loft at v-degree 1 over the six corners

    (-1, -1), (0.3, -1), (1.5, -1 + s), (1.5, 2), (-2.5, 2), (-2.5, -1 + r)

(`s`, `r` one number for each section), split flat across its stacking axis
0.017 above the middle and its two halves united. The union refuses with
`GermSectionUnbuilt … Refused.Spent.RanOut`, the section's work budget, at
eps 1e-9:

| s | r | scale (m) |
|---|---|---|
| -0.2, 0.25275103906203233 | 0.4, 0.4 | 0.01 |
| -0.5, 0.21620282612739816 | 0.3, 0 | 1 |

With its flat walls kept as nets (`loft_body_on_nets`) each unites at the
right volume. Another loft of the ten that were run both ways refuses as
nets and builds as planes, one refuses both ways and six build both ways.
Of twenty run as planes, five refuse on this budget. Each split, and the
loft's own mesh, are right.

## What spends it (traced 2026-12-29)

**The pair** is a plane wall of one half and the net beside it, of the other
half. A cut half keeps its whole net under a smaller face, so that net still
lies on the plane along the whole of the old seam, past its own face.

**The stage that should clear it declines.** The two faces are asked first
(`crates/topo/src/boolean/faces_first.rs`), and that clears every other pair of
seed 3002's union. The stage reads where the plane's face ends and not where
the net's does (`spline_implicit/faces.rs`), so it meets the old seam outside
the net's face, on a point 0.00092 under the plane's origin where the cut is
0.00017 over it, and answers `Undecided`.

**Then the surfaces are read, and that spends the budget.** The net's side lies
on the plane from end to end (`BoundarySection::On`), no strip beside it has a
slope across of one sign, and the pass asks for the side's roots
(`ssi/boundary.rs`, `call(true)`): of a height that is zero all along it. 200 000
cells are examined and none excluded. More cells would not settle it.

It is met where the two walls turn through flat (3002, 3005), and where they
run smoothly into each other: a rounded loft that is cut across and joined
again (rounded seeds 40, 41, 42). Those three refuse as nets too, on other
readings, so there the budget is one more refusal and not a loss.

**The mend looked at**: hand the stage the net's face's window in its chart, the
hull of its boundary's images, cut the sweep there, and set aside the cells
outside. A critical point *at* an end of the plane's face has to be left to the
cells about it as well, as one past the end is.

**Done when** both unite at the loft's volume, or the row says what the
section spends its budget on and why no smaller search does.

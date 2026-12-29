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

**The pair** is a plane wall of one half and the twisted wall that stood
beside it in the other half, which touch at one vertex of the cut. In both
rows `s` changes sign between the sections, so the twisted wall turns through
the front wall's plane: with `u` along the wall from the seam and `v` up it,
its height over that plane is `u·s(v)`.

**The search** is the boundary pass over the twisted wall's four sides. Its
side at the seam lies on the plane from end to end
(`BoundarySection::On`, decided Zero). The pass then asks for a strip beside
the side where the slope across is of one sign
(`crates/geom-brep/src/ssi/boundary.rs`, `side_region`), and there is none,
since the slope is `s(v)`. So it asks for the side's roots
(`call(true)`, `implicit_roots`), of a height that is zero along the whole
side. No cell is ever excluded: all 200 000 are examined, none cleared, on
the way to a floor of 6e-10 m over a metre and a half (seed 3005) and 6e-8
of a parameter over 1.6 cm (seed 3002).

**Why the plane costs more than the net**: a net partner ends where its wall
ends, so the two walls' charts meet at the one vertex and the search is over
at once. A plane has no ends. Read against it, the twisted wall's section is
the whole seam and the ruling where `s` is zero, which cross at a node on the
wall's side, and both lie outside the plane's own face.

A larger budget does not mend it: past the cells the side's roots are a
graze, and refuse as one. Two readings would:

- the section read over what the plane's face can reach, so that the seam and
  the node are never met; or
- a node on a side of the wall's chart listed as one, as a node inside is.

Neither is a small change to the pass.

**Done when** both unite at the loft's volume, or the row says what the
section spends its budget on and why no smaller search does.

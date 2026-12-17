---
id: the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate
kind: unit
title: the certificate reads a sign where it multiplied a rate by a cell's or a piece's width (decision 1 of PR 8533, the third kind of length)
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: embed/widths-as-signs
closed: 2026-12-13
pr: 9120
---



## Ruling

`docs/DESIGN.md` `[topology.tiers]` (Ev, PR 8533, 2026-12-06): a
certified pair of cells is proved to meet only on what the cells
share; no rate in that proof is multiplied by a length; each reading
it stands on is a sign, read off its enclosure and held against no
band, or a distance.

## What the unit makes true

The sites of the certificate that prove something of one face alone
and still multiply a rate by the width of a cell, or of a piece of an
edge's span, read that rate's sign off its enclosure:

- a corner's other edge leaves toward its face (`leaves_graph`, the
  corner walk's rise, `leaves_line`);
- a chart curve advances one way along a chart axis (`advance`,
  `column_advance`);
- a chart is one-to-one over a cell (`monotone`);
- the corner's leans at `SELF_INTERSECTION_CORNER` (`ray_inside`'s
  lean times an edge's length, the strip end, the line-and-curve
  corner).

The sites and their counts are in
`five-more-injectivity-margins-are-levered-at-a-cell-of-the-sweep`.
That row's note of 2026-11-23 (ruled 2026-11-24) kept `ray_inside`'s lever as "a face's
own extent"; the sentence above is later and governs.

## Not this unit

- The cusp, and every reading beside a tangent contact:
  `beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth`.
- A corner of one face whose edges meet at a straight angle, where
  the rate is zero at the vertex and no sign exists:
  `a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided`
  (with the designers).
- Tier 3's runs:
  `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`.

## Measured before the unit (2026-12-06, probe `embed/no-run-gate-signs-probe` @ 8a16efc1aa, switch S1, on the no-run head)

Over 270 pinned rows and the tour walk: two refusals change the
reading that refuses (first order to second order: a cone cut through
its base, a pencil's cut below its walls' seam), nothing newly
certifies, no pinned must-refuse body turns `Embedded`, one tour
receipt moves. On the filleted box corner the pair plane `2v1` ×
cylinder `9v1` certifies; the body still refuses at the straight-angle
corner, which is not this unit's.

## Measured on main `baf615aee` (2026-12-06/07, `embed/widths-as-signs`)

**Measured on main `baf615aee`**, a runtime switch over every site
below, default ε, test profile at opt 1 (tour at release). Every site
reads as a sign on main; none needed `no-run-gate`'s change under it.

- topo suite, 5141 rows with the slow set, both scalars: no embedding
  sweep's verdict or receipt moves. Five presentation rows that pinned
  the band at the plane corner's leans go red (re-stated below).
- sweep, the 1418 rows of the 156 modules that ask the question: no
  verdict moves; 23 rows' receipts move. The two refusals the probe saw
  change reading (a cone cut through its base, a pencil's cut below
  its walls' seam) keep their payloads on main.
- tour walk, 85 bodies: 82 hold either way; one receipt moves
  (`rocker/rocker`, 273 → 269 discharged).
- `band_turn_overrun_fillet_model`, the box corner leaning square, both
  orders: plane `2v1` × cylinder `9v1` refuses at edge `21v1` on main
  `baf615aee` and certifies (53 → 18 cells); the body refuses at
  `2v1` × `12v1`, the straight-angle corner, which is not this unit's.
  Main certifies the pair itself from `c5f57c3545` on, with this head's
  receipt (the fix pass, below): against current main nothing newly
  certifies.
- `band_turn_overrun_fillet`'s convex sweep with the door asked of each
  of its 126 bodies: verdicts identical main and head (122 Embedded,
  four `Depth 40` refusals at `5v3`×`8v1` twice, `6v3`×`14v3`,
  `3v3`×`12v3`), 17 receipts move. The probe's flip at `3v3`×`10v1` came
  from its own extra sites (`curves_lean`, the tie's readings) and its
  base, not this unit's.

## What the certificate reads

Each site is one of
`[topology.tiers]`' two kinds. A sign is read off its enclosure
(`enclosure_sign_as`: `Margin::sign_of` under `Band::enclosure_sign`),
multiplied by no length:

- a side, at order one, of a piece leaving the vertex it shares:
  - a corner's other edge leaving a curve (`leaving`, for `leaves_graph`
    and the fold-back);
  - a curved other edge's rise in the corner walk (`leaves_curve`);
  - the other edge leaving a line (`leaves_line`);
  - the strip end's two far ends against the other edge's line;
  - each edge against the line through the vertex along `ray_inside`'s
    ray, and the line-and-curve corner's edge against the line along
    its second axis (`present_vertex_corner`).
- the sign of an advance: a chart curve's rate along a chart axis
  (`column_advance`, `line_advances`, `advance`, so `monotone_run`,
  `wedge_advances` and `curve_onward`'s run); a chart's least eigenvalue
  over a cell (`monotone`); a graph's slope (`graph_slope`).

A distance is decided past the band where a piece stands clear of a
separator: the cap's base lean over the reach (`capped`) and the strip
middle's cap height times the base's length, in metres.

The body's geometry ε is conceded where the certificate names it: the
edge's end within the band of the vertex (`on_vertex`) at the corner
sites.

**A face narrower than the band is refused by what does not read its
sides.** A narrow strip end is refused by its cap's distance from the
base. A spike or strip end with an edge across it within the band is
refused by the prism and pyramid builders (`DescriptionUncertified`,
`IntervalNotForward`); a needle triangle by the prism builder
(`WedgeEscalation`, `dihedral_wedge`); a planar lune by the profile
validator (`PathJunctionTurn`). A spike opening into a box `ε/2` wide is
refused by tier 3 (`LaminaWedge`); `3ε` and `0.7Kε` wide, by the prism
builder (`WedgeEscalation`). A dip to the base `ε/2` deep is refused by
the door's distance (`Crosses`); `3ε` and `0.7Kε` deep, by the pair
budget (`Budget { Pairs }`). `narrow_faces_rows` pins the tier-3,
distance and budget legs at both scalars, built, turned and mirrored.

**Of the five-more row's sites**, `leaves_graph`, `leaves_line`,
`monotone_run`'s column and `monotone` are signs. The cusp is
`embed/contact-depth`'s. `curves_lean`'s four sites and
`straight_through` decide a straight angle, a G1 joint or a cusp, and
are the designers' and that lane's, at the band.

**Left at the band:** wedge-clears' acute corner (`present_plane`'s
`in_quadrant`, whether a two-line corner is decided acute, refused or
cut) decides its far ends' leans in metres at the band. Its ray
(`ray_inside`) reads the sign. Filed as
`a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band`.

## Measured against main `312fad6da9` (2026-12-13)

**Nothing newly certifies.** On the merged head `fd9ebc138a` against
main `312fad6da9` (default ε, both scalars, slow set): topo whole, no
verdict and no receipt moves beyond the new narrow-face row's own
asks; sweep's embedding modules (1469 rows), no verdict moves, the
same five reds, 27 receipts move; the fillet model's pair
`2v1` × `9v1` is `Embedded` on both with one receipt (13 discharged,
10 splits), and its body refuses at `2v1` × `12v1` on both (505 → 490
discharged).

These counts were not re-measured on main `3373a6ba31`, which the head
merged after them. That main changes 24 files under `topo`,
`geom-brep`, `geom-core`, `geom` and `sweep` (among them
`validate.rs`, `conic.rs` and `rim_wedge.rs`), but no site this unit
turns, and every measured comparison is head against main on one
base. Main's changes land on both sides of each comparison. The
delta reviewers spot-checked `3373a6ba31` and found no verdict move:
the fillet pair, the sweep rows, 54+ narrow bodies and 48 tour bodies.

## Closed

Merged as PR 9120 (`7fdac0c493`, 2026-12-13). Residue is filed on its own rows: `a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band` (`in_quadrant`, P2/M), `a-narrow-face-a-few-bands-wide-reads-embedded-axis-aligned-and-refuses-turned` (P3, pose dependence), and the hourglass main-red on `work/green/`.

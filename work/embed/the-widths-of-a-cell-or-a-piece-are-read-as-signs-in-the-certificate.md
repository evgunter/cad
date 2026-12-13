---
id: the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate
kind: unit
title: the certificate reads a sign where it multiplied a rate by a cell's or a piece's width (decision 1 of PR 8533, the third kind of length)
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: embed/widths-as-signs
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

## Measured on main and landed (2026-12-06/07, `embed/widths-as-signs`)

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

**What landed.** Each site reads its rate's sign off its enclosure
(`enclosure_sign_as`: `Margin::sign_of` under `Band::enclosure_sign`),
multiplied by no length:

- a corner's other edge leaving a curve (`leaving`, for `leaves_graph`
  and the fold-back) and a curved other edge's rise and advance in the
  corner walk (`leaves_curve`); the other edge leaving a line
  (`leaves_line`). `walk_from_vertex` no longer hands a piece's width.
- the column advance (`column_advance`, `line_advances`, `advance`, so
  `monotone_run`, `wedge_advances` and `curve_onward`'s run).
- the monotone arm (`monotone`).
- the plane corner's sides (`present_plane`: the strip end's two far
  ends, `ray_inside`) and the line-and-curve corner's second axis
  (`present_vertex_corner`). The cap's base lean, read by sign on the
  first head, is a distance again after review (below).

The body's geometry ε off is conceded where the certificate names it:
the edge's end within the band of the vertex (`on_vertex`) at the
corner sites; nothing else was being tolerated at these sites but small
rates.

**A face narrower than the band is not refused at the leans any more.**
No body that could be built puts one on their path: a spike or strip
end with an edge across it within the band is refused by the prism and
pyramid builders (`DescriptionUncertified`, `IntervalNotForward`); a
needle triangle by the prism builder (`WedgeEscalation`,
`dihedral_wedge`); a planar lune by the profile validator
(`PathJunctionTurn`); a spike opening into a box by tier 3
(`LaminaWedge`); a cap half a band off its base at the door by the
distance between the base's wall and the dip's (`Crosses`).
`narrow_faces_rows` pins the last two by kind at both scalars.

**Of the five-more row's sites**, `leaves_graph`, `leaves_line`,
`monotone_run`'s column and `monotone` are signs now. The cusp is
`embed/contact-depth`'s; `curves_lean`'s four sites and
`straight_through` decide a straight angle, a G1 joint or a cusp and are
the designers' and that lane's, still at the band.

**Left, after the merge of main (2026-12-07).** wedge-clears' acute
corner (`present_plane`'s `in_quadrant`, which of two presentations a
two-line corner takes) decides its far ends' leans in metres at the
band. It landed after this unit's measurement and was not measured
here; its ray (`ray_inside`) reads the sign. It stays levered in this
unit (orchestrator, 2026-12-12): filed as
`a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band`.

## Fix pass (2026-12-13)

**Each site is one of the clause's two kinds.** A side is a sign:
`leaving`, `leaves_curve`'s rise and `leaves_line` (the corner's other
edge against the read curve or line continued, sharing the vertex); the
strip end's two leans (the end edge against the other edge's line);
`ray_inside` and `present_vertex_corner`'s side (the edge against the
line through the vertex along the ray or `B`, touching it there alone,
at order one). The column advance, `monotone` and `graph_slope` are
signs that are not sides. The cap's base lean is a distance again,
decided past the band (`positive`), as is main's strip-middle cap
height. `in_quadrant` stays at the band, filed.

**Nothing newly certifies.** On the merged head `fd9ebc138a` against
main `312fad6da9` (default ε, both scalars, slow set): topo whole, no
verdict and no receipt moves beyond the new narrow-face row's own
asks; sweep's embedding modules (1469 rows), no verdict moves, the
same five reds, 27 receipts move; the fillet model's pair
`2v1` × `9v1` is `Embedded` on both with one receipt (13 discharged,
10 splits), and its body refuses at `2v1` × `12v1` on both (505 → 490
discharged).

**Faces narrower than the band, by what refuses them** (both scalars,
built, turned 0.7 rad and mirrored): a spike `ε/2` wide, tier 3
(`LaminaWedge`); `3ε` and `0.7Kε`, the prism builder
(`WedgeEscalation`); a dip `ε/2` deep, the door's distance
(`Crosses`); `3ε` and `0.7Kε`, the pair budget (`Budget { Pairs }`);
both read `Embedded` at `2Kε`. `narrow_faces_rows` pins the tier-3,
distance and budget legs.


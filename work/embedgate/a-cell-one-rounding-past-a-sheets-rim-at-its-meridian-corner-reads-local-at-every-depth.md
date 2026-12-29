---
id: a-cell-one-rounding-past-a-sheets-rim-at-its-meridian-corner-reads-local-at-every-depth
kind: issue
title: A cell a rounding past a curved face's rim, holding the rim's corner with a meridian, keeps an extent with no width, which the meridian then reads as reaching, so it reads Local at every depth
status: review
opened: 2026-12-23
priority: P2
cost: E
pr: 10076
---


## Finding

Found by EMBEDGATE's diagnosis of the horn's cusp (2026-12-23), on the
merge of main into the gate with PR 9876's rim. It does not involve the
cusp, but today only the cusp's probe reaches it: without that, the same
pair spends its budget at the cusp first
(`work/embed/a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts.md`).

The needle's lune turned through 2 (`needle_tip(π/2)`): its sheet face
holds `u` in `[0, 2]` and `v` in `[π/2, π]`. The sheet's window is the
chart's whole `v` range, so halving it cuts at `π/2`, the face's own
rim, and the cell under the rim runs one rounding past it:

- cell `v` in `(1.5707903346824443, 1.570796326794897)`, `u` in
  `(1.999998185830195, 2.0000042475696302)`, the rim's line at
  `1.570796326794897`;
- clipped to the face's extent, `v` is
  `(1.5707963267948966, 1.570796326794897)`, two adjacent numbers;
- the rim's line reads the cell as outside it, by the touch;
- `meets` (`crates/topo/src/injective.rs`) takes a span no wider than
  the touch as reached by every range, so the meridian `u = 2` reads as
  reaching the cell, and `vacuous` is never asked;
- the rectangle then has no width, so the cell is `Unpresented::Local`,
  and so is each smaller cell at that corner. The cap's pair with the
  sheet refuses `Uncertified`, `Departure`, on their shared meridian.

It turns on where the halving falls: with the profile's arc through 1.2
in place of `π/2` no cell stops there and the pair certifies. Both caps
of the needle from above and of the lower needle refuse so, at turns 2
and 3 and, at turn 2, at ε unset, 1e-6 and 1e-12. At turn 0.5 the same
bodies certify.

A nearby closed row,
`work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`,
read a sliver its extent's enclosure left. Here the enclosure is right
and the width is the touch itself.

## The fix

`meets` concedes a touch at each end of the span it reads: an edge that
runs that little into a cell reads as not reaching it. A cell under a rim
and not clipped to the face's extent has the room for that concession,
and is read as holding none of the face. The clip to the extent leaves
only the overlap, a rounding wide, with no room for it. So
`present_chart_in` reads whether an edge reaches the cell against the
cell's own span.

Where the clip leaves the touch or less, that is all of the face the cell
holds, and it is dropped only where it is within ε as a distance
(`within_eps_along`). The touch is a rounding of the parameter, and grows
with it: at `v = 1e3` on a cylinder it is 1.8e-12 m, past an ε of 1e-12.
There the cell read `Local`, as before.

*Since merge 6* `within_eps_along` is gone from `injective.rs`, and the row that pinned the wider
sliver (`a_sliver_wider_than_eps_at_a_corner_is_not_dropped`) with it: a reader
claims what is true of every value in an enclosure (main's PR 9588).

An edge that runs the touch into a cell the clip leaves room in is
conceded whatever its length, as before.

Pinned by
`sweep::all the_football_revolves::a_cap_is_parted_from_the_sheet_at_a_horns_cusp_short_of_half_a_turn`,
whose needles have their rim at `v = π/2`.

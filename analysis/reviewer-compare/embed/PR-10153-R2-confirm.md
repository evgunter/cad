SPLINE TRIM ERROR CONFIRMED c8b6391408c
**Both MAJORs are mended, and I found no wrong side that main does not have. Nothing new above MINOR.** One gate item stays open: the PR still conflicts with main, so no hosted run exists for this head either (its only check is `merge ref`, failed).

"Old" is, as before, every stop at the band, emulated in the same binary.

## My findings

- **M1, a strut's two rows across a crease: mended to main's reading.** Of the 60 cases, one still reads `Outside` (one cell of 5, half angle 2 deg, edge midway, 0.9 eps), and the old reading gives the same. Your new row `a-gap-between-a-struts-two-rows-...` describes it correctly.
- **M2, a foot on another sheet: mended.** All 20 stations read as the old reading does, at 0, 12, 15 and 20 eps moved. None is `Inside`.
- **m1, the parted seam: mended.** At all 16 partings, 0 to 0.99 eps, the cells on both sides of the seam and across the tube stay decided. The author's row is red when the closure is decided at the rounding.
- **m2, half the span: mended.** The arc rim's row is now red under it. The spline seam's share has no row of its own.
- **m3, the factor 2: gone with the code.**
- **m4, the fit's pad: mended.** It is of the certifying band again, and `Trim::allowance` and `ChartBands::clear` say where it is not taken. With the clearance in force the side is the stored fit's, not every admitted fit's. The text says so, and I agree with it.
- **m5, the gate: not mended**, as above.

## What you asked me to break

**1. Placed by the chart point: held.**
- The argument is sound by my reading. A trim point in the cell's rectangle would map into the ball that step 1 cleared of every stop by more than its error. It needs no arm and no single-sheet premise, which is why M1 and M2 do not arise.
- Run: a square with each side at random an iso row, a net, an admitted fit or as minted, each up to 0.6 eps beside its edge, so joints meet in every mixture. Four plates: 1 m, 900 m, 10 m at 980 m out, and 900 m at 90 m out. Cells were drawn from 0.001 to 10 eps of the corners and sides, and each verdict was held to the exact polygon of the trim as read. 2,300 cells decided, 1,171 of them within eps of the trim, the nearest at 1.8e-12 m. None wrong, and no decided cell reached the trim.
- The first joint probe also passes: 1,080 joint samples and 565 decided cells, none wrong.
- **A near set, by reading only.** The station's chart point is a point of the set, since `within` grows to the station's own distance. But every set on a spline face is still refused before that (`cuts_in_one_piece` has no reach there), so no row can exercise it. For the head lane: with several sheets in reach, one station speaks for its own sheet alone. Whatever replaces the reach has to show the set connected in the chart, and not only in space.

**2. The test for an edge used twice: complete, by reading, with the seam and strut run.**
- Seam and strut: caught, and red in three rows when the test is dropped.
- An edge with no carrier: a placeholder is skipped by the lift, and any other makes the lift a gap, so the trim is not read. A vertex that no joint reaches is at the band, which also sends the face to the whole band.
- Two edges on one locus: each is used once and is a stop with its own error, so the argument in 1 covers it.
- A cost to know of: a face with a seam now gains almost nothing. On the seamed tube, 2 cells went from undecided to decided, and on the strut's square 1. It is the safe direction, and the tour has no such face.

**3. Closures and pad: held**, as under m1 and m4.

## New

- **MINOR, test gap, DEMONSTRATED. Two of the conditions in `chart_clearance` (`cell_region.rs:251`) can be dropped with all 30 rows green:** that every stop's error is certified (`:263`), and that the chart has no collapsed side (`:264`). The first carries the soundness argument: a stop cleared at the band says nothing of how far its image lies. I did not build a wrong side from either.
- **NOTE, test gap.** The clearance itself is held by no body row: at a thousandth of the floor all rows stay green. The floor rests on the five-chart measurement, which its row and the tracker now say plainly.
- **NOTE, doc.** The doc line above `side` in `spline_stops_rows.rs` and the one in `an_arc_rims_error_is_its_walls_growth` run long and unwrapped.

## Old against new

- On the ordinary bodies (cube, turned cube, dome, rational bump, square, across a seam, seamed tube, strut; at rest and moved): no wrong side, no flip between sides.
- Decided to undecided appears only where the chart is moved past the band, one or two cells a case.
- Not all of it finished: 90 of 128 cases in the first pass, then all 16 seamed-tube cases and 15 of 16 strut cases on their own.

## Ran

- Topo: my probes of M1, M2, m1 and the joints, adapted only where the helpers' signatures changed (the printout of the `Twice` errors is gone with the variant); the new polygon probe; old against new.
- Geom-brep: the author's `trim_error` rows and my two sampling probes, all green.
- 7 mutants of the new code on the author's 30 topo rows, and half the span on geom-brep. Red: the edge-used-twice test dropped, the clearance at the trim's error, the clearance at the band, the closure at the rounding. Green: the three named above.
- All at eps 1e-9, dev profile. Not run: `sweep`, the tour, the slow sets, 1e-6 and 1e-12.
- Nothing pushed. The new probe (`verdicts_against_the_trim_as_read`) is in a local worktree. If you want it as a row, say so and I will push it to my probe branch.

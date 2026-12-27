# Review of PR 11775 ("each image once"), at `1ee5fa6ff9`

Against its base on main, `7c4146d9eb`. Harness: `review-11775/`, ε 1e-9.

## Verdict: APPROVE

No row, outcome or volume moved. Notes only.

## 1. Can an early row be another than the finish's?

**In no case that I found, by reading or by running.** By reading:

- It is the same door (`fill_face`), the same `tol`, the same chart. What differs is
  the edge's *description*, and on a spline chart the image is derived from it
  (`nurbs_iso_derive`). The describer changes it right after the call. Between an
  own-chart image, an intersection, a shared row and an on-pair the schedule ends
  at the same candidates, or at the general image, a function of the carrier alone.
- **An edge changed later.** Where the describer keeps the carrier and interval the
  row stands; where it writes a chord, the door drops the row and its two joints
  (`Completes`). A join kills the halves and their rows with them. A split
  restricts the row, and a carried fit is what a fresh derivation gives.
- **A tangency** is the one description from which the finish cannot derive an
  image on a spline chart, so an early row could carry a body through that main
  refuses. The poses that I made for it refuse earlier, alike on both sides.
- **A discarded face** is gone before the output stage; a face with an open null
  edge refuses whole and is left as found.

**Run**, main and the PR paired:

| | Compared | Differ |
|---|---|---|
| Random Booleans (lofts through and on boxes, cylinders, cones, balls, tori, lofts, random motions; union, meet, A∖B) | 164 outcomes with volume, pads and counts | 0 |
| Their rows on spline walls, on the first 157 | 2,314 rows: image bit for bit, joint element, envelope | 0 |
| One loft cut again and again | the same | 0 |
| A brick flush with a stadium loft's flats, four operations | 16 | 0 |
| A twisted square loft, cut three ways (`f64`) | every row and element | 0 |

At `Interval` and `Dual64` a cut across a spline wall is refused before this, alike
on both. `Sym` not run.

## 2. Refusals

None comes earlier or in other words. The call's own answer is dropped, so a face
that refuses keeps its gaps and the finish words it. By reading, a later
`split_edge` of an edge that now has a row can refuse at that row's joint where a
rowless edge could not; the finish decided the same joint. Not seen.

## 3. The two rows

| | `..._are_the_finished_bodys_own` | `..._each_image_on_its_wall_once` |
|---|---|---|
| as it is | green | green |
| the call taken out | green, as its text says | **red**, 32 against 16 |
| the early rows made at 30 ε | **red**, at a fitted image | green |

So each holds its half. (Run as an example of `sweep`, not under nextest.)

## 4. Cost

Nothing for a body with no spline wall but a look at each seam edge's two faces, and
nothing where no seam edge is left. A face that refuses is derived three times
where it was derived twice. The paired random runs took 0.90 to 0.96 of main's time;
that build turns on `read-pins-testing`, so take the body's instruction counts.

## Notes

- **n1. For PR 10996's merge**: it cuts seam edges at turns inside
  `describe_minted_edges`. This call belongs after that cut, or each piece of a cut
  edge starts from a row made for the whole.
- **n2 (Q5, sure)** The title is wider than the change. `slit.rs:782` (the edges a
  parting mints), the merge door's kept boundaries and `splitting/finish.rs:1079`
  (a split by a plane) describe without completing first, so there an image can
  still be made twice. By reading.
- **n3 (Q1, sure)** `complete_spline_faces` and `edge_join::complete_kept_faces` are
  one function but for the spline filter and the list of edges: the same set, the
  same dropped answer, the same two comments.
- **n4 (Q3)** "16" is a count of decisions, and any change to the probe's schedule
  moves it. The row says what it counts; a ratio to the images would last longer.
- Style questions asked: Q1 to Q5. Not run: the crates' suites.

# Review report, PR 10229

Head `9aa3cd9bf5`. Main read at `origin/main` as fetched during this review (merge base `2aea531bc4`).

**Verdict: NOT-MERGEABLE-AS-IS.** The reason is mechanical: it conflicts with main, and merged it does not compile. I found no wrong certificate and no unsound presentation. With findings 1 to 3 fixed I would approve.

## Findings

**1. MAJOR, sure, run. Merged with current main, `topo` does not build.** Main's `31c4670d0` removed `Bounds::lo`/`hi` and deleted `certified_endpoint_census.rs`.
- `injective.rs` merges with no conflict, then `cargo check -p topo --lib` gives E0599 at `run.lo()` in `closed_line_at`. That was the only error in the lib; I did not build the tests there.
- The census file is a modify/delete conflict. The pin and note edits, the body's census section and the PR's edit to the `main-red-…-478-…` row all concern a test that is gone.

**2. MINOR (test), sure, run. `two_such_walls_folded_over_each_other_are_not_parted` cannot fail** (`closed_line_rows.rs`).
- `wall()` sets `facts: None`, and `first_order` refuses that before presenting either face. Every cell returns `Refuse(Unsupported { "read with no tier-3 verdict…" })`.
- The body's "No condition above turns that row" is true, but because the reading is never reached.
- The property does hold. With facts and an edge run supplied, the folded pair gives `Cusp`. 1,464 random pairs of walls on one side of one rim, all presented, gave 0 certificates.

**3. MINOR (false claim, unguarded condition), sure, run. The `wraps` guard in `present_closed_line` is load-bearing.** The code says "Defence, which no row reaches: a cell a turn wide is refused before it comes here", and the body repeats it.
- With short arms (0.01 to 0.3 rad) and cells from exactly a turn to a turn + 0.6 wide, this guard alone refused 12,816 posed cells. Without it they are presented. The count was the same with no extent, a turn-wide extent, and `loops` set.
- The PR's "a turn wide" case uses arms π long, which something else refuses.
- I did not show that such a presentation is wrong, nor that a real body reaches one. Correct the comment and body, and add a short-arm row.

**4. MINOR (stale docs), sure, inspection.** The new arm changed what these say:
- `unread_corners`: "Its reading comes through `corner_read`, `beside_read` and `far_read` alone." There is now a fourth way.
- `straight_angle`: a wall running back along the read edge is one "the order-two reading does not read". Here it is read.
- Module docs, **the depth**: conceded "at a straight-angle corner". It is now conceded for a wall running back too.
- `on_vertex` lists what `R` is at each caller, and its bound is argued where the segment lies in `R`. The new caller does not widen its rectangle to `V`, which may be in the ball and outside the cell. I believe this is harmless on a cylinder, where the partials have constant length, but it is not said.

**5. MINOR (undisclosed cost), sure that the type changes, likely on cost.** A corner of this shape whose wall is not decided used to be `Structural`, refused at once. It is now `Local` at every depth, so the walk splits to its floor. In my fuzz about 29,400 of 46,600 posed cells moved so. The slope-rounds-off-zero case the PR files is one of these. `far_read` discloses the same cost; this does not.

**6. NOTE, sure, run. No row guards asking the walls over `R` as well as the cell.** Asking over the cell alone leaves all eight rows green. The body tests only the opposite mutant (over `R` alone). Dropping the `toward` filter is green too.

**7. NOTE, sure, run. "A rounding short of the turn" is not always read.** A linear rim from 0 to the `f64` below 2π is `Local` at half-widths 0.1 and 1e-3, with the arms and with none, so this is not the new code's doing. The `Linear` row covers only −π to the `f64` below π.

**8. NOTE, sure, inspection.** The presentation carries `corner: false`, though it reads through a vertex and makes a corner's concessions. `present_line_corner` sets `true`. For this kind of zero I found it used only in the walk's `cornered` count.

## The claims

1. **Holds.** In 46,628 random posed cells (1 to 3 arms, tangent, steep, falling, wide-rate, offset and near-turn arms, both rim forms), 7,550 were presented. None had a sampled arm point in the cell more than 2 ε across the rim, and none had a rectangle missing the face's side. Chart seams are dropped as no boundary, as elsewhere. Extent placement is by inspection.
2. **Holds.** Runs of 0 and just under half a turn are not taken. Just over half a turn and 0.9 turn are taken as the rim, then refused `Local` by coverage. One and two turns are read on the right side for all four of use direction × face sense. Two closed edges at `V`: by inspection, refused.
3. **Holds.** Real dips from 0.3 to 100 ε with a point rate are all refused. Where the rate's enclosure holds zero, depth is accepted to 0.999 ε and refused from 1.001 ε, both sides of `V`, at half-widths 0.1, 1e-3 and 1e-6.
4. **Holds, with a caveat.** The start's gap is also cut between 0.999 and 1.001 ε. A 0.9 ε gap with a 0.999 ε depth is accepted, so the two reach nearly 2 ε together. The module docs say they are not summed, and a line's corner uses the same two tests.
5. **Holds** for which vertex and pair. The reading may still refuse in that cell (finding 5).
6. **Holds.** The old code presented none of the 46,628 cells, so no reading was lost. With a single-use closed rim, the loop has at least two more wall ends at `V`, where the old two-wall readings do not apply. `Crosses` by inspection only.
7. **Mostly.** Each red in the body's table that I repeated was reproduced: the walls not asked (5 rows), one way only (3 rows each), `R` alone, copies, half turn, unshared, not a cylinder, `Iso::full`, any wall, closed wall, another vertex, corner typed unread. The bend is guarded twice: dropping its sign test is green, dropping depth too turns 3 rows red. The turn-wide guard is not (finding 3), and one row is vacuous (finding 2).
8. The body results on the gate were not rerun. Topo's fast set at the head: 5,893 passed, as the body says.

## Ratings

- **Idiom and structure: 4.** Reuses `leaves_line` and the line reading whole, but repeats `present_line_corner`'s placing of line and vertex.
- **Test quality: 3.** Seven rows turn red under a mutant; one cannot fail, and the load-bearing turn guard has no row.
- **Honesty of docs and comments: 3.** Concessions and limits are stated openly, but the "defence" claim is false and four neighbouring docs went stale.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. These do not block.

- **Matters most.** Q1, `present_closed_line` against `present_line_corner`, likely: placing the line, lifting `V` by whole turns, building `vertex` by axis, hulling with the cell and testing `wraps` are written out again. `beside_line` holds a third version of part of it. I would look for others among the line readers.
- **Matters most.** Q4, `unread_corners`, sure: the list of readings exists as code and as prose in several docs, and each new reading has to find them all. Finding 4 is one instance of a class.
- Q7, `leaves(Positive).or_else(|_| leaves(Negative))`, likely: "either way" is expressed by walking twice and dropping the first error. `line_away: Option<Sign>` already uses `None` for "no order two", so the third case has nowhere to go.
- Q7, `curved_walls`, unsure: "no other vertex in the cell" is part of the reading's premise, but is tested at the call and not in `closed_line_at` or `present_closed_line`.
- Q2, `present_closed_line`, unsure: about 50 lines of argument over about 90 of code. The one short claim in it that I could falsify was wrong.
- Q6, sure: what is left unread has tracker rows; the cost in finding 5 has none.

## Not checked

The gate branch bodies and the sweep tests; topo's slow set; crates that depend on topo; the 1e-6 and 1e-12 runs; clippy and the gate scripts; the merged tree beyond the lib check; whether a real body reaches a turn-wide cell here; the traced figures in the new tracker rows.

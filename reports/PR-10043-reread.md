# Re-read: PR 10043's fixes at `eac59250bc6`

**Verdict: APPROVE-WITH-FIXES.** The MAJOR is closed and the new rule held against everything I ran. Two of its readings are unpinned; rows that pin them are pushed and should land before the merge. Nothing else blocks.

Rows: `scalar/review-profile-width` at `dd94fd518` (the PR head merged in, plus `crates/profile/tests/a_third_corner_is_read_from_any_start.rs` and its line in `all.rs`; no trailers). An intermediate commit there, `912677208`, does not build (the merge doubled one module line); the tip does, and differs from the PR head by the new row alone.

## My first findings, as ruled

| Finding | State at this head |
|---|---|
| 1. Two arcs within ε beside a shallow crossing validate | **Closed.** My fixture is green; in the re-run fuzz no loop thinner than ε validates. |
| 2. A definite `NonSimple` became an escalation | **Closed.** 0 of the loops main refuses as `NonSimple` changed kind or pair. |
| 3. Booleans on 10–15ε loops end as a defect | **Closed as ruled**: the unit's row says a valid profile now reaches `ring_run_ccw`. The PR body does not say so yet. |
| 4. The 15ε square, partly revolved | **Closed as ruled**, on the row. |
| 5. `SliverLoop`'s false recourse | **Closed**: the message now offers only redrawing. |
| 6. Prose the MAJOR made untrue | **Closed** for the README and `arc_arc`. One sentence left, see N3. |
| 7. The quarter-turn step and K | **Closed**: gone with `run_together`. |
| 8. Other unlisted moves | **Closed**: the pair pass and `rejections.rs` are main's again. |

## New findings

**N1. MINOR, DEMONSTRATED (sure). Two of the three corner readings are unpinned.** `validate::judge_opposite`'s three-segment arm changed from `(0..3)` to `(0..1)` leaves the whole profile suite green (870 run, only main's `raw_door_census` red). Every three-segment row stores the long segment first. My row stores the loop from each corner in turn and is red under that mutant. **Lands before merge.**

**N2. MINOR, DEMONSTRATED (sure). The across reading is unpinned on holes.** `judge_opposite` asked of the first loop only (`.take(1)`) is also green. My second row puts the three-arc loop and the shallow-crossing two-arc sliver inside a rectangle as holes; red under that mutant. **Lands before merge.**

**N3. NOTE, BY-INSPECTION (likely).** `validate.rs` module doc still says "Two segments within ε of each other away from their shared vertex refuse there". A cusp's stretch is within ε away from its vertex and is valid by ruling, and for two- and three-segment loops the refusal is now the loop's across reading, not a pair's.

**N4. NOTE, BY-INSPECTION (likely).** `no_loop_within_eps_of_itself_validates` holds a valid three-segment loop to a width over 1ε, where two-segment loops are held to 9ε. A three-segment loop 2ε wide validating would pass it.

**N5. NOTE, DEMONSTRATED (sure), main's own and out of scope.** 309 of 12,000 triangles with one shallow arc side refuse at `f64` as `NonSimple Crossing` and validate at `Interval`, identically on main. They look like the known false crossings of `a-line-arc-near-tangent-crossing-resolves-coarser-than-eps`; that row may want the `Interval` disagreement added.

## Claims

1. **Held.** Algebra: with both corners within ε of both circles, the gap is one-signed monotone from each corner to the middle; I checked the one way it could fail (corners in the two zones either side of a lens, middle off-centre) and it needs g ≤ about 1.2ε, where the lens is thin anyway. Fuzz: 0 thin loops valid across lenses, lenses past a half turn (bulge to 30), near-concentric pairs from 5ε apart, any two radii either side, discs with a tiny arc.
2. **Held in my sample.** Two long arcs from a cusp with a short closing line (12,000), triangles by height with and without an arc side (12,000), arc-arc-line (24,000): none within ε of itself validates. By reasoning, the remaining thin shapes are wedges open by at least Kε at one end, which the ruling allows.
3. **Held by reasoning, not executed.** I walked the four-segment forms of both slivers (each long arc split in two, or two short closing segments): the extra corner is always an end of a non-neighbour, and the pair pass reads it.
4. **Held.** 120,000 loops, same seeds on main and head: 0 that main validates refuse or escalate, 0 change orientation. Newly valid: 1,566, every one a `loop_orientation` escalation on main, none under 10ε wide.
5. **Held.** 0 name changes among main's `NonSimple` refusals. The only moves are `SliverLoop` → `Overlap` (876) and one `loop_orientation` escalation → `circle_side`.
6. **Held in my sample.** No class of `f64`-valid, `Interval`-refused loop that main does not also have, and none at the across reading.
7. **Held for five mutants, falsified for two.**

| Mutant | Result |
|---|---|
| two-arc arm off | red, 4 rows |
| three-segment arm off | red, 2 rows |
| wrong corner read | red, 12+ rows |
| `arcs_lie_along` by span only | red, 11 rows |
| `arcs_lie_along` by circle only | red, 12+ rows |
| three-segment arm, first segment only | **green** (N1) |
| first loop only | **green** (N2) |

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q7.
- **Q7 (likely).** `arcs_lie_along` returns `Ok(false)` for an arc and a line, and for a full turn, behind two `let … else`. `judge_opposite` calls it for any two-segment loop and relies on that; the name says two arcs.
- **Q2 (unsure).** `arcs_lie_along`'s "Either arc's middle would do" is stated, and the code reads only the second's. The unit row `two_arcs_lie_along_each_other_by_their_middles` does check both orders on one circle; nothing checks it on a near-full-turn arc, where `arc_span`'s compression differs by order. My fuzz's disc family found no disagreement.
- **Q4 (likely).** `Gate::LoopOrientation` is still `Lever(COINCIDENCE_RECOURSE)` (raised last time, not ruled).

## Executed

- Head built in its own target directory, main in another (the hazard from last time cannot recur).
- PR rows `a_thin_loop_*` and my first fixture: green.
- Differential fuzz at ε = 1e-9: 12,000 draws × 10 families (the six from before, plus lenses past a half turn, two arcs of any radii, triangles, cusp-and-closing-line), `f64` and `Interval`, main and head.
- Seven mutants over the full profile suite; the two new rows at the head (green) and under both surviving mutants (red).

**Not executed:** ε = 1e-6 and 1e-12; the large-scale orientation fuzz again (`loop_orientation` is unchanged since the first head); downstream extrude, revolve and Boolean again; dependents' suites; fmt on the PR, clippy, gates; a four-segment fuzz.

## Before merge

N1 and N2: take the row file from `scalar/review-profile-width`. The PR body should be brought up to this head, including the line that a valid profile now reaches `ring_run_ccw`. N3–N5 can follow.

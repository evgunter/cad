SIDE ON A TORUS REVIEW

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no crossed edge called clear and no wrong side in any setting that a door can hand the walk. Three MINORs: one argument in the code is too weak for what rests on it, one mutant of the bound survives the rows, and one doc and tracker sweep.

## Claims

1. **`circles_apart` is never over the distance: HELD.** The proof is right: 2·sin(θ/2) ≤ √2·sin θ for θ ≤ π/2, and an axis is a line, so near half a turn is the short way. Brute force: 133,474 pairs, 85,724 of them with a positive bound; radii 20 µm to 100 m; turns 0, 1e-17 to 1, about π/2, and up to π; axes off unit by up to 4 ulps; centres up to 1 km off the origin. The worst excess is 3.3 ulps of the coordinates' size at `f64`, and 2.8 for `Interval`'s lower end.

2. **A crossed edge is never called clear: HELD, by a premise that the code does not state** (MINOR 1).
   - The band is not "far tighter than ε". `placement_band`'s top is the worst `miss + pin`, and `miss` is `distance_within(surface, zero)`, never under the band's zero.
   - Torus walks at tops 1e-6 to 1e-11, edges moved up to 0.9 of the top, together or each alone: 0 wrong (counts at 4).
   - Corners that gape by all that `miss + pin ≤ top` allows: 8,458 walks, 0 wrong. In the plane, 60M sampled corners, none that fools the leg.

3. **The leg's end: HELD.** The bound is on the whole circle, so an edge called clear is past the band from the end too. By inspection, and by the aimed paths in the walks.

4. **No answered side differs: HELD on what I ran.** I did not re-run your 33 bodies. Each station was read with the old reading, the new one, and a truth from the chart:
   | faces | stations | wrong | differ | lost | newly answered |
   |---|---|---|---|---|---|
   | torus, circle edges (parallel, meridian, Villarceau) | 62,263 | 0 | 0 | 0 | 331, all right |
   | torus, mixed with open splines | 13,251 | 0 | 0 | 0 | 63, all right |
   | cone strips, 5° to 89.9°, circles and ellipses | 29,880 | 0 | 0 | 0 | 0 |
   | sphere cap: doors / two-leg paths | 15,552 / 31,104 | 0 | 0 | 0 | 0 |
   - `Interval` on a torus: 5,855 stations, all answered, 0 wrong.
   - Not covered: spiric edges against the old reading (only the existing rows), seams, a spindle sheet, a cylinder.
   - A first run showed one wrong side, the same in both readings. It was my fixture, whose corner gaped by about 4 bands. With one vertex per corner it is gone.

5. **What is newly answered is right: HELD**, 394 of 394.

6. **The memo: HELD, by inspection.** The band is fixed for the memo, the key is side, window and the station's bits, and the placed window returns before the memo. `stations` rests on the same key.

7. **The replaced row held the defect: HELD.** It wanted two circles 7e-5 m apart undecided, and the equator half keeps what was worth keeping. **`KEPT_TORUS`: HELD.** Over all 2,880 answers of that row: 0 lost, 4 new, 0 differ. One query left the count (`v1` at 0.004, now read on every frame). Two entered (`v0` at 0.904 and 0.987), refused on all six frames before and after.

8. **The rows can go red: HELD but for one mutant** (MINOR 2):
   | mutant | red |
   |---|---|
   | old reading | the crest row, the distance row, `KEPT_TORUS` |
   | turn dropped | the bound's row |
   | slide dropped | the bound's row, `KEPT_TORUS` |
   | slide halved | the bound's row |
   | **turn halved** | **none of the 11 rows run** |
   | undecided taken for clear; zero too | the distance row, `KEPT_TORUS` |

9. **Docs, rows and PR body: MINOR 3.** The rest that I checked is true.

10. **Would I have built it so? Yes.** I looked for the same second order in the other pairs and found none, by reading only: a meridian edge beside a meridian leg, a parallel by a sphere's equator and an ellipse by its own top are first order; a spline by the crest is read across the square sphere. A sphere's small circles near their own pole had a mild form of it (height over distance is the sine of the angular radius), and this mends that too.

## MINOR

1. **`Round::clear_of`'s reason does not carry its conclusion** (`region.rs`, "by no more than the band"). Contract / doc / test gap. DEMONSTRATED at the walk; by inspection not reachable from a door.
   - The comment argues for one edge alone. A neighbour's end matters too: the leg may pass through the gap at a corner.
   - Torus (2, 0.5), band top b = 1e-9. The parallel edge is 0.99b off along the normal, its foot 0.2b over the leg. The meridians end 1.6b over and 1.25b under the leg. Every stop is within b of the torus, each gap is one vertex within b of both ends, and the edge is 1.01b from the leg, so clear. A point far outside reads `Some(true)`; the old reading says `Some(false)`. The same on 24 of 24 variants.
   - What saves it is that `EdgeErrors::of` sums `miss + pin`, so an edge far off has little left for its corner. At the run's own band, errors within about ε and K > 2 leave no room.
   - Wanted: say so at `clear_of` and at `placement_band`, whose doc names only `Square::reach` as resting on it, and a row with corners at that limit. Whoever tightens `at_ends` to `max(miss, pin)` would get wrong sides with every present row green.

2. **`two_circles_are_never_nearer_than_they_are_said_to_be` passes with the turn's coefficient at 1.** Test gap, DEMONSTRATED: the mutant is over the distance on 42 of my 133,474 pairs. The needed coefficient is √2 and the code has 2. Its few poses do not reach one where the turn is spent whole.

3. **Text that this change made stale, and the tracker.** Doc.
   - `region.rs` header: `clear_of` is what "a straight leg answers of a line edge". A round leg answers now.
   - `Legs::COMPONENT`'s doc, and the `Component` lines of `ruled_region.rs` and `sphere_region.rs`, omit the new margin. Only the torus's was updated. `ruled_region.rs`'s step 2 says that every edge but a line beside a ruling is read by its crossing.
   - The PR body "files and closes" the P1 row, whose header on this head says `status: open` with no `closed:`.

## NOTE

- No row covers `RegionMemo::sides`. It moves no answer, only time.
- I did not repeat the timing table.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 lightly: the filed P2 is a schedule. The two that matter most are marked *.

- * **Q2/Q4: a soundness premise that lives in another module's sum** (`region.rs` `clear_of`; `cell_region.rs` `EdgeErrors::of`, `placement_band`). This is MINOR 1 as a class: the walk rests on what the band's top includes, and each reading that does so argues it by itself in prose. I would look at `Square::reach` and `OnSurface::meet` for the same. `sure` of this one, `unsure` of the others.
- * **Q1: `RegionMemo::sides` beside `RegionMemo::stations`** (`clearance.rs`). Two maps with one key, for two doors that both place one station, differing in the band and in the answer's type. The field docs do not say why one is not the other. `likely`
- **Q1: `decided_apart` and the end of `one_side_along`** (`region.rs`) are the same detach, match and `splice_superseded`, each with its own lint reason, and one doc points at the other for the argument. `sure`
- **Q7: `clear_of` matches the carrier, then converts both and calls the other arm `unreachable!`.** One `let ... else { return false }` on the edge's circle would hold it by its shape. `likely`
- **Q7: `_end` is unused by the round reading**, and the doc has to say so. The trait now serves two readings, of which one is about a stretch and the other about a whole curve. `unsure`
- **Q2: `KEPT_TORUS`'s doc is a history** (35, 33, 20, 19, 28, 29) that grows by a sentence with each change. The count can rise or fall with nothing wrong. The assertion that does the work is that no frame answers against another. `likely`

## Spec deviations

None that the PR leaves unreported. The replaced row and the moved count are both disclosed, and I agree with both.

## Rubric

- Idiom and structure: 4. A small bound in the right place; the superseded pattern is copied.
- Test quality: 4. The rows go red on the defect; one mutant survives, and nothing pins the premise.
- Doc and comment honesty: 3. The bound's proof is exact; `clear_of`'s reason is short of its claim, and the sibling docs were not swept.

## Executed

- Executed: my probes in a debug build; the 53 rows of `region` and `torus_region`, all green unmutated; 7 mutants over 11 of those rows; `work.py lint`, ok.
- Read only: the memo, claim 10, the reachability half of MINOR 1.
- Not run: the slow set, `sweep`, clippy, any real body through a boolean.
- Probes: `embed/a-torus-faces-side-is-read-in-milliseconds-review-7q4k` at 746be1941f, not for merge. `MUT=1..7` picks a mutant.
- Wall clock: about 35 minutes.

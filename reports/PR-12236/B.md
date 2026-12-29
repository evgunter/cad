# (this reviewer), PR 12236 at 7f552ff4ee: NOT-MERGEABLE-AS-IS

I found no silent wrong answer. What blocks it: nine `sweep` rows that main passes are red on this head, and one of them shows a reader that now takes the region door's refusal wrongly. Both look like small fixes.
Main is the merge base, ba2b770b1b. Probes: branch `review/12236-x`.

## Findings

**1. MAJOR, DEMONSTRATED, sure. Nine `sweep` rows are red.** Main 9/9 green, head 0/9, at each of 1e-9, 1e-6 and 1.37e-12.

Not in the slow filter, so in the fast set:
- `a_rest_with_an_arc_is_one_record.rs:79` a_recorded_pair_that_stays_unread_is_not_called_stale. It wants `NonPlanarTrim`.
- `curved_copies_filling_one_volume.rs:431` copies_apart_within_the_band_are_no_interference. The end discs of two cylinder copies in band are now `SameSideInterference`. The answer looks right to me and is what the README says of aligned planar pairs in band, but the row's doc forbids it, and the PR does not mention the change. `work/atrest/an-aligned-in-band-pair-is-never-read-as-interference.md` needs a look too.
- `an_op_never_joins_two_pieces_that_rest_on_each_other.rs:1449` a_piece_that_reaches_over_a_rim... The round seat is now on record, an improvement.
- `point_touch_records.rs:833` and `:881`. Fewer pairs are left unread.

In the slow set:
- `an_op_never_joins...rs:895` a_seat_merged_with_a_flush_bridge_still_refuses: finding 2.
- `cross_solid_apart.rs:993`, `:1239`, `:1305`. The scenes stay loud, but the flat pairs are no longer refused.

Eight want restating, each with a look at what it guarded. The body says only that the *slow* sets of other crates were not run. The fast ones were not either, and `sweep` is the first dependent.

**2. MAJOR, DEMONSTRATED, sure. `confirm_patch` reads the door's new refusal wrongly** (`census.rs:21111`).
- `TouchingBoundary` is final there. Any other refusal goes on to `face_interiors_meet`, which can say that the two only abut.
- Main refused an arc pair with `NonPlanarTrim`, so it reached that reading. The head says `TouchingBoundary`, so the pair is unread and the record's carry is refused. I traced this in the flush-bridge scene.
- What a user sees, uniting a bridge with two bars at rest: main says "the result would be one solid touching itself over an area". The head says "could not carry a contact record... could not be read".
- Square bars already get the bad refusal on main, so it is an old polygon defect that this PR extends to arcs.
- I looked for an op that builds on main and refuses here and did not make one: my groove cuts are refused on both trees for another reason. By reading I see nothing that rules it out.

**3. MINOR, sure (by inspection, and by finding 2). "In the kernel only the check at rest calls them" is false.**
- `boolean/ops.rs:8262` asks `census::joined_rest`, and so `opposed_rest`.
- Booleans and blends confirm carried records through `RecordConfirm` and `confirm_patch`.
- `flush_pairs` asks `aligned_area`.

**4. MINOR, DEMONSTRATED, sure. More ordinary scenes stay loud than the body tells.** Findings on main -&gt; head, at 1e-6:
- two plates side by side, a rounded corner on the shared side: 10 -&gt; 4
- block level with the plate, starting where the arc ends: 11 -&gt; 5
- half-round post, flat side against a plain plate: 6 -&gt; 4
- two half rounds back to back: 8 -&gt; 6
- wall standing on a plate across a hole: 6 -&gt; 6
- half round on the plate, flat side flush with the plate's side: 3 -&gt; 3
- two rounded plates stacked: 6 -&gt; 6
- post in a hole of its own size, level: 25 -&gt; 23

The first four end a touch where an arc starts, so they are the P1 row's class, but its scene is a block over the end and does not suggest how common the class is. Some of the others are curved seats, which the body does name. The wall across a hole is neither.

**5. MINOR, by inspection, sure. `on_one_plane` drops pairs from two comparisons unchecked** (`census.rs`, `decided_meeting_rows`). Its doc says that no pose leaves such a pair unread, and nothing asserts it: a coplanar pair that lost its refusal at one of those poses would pass. The new `flat_faces_that_share_no_area_are_told_as_apart` covers two poses. Asserting that each dropped pair is in `apart` or decided would close it.

**6. NOTE, sure. A flat pair with an arc is refused as "a curved face of one is within reach of the other"**, though both faces are flat. Main says the same. After this PR it is most of what a user meets here.

## Claims
1. **Held, as far as I attacked it.** 12,441 random document scenes (rounded and bitten corners, holes, D-shapes, discs, Ls, frames; lattice, tilted, free, 30 to 300 eps off) against my own signed-distance reference: 0 wrong, at three tolerances. Thin spots: planes that cross almost level are hit only by chance, and "dips and comes back within the band" only through the hair scenes. My reading of the argument found no hole.
2. **Held**, same scenes, and by reading: an arc of the plane's face can cross the foot only at an edge pair, which the curved-edge pass reads.
3. **Held.** 130 touching scenes with nothing on record: every sampled touch point was in both cells of some finding. Passing met pairs by unread (planted) changed 57 of 1,200 scenes, none to silent.
4. **Held** in the same 130 scenes. Tangent rims and an arc tangent to a side stay loud.
5. **Held through whole scenes only.** I did not test the door by itself against a reference, and no ellipse was in my shapes.
6. **Held** for corners that the scenes reach. I did not target thin corners or a loop that passes its vertex twice.
7. **Not checked for boxes.** The three tolerances: yes, for claim 1.
8. **Not checked** as decision records. The 46 arc-free scenes in the comparison gave the same rows and verdicts on both trees.
9. **Fell in part**: finding 5, and nine rows outside the diff that should have changed.
10. **Fell**: finding 4.
11. **Partly checked.** Four faults of mine in `geom-brep` (a cut skipped, `shares` always yes, the arc's area dropped, the radii term of `parted_by` dropped) each turn a row red. I could not run `topo`'s own rows: the test binary was killed for memory at 13.8 GB. The branch you keep unpinned (the faces' own edges asked after any refusal) changed nothing in 1,200 scenes either. I would let it go, or file it.
12. **Fell**: findings 2 and 3.
13. **Held.** 600 scenes, two runs each: 25.7 and 26.0 s of CPU on main, 26.2 and 28.2 s here.
14. **Both closings and both new rows read true.** P1 fits the new one, whose text should name the scenes in finding 4. Stale now: `work/scalar/a-crescent-seat-a-thousand-bands-deep-is-not-certified.md` says an arc pair refuses with `NonPlanarTrim`.

**Head against main**, 3,632 scenes run on both: nothing went from quiet to loud. Of 1,126 lattice touches, main is quiet on 72 and the head on 502. That is a large gain.

**As a newcomer**: a 30 eps overlap gives one clear finding that names the two parts and their faces. A 2 or 5 eps offset gives four "could not look" findings, and a 30 eps gap is quiet. "Move the geometry so the faces clearly touch" is said of seats that clearly do; main says it too.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first two matter most.
- **Q5, sure.** `census/in_plane.rs:53`: "That is the verdict, and the only one." The module now has a second verdict, `arcs_in_sight`, which is not "apart", and neither the header nor its title knows of it.
- **Q4, sure.** `census.rs:16000` says arm 1 clears a pair "ONLY on a definitely-positive separation margin", and `:16039` says of a curved rim "no lane holds it". The new paragraph between them says otherwise. The class is prose resting on "arcs are not read": also `blend_carries_contacts.rs:274` and the header of `a_rest_with_an_arc_is_one_record.rs`.
- **Q4, sure.** `chart_region.rs:1894`, `:2291` and `:7804` name `loop_measures`, `proper_crossings` and `polygon_relation`, which are gone or test shims.
- **Q1, sure.** `mod of_polygons` (`chart_region.rs:5690`) keeps four old names and a trait alive for tests alone, so the file has two vocabularies.
- **Q1, likely.** `outline_apart::Edge` and `outline::OutlineEdge` nearly repeat each other. `Edge.arc: Option&lt;OutlineEdge&gt;` (`outline_apart.rs:136`) holds a whole edge whose own `arc` must be `Some`, by convention.
- **Q2, sure.** `Outline::with_corners` (`outline.rs:349`) is right for an arc only if `map` is the identity. Prose says so and nothing enforces it.
- **Q7, likely.** `let arcs = ... &amp;&amp; refused(|_| true)` (`census.rs:12010`): neither the name nor the closure says "refused at all".
- **Q3, sure.** `two_discs_that_touch_at_their_rims_stay_loud` also passes on rows with no finding, which is not loud.
- **Q8, likely.** `outline.rs` is a good home, and `outline_apart` over it is the right way round. `chart_region.rs` is past 10,300 lines; the nominal-arc hint code would lift out cleanly.

## Ratings
- Idiom and structure: 4. The new module is well placed; there are leftovers of the old vocabulary.
- Test quality: 3. The new rows are strong and have a reference of their own, but the dependents' rows were not run.
- Honesty of docs and comments: 3. The body is candid about what it knows. The claim about callers is wrong, and the gap in what was run is understated.

## Deviations
Reported, and fine: the dropped seat reading, the dropped wall carry, the corner reading added. Not reported: the in-band answer for discs, the changed Boolean refusal, the untested dependents.

## Ran
Both trees: the scene fuzz, 41 scenes by hand, and the nine rows. Head: 587 `sweep` rows that touch the census, at 1e-9; 16 failed. Nine are above, six fail on main too, and one counts work globally and passes alone. Scenes with 18 planted faults, at 1e-6.

## Not checked
The rest of `sweep`; `viewer`, `pncad`, `pncad-py`, the demos; `topo`'s own rows and your reference surveys; boxes and symbols; ellipses.

I am available to re-read the fixes.

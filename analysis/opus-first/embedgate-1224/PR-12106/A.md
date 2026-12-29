

**Verdict: APPROVE-WITH-FIXES.** I found no merge-made way for a crossing body to finish. Finding 1 is a red test and should be fixed before merging.

Runs are on the frozen head. My topo rows covered three poses, two of them off the axes, at 1e-9, 1e-6 and 1.37e-12 unless a line says otherwise.

## Findings

**1. MAJOR (gate red, not a kernel fault): a new row fails at ε = 1e-6.** `crates/topo/src/injective/presentation_rows/second_axis_rows.rs:225`. Sure, run twice.
- `a_curve_read_over_its_other_axis_hides_no_crossing` panics with "1.5 ε: the inner circle is in the disc's cell".
- Its cell is fixed at 1e-4 m, while the torus's inner circle moves as √ε.
- It is the PR's only must-refuse row for `across_the_columns`.
- It came after `1b13fb3827d`, so the body's three-ε result does not cover it. "The rows changed since then were run and pass" is false at 1e-6.
- `ci.yml:621-633` runs touched topo files at 1e-6.

**2. MINOR: half of a cavity row can no longer fail, and the body does not list it.** `crates/sweep/tests/shell_cavity_embedded.rs:527-539`. Sure: code read, premise run.
- Main's row pinned the first reading after the common prefix as the session box's reach. The new one asks only that some `Reach` verdict exists.
- The helper `shell` (`:50`) finishes the operand inside the bracket, and a finish alone logs that reading (3 on a drum, run).
- So "red where a refusal leaves none" is untrue.
- The body's **gain**, "a shell's refused cavity leaves the same record at both scalars", is asserted by no row: the two refused records are never compared.

**3. MINOR: `settles_the_piece_it_met_on` can drop a verified meeting for "could not be read".** `crates/topo/src/boolean/ops.rs:1314-1344`, `boolean/mod.rs:8203-8216`, `census.rs:11042`. Likely, by inspection.
- It never makes a body: every path from its match ends in `Err`.
- Where the operand's census is only unread, the returned `JoinedTouchUnsettled` carries the census's finding. The finish's own finding, with its witness point, is lost.
- The user reads "whether they touch could not be read", though the finish found two faces meeting.
- For ∪, a decided overlap is still named first by `fuses_no_overlap`. For ∖ and ∩ nothing is.
- The new row tests only `pieces_meet`, not which refusal comes out.

**4. MINOR (predates the PR; its row and body overstate): `straight_net`'s one sum does not bind the pair.** Sure, run.
- *The plane is sound.* It refused every overlap from 1.1 to 1.9 ε, however shared between the faces: edge off by 0.5 or −0.9 ε, control points folded back, boxes up to 0.3 ε half-width.
- *The pair is not held.* On two-point and monotone nets `departure` still certifies all of those, 0.95 + 0.95 ε included. The shared edge's graph takes a side on its edge as zero by membership.
- `cba753801f6` has the same membership test (read, not run). This is the known "each face concedes the shared cell's error" class.
- "Had no separator" is also untrue of the row's own straight fixture, which the graph parts. The plane was needed only for the folded nets and the net 0.3 ε off in height.
- The row's helper comment says it reads the plane alone; the test's doc and the body do not.

**5. MINOR: text left stale or incomplete.** Sure, by inspection.
- `injective.rs:413-425` still says faces across a banded edge may meet unread "up to `2·zero`". `read_apart` now holds one sum within ε. It also omits straight splines.
- `departure`'s roster, "the one place they are listed" (`:30103`), and the doc of `As::Over` (`:16529`) omit `across_the_columns`. `Banded`'s doc (`:27630`) omits `straight_net`.

**6. NOTE: rows dropped without a word in the body.** Sure, by inspection.
- The gate's harness that re-valued the embedding question in `revalue_corpus.rs`, with four planted rows, went at stage 5, when main's file was taken whole.
- Main's question-by-question comparison looks like a fair replacement, and the commit message says so.
- Two open tracker rows still tell the reader to use the deleted `ASKED` table: `no-corpus-document-re-values-a-margin-of-the-embedding-question` and `revalue-reads-most-of-the-embedding-question-only-to-its-first-tie`.

**7. NOTE: "straight" turns on the last bits.** Sure, run. A middle control point 4e-16 m off, in the faces' plane, gets a plane chosen from rounding that parts nothing. The graph saved my fixture. A folded net with such an error would probably have neither (unsure).

**8. NOTE: a definite wrong name on a spline wall.** Sure, run. The body's two spline-seam reds reproduce as `BoundaryMeetsItself` of a face with itself, at stations (0,0) and (1,0), "0 m apart". That is one point of the seam, although the message says "off every edge and vertex they share".

**Not counted:** `a_pinch_on_one_point_key_is_told_by_its_tie` is red at 1.37e-12, and equally on `cba753801f6` (run). The known reds omit it.

## The claims, in order

1. **`straight_net`:** holds as a plane; see 4 and 7.
2. **`across_the_columns`:** holds.
   - Sampled oracle at 1e-9: 4,619 second regions on a disc, a half disc and a lens; no face point dropped.
   - No second region had a vertex near, since a cell with a corner takes the other path.
   - A torus back through the disc, 1.1 to 3 ε deep, was never certified.
   - Dip, near edges and vertices are the second reading's own.
3. **Doors:** hold, by inspection.
   - `AtRestBody`'s fields are private, and only the two constructors derive a verdict.
   - `moved_by` is a third mint. It carries the verdict, and `Isometry` admits only a rigid motion or a reflection.
   - A graft's motion is proper by type, and an edited body is no longer finished.
   - A dual's graft asks everything again.
   - A shell finishes through `validate`, and new cavity faces match no operand face, so they are asked.
4. **`settles_…`:** never makes a body; see 3.
5. **One distance:** I found no reading that came from one side only and lacks the dip.
6. **Tie across two vertices:** no counterexample. The gate reads the sides before the question, and a refused solid is never asked. The `an_edge_in_a_face_at_…` rows pass at three ε.
7. **Resolutions:** no lost guard in `clearance.rs` (the walk's stop, per-pair first refusal, work bound), `validate.rs`, `finish.rs` or `census/ties.rs`. I compared both parents' lines with the head.
8. **Rows:** apart from 2 and 6, those I read say what changed.
   - The prisms row and the touch row state that the gate refuses their bodies, but do not assert it.
   - The crescent pins one of the refusals its comment calls the same.
9. **Table:** the two spline-seam losses reproduce. The gain is unpinned (2). I did not run a third loss, since the rest need `sweep`.

## Ratings

- **Idiom and structure: 4.** Both certificates reuse existing machinery (`present_curved_as`, `banded_on`, `second_readings_part`), though `injective.rs` is now 101,583 lines.
- **Test quality: 3.** The rows name what turns them red, but one is red at 1e-6 and one half cannot fail.
- **Honesty of docs and comments: 3.** Losses and unrun suites are disclosed frankly. Findings 1, 2, 4 and 5 are statements the tree contradicts.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8.

- **Most important, Q3 (sure):** finding 2 is a class. A record assertion of the form "some verdict has predicate P", in a bracket that also holds the operand's finish, is satisfied by the finish. I would look at other `any(|v| v.predicate == …)` rows.
- **Q4/Q5 (sure):** the hand-kept separator lists in finding 5 went stale in the commit that added a separator.
- **Q1 (likely):** `across_the_line` and `across_the_columns` open with the same destructuring and key lookup, and differ in the axis and the corner.
- **Q2 (likely):** `one_epsilon` and `one_distance` are two spellings of "these sum within ε", at different sites, told apart by prose. For a cut corner that dips, `tangent_side` would count the dip twice (`:28905`), which can only refuse more.

## Not checked

- No `sweep`, `editor-core` or integration row was run; claims about them are by reading.
- I tried no body for claim 6, and no constructed body for finding 3.
- Cost figures, the census, the viewer, and `contain.rs`, `edge_in_corner.rs` and `k_stats` beyond a line comparison.

One housekeeping point: early on I stopped a stray `git grep` of mine with a pattern that did not name my directory. I believe it matched only my own process.


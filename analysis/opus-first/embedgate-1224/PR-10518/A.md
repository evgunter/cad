**Verdict: APPROVE-WITH-FIXES.** I found no body or pair that crosses and is certified. The fixes are to one test that doesn't guard what it says, and to stale doc comments.

### Findings

**1. MINOR, sure, demonstrated. The body's "rim turned past the ledge's line" rows never test the ledge against the wall.** `crates/step-import/tests/an_edge_back_within_the_band_of_a_face_it_left.rs:1027-1044`
- At 1e-9 and dips of 0.1, 0.9, 1.1, 3 and 30 ε, the refusal is `TangencyUnread` between FaceKey 1 (the ledge's plane) and FaceKey 4 (the **cone** under the block). The wall is FaceKey 13.
- The same refusals come back with the new stage off, and with the stage not asking for facts.
- So "Red if the rim's bend alone answers for the dip" is unsupported: dropping the stage's facts leaves all five refusals unchanged. The PR body's table row "refused | refused" says nothing about this change.
- `assert!(read.is_err())` takes any refusal. That includes the vertex-placement one at 1e-12, which the comment does disclose.
- What guards this direction is the unit row, and my fuzz below, which isn't in the tree.

**2. MINOR, sure, by inspection. The contracts the change overturns still state the old rule.** `crates/topo/src/injective.rs`
- `:25773`, in the page that calls itself "the one place they are listed": "a carrier parts the pair only where it signs every piece of the other face". The new stage certifies without that, and the numbered list (`:25734`) doesn't mention it.
- `:24949`, `held_to_facts`: "So every edge of `of` that leaves `v` tangent to `sep`'s surface is asked for its facts". Thirty lines on, it says one that leaves against `toward` is not.
- `:27110`, `every_piece`: "The one home of that rule … all ask through it". The new stage spells its own `iter().all`, which is vacuously true on no pieces. I believe that is unreachable, since `Vacuous` returns earlier.

**3. NOTE, sure, demonstrated. The stage costs time on tangency-rich pairs it doesn't free, and the PR body doesn't say so.**
- Over 7,554 uncertified fixture pairs in a debug build, each asked both ways: 11.4 s with the stage, 7.0 s without. A control with the stage off in both passes gave 7.6 s against 6.7 s.
- That is roughly 45% more on a population chosen to be tangent. It is not a whole-suite figure.
- Likely causes, by inspection: `off` is computed eagerly for every piece of both faces, `OnCarrier::of` is rebuilt per piece, and `parted` is asked again for pairs already read.

**4. NOTE, sure. Two of the stage's guards are redundant, and `two` has no row in the set I ran.** `injective.rs:26582-26585`
- `node` is `Some` only through `vertex_alone`, which already requires no near edges. `creased` is then true over an empty list. Forcing either guard true left all 646 `presentation_rows` tests green, as expected.
- Forcing `two` true also left all 646 green. I believe a face against its own carrier has no tangency to read, so it is harmless (likely).

**5. NOTE, sure, by inspection. Only order-two carrier readings are set aside.** A piece the carrier signs at order one still needs a plane against every piece of the partner. This loses certificates, never soundness. PR body item 2, "the pieces read off the carrier may be set aside", is broader than the code.

**6. NOTE, sure. All three new body tests join the default filter's `not (…)` list in `.config/nextest.toml`.** The ledge test, the only body that shows the feature, runs in 2.4 s. PR lanes therefore run only the two unit rows.

**7. NOTE, sure, demonstrated. The mutant table undercounts.** "The new stage without the facts" also turns `a_tangent_pair_is_parted_across_its_edge_past_the_band` red.

### The claims

1. **Holds.** `toward` is the chart's derivative across the other side, over the whole rectangle, so it encloses the way at `v`.
   - Over 20,000 random plane sectors (convex to reflex) against a cylinder there were 6,349 tangent reads and 3,964 dropped edges. None of the dropped edges lay inside the piece that dropped it.
   - By argument: within an obtuse piece, any way more than 90° from the tangent side has a sine at least that of the piece's other side. `parts` has already decided that sine past the band, so such an edge isn't in the tangent list.
   - An edge that bends back is covered, because the carrier's sign is proved over the whole rectangle.
2. **Holds.** The sign is read off the enclosure, and a sign that isn't decided leaves the edge asked. Dropping undecided edges turns the unit row red.
3. **Holds.** Every piece must be read or parted itself. A face with no tangent edge on the piece's way is not held (the `is_empty` check).
4. **Holds.** `implicit_of` answers only for analytic surfaces, so the partner's whole chart image lies on the carrier, returns and other passes included. Splines and spindles give `None`.
5. **Holds, by inspection.** Each pair rests on one reading. Adjoining pieces each concede up to ε at a point, and nothing sums them.
6. See finding 4.
7. **Ledge and wall fuzz:** 12,000 poses at each of the three ε, both orders. It varied the rim's turn, the bend's side, four radii, the ledge's tilt, reflex and convex corners, and cell size.
   - Ties were computed from the geometry, and truth from where the wall meets the ledge's plane.
   - The stage certified 213, 224 and 213 pairs at 1e-9, 1e-6 and 1e-12. None met deeper than 1.5 ε, and the order of the faces never changed the answer.
   - A separate sample of the same pose distribution had about a quarter truly crossing (3,011 of 12,000).
   - With the facts dropped the fuzz still found no crossing. So here the facts guard how far apart the faces stand, and not a crossing.
   - Whole bodies at 1e-9, with the wall `drop` under the ledge: 1e-4 and 1e-5 build. 1e-6 and 3e-7 refuse between the ledge and the small wall in `x = 0` (FaceKey 14), a pair this change doesn't free.
8. See finding 3.
9. **Rerun at 1e-9:**

| mutant | red |
|---|---|
| every end asked | both unit rows, the ledge |
| undecided dropped | the "own way" row |
| stage off | the ledge unit row, the ledge |
| stage without facts | the ledge unit row, and finding 7's |
| `toward` along the wrong side (mine) | the ledge unit row, the ledge |
| "against" inverted (mine) | four unit rows |
| stage without `parts` (mine) | one unit row |

The pit and step bodies stayed green under the first three, as the PR says.

10. Findings 1, 2, 5 and 7. `work.py lint` passes, and the closed row and the new row match the code.

**Topo's fast set at 1e-9:** 10 red, each named in the gate's census. This agrees with the PR body.

### Ratings

- **Idiom and structure: 3.** `off` (`:26587`) is a near-copy of the order-two arm inside `side_of` (`:26395`).
- **Test quality: 3.** The two unit rows are sharp. The refusal half of the ledge body guards nothing here.
- **Honesty of docs and comments: 3.** The PR body is candid about what still fails, but finding 1's claim is wrong and three contracts are stale.

## Style

- **Q1, sure, matters most.** `side_of` (`:26395`) and `off` (`:26587`) both spell "tangent, past the band, held to facts". One could change without the other. The two readings already differ in that `side_of` also takes order one and the apex reading.
- **Q2, likely.** The stage's nine-line comment carries the soundness argument that the departure page should hold.
- **Q3, sure.** Finding 1. Probably a class: other `is_err()` or `!errors.is_empty()` rows in this file don't name the pair that refuses. The pit and step tests assert the same way, though their comments do say what refuses them.
- **Q4, sure.** Finding 2, found by searching for "every piece" and "every edge of".
- **Q5, sure.** `every_piece`'s "one home".
- **Q6, sure.** The curve that is still asked for both ends has a P1 row. The cost has neither a row nor a mention.
- **Q7, likely.** `held_to_facts` takes `(side, toward)` as a loose tuple, and eight test calls pass `None`. Passing the `Tangent` would keep the two together. The guard repeats `two && creased`, which `carried` already names.
- **Q8, unsure.** `first_order` grows by one more reading, with its order explained in place each time.

### Not checked

- `sweep`'s and `step-import`'s fast sets, the fourteen tests and the three boss tests.
- Topo's fast set at 1e-6 and 1e-12.
- My whole-body variants at 1e-6 (the run hit its time limit). At 1e-12 I ran only an earlier set of drops and tilts, which showed no wrong build.
- The pit and step bodies under the stage-without-facts mutant.
- Pairs of two curved faces at one vertex, and a vertex a face passes more than once, by running: inspection only.

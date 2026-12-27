# PR 11877: the two reviews at c0d6db2a8b9, and what is done with them

Report A and report B stand below, whole. Their probes: `review/true-arcs-a` at 5697f7e7b13 (`probe/review/11877-a/`, rows in `tests/pinch_rows.rs`) and `review/true-arcs-b` at 68431652e4a (`review-probes/true-arcs-b/`).

# Decisions of the orchestrator

**One MAJOR, by both reports' facts** (A's MAJOR 1; B's MINOR 4 and its note on a horn).

1. **The horn.** TAKEN, MAJOR. `Pinched::of` answers `FullTurn` for every two edges along one ray, and the design's decision (item 2) orders them: two edges tangent at the point by their bends, two on one segment by the line's wedge reading. Build that, with the reader that `meet_rows` uses (`second_order::cusp`); a bend left open stays open. Then:
   - after it, `Twice` and `Tied` at a solid at rest are a defect, and are loud (an invariant's error, no silent `continue`);
   - the names' row closes with `a_union_beside_a_horn_keeps_its_names` green at three ε. If a horn's reading is larger than about 80 lines, stop and write: then the row stays open and the module says so.
2. **A ray in band** (A 4, B 4). TAKEN. The face keeps its refusal, and it comes up where a pair asks the face (a crossing, an overlap, a run between), at `f64` too: `f64` must not go on with the corners. A face that no pair asks stays silent. Count both ways: a right answer of main lost here = stop and write.
3. **The odd count** (A 3, B 2, and mine). TAKEN. The limit is read and not inferred: the lone record is of the face that holds an arc between two vertices, and the record at the run's other end stands at the other vertex. Without both, it is the broken invariant again. B's count says that 193 of 257 come this way, so the count after the cure is part of the answer. Which solid's face the refusal names follows from the record. B's point that a later pair's refusal in band is not reached: ARGUED DOWN, as long as the limit's own readings are decided.
4. **Rows that a mutant passes** (A 2, B 1). TAKEN: A's `cone 24`, `cone 187`, `pair 16`, `pair 7`, and B's `touching(6, 3) ∪ touching(7, 2)`, each seen red under its mutant. `pinch.rs` also gets rows of its own for `read_point`, `crossing`, `overlap` and `runs_inside`: three passes, a slit's tip on another corner, a hole's corner on the outer loop, an arc over half a turn. Neither report reached those four through `read_point`.
5. **`Overlap::inside`** (B 6, A under claim 4, and mine). TAKEN. A direction inside an arc of any width, by one function in `link::arc`, used by `fate::inside` too if it is the same question. The bound that it leans on goes with step 3.
6. **A first-order filter behind a second-order reader** (B 5, A's first style point). TAKEN: write the two poses first (a kept edge that leaves along a bound and bends into the face; a crescent between tied bounds), each at a face that touches itself. If one loses a record, the tie is read by the same bend as in 1. If neither can be built, a line in step 3's row with why.
7. **A cone's apex on such a face** (B 7). TAKEN: one pose, records counted. Wrong or not reached: a *Not yet* in the module and a line in step 3's row.
8. **`fate::place` ends in an invariant's error** (B 3; main has it). TAKEN as evidence, with the least document, in the row of step 3, which takes `place` away. The body names it.
9. **A box that closes where a member refuses or differs** (A 5; main has it). TAKEN as a tracker row, P1 M, in work/boxfinish: `b`'s corner moved along y by ±3e-10 and ±2.5e-9 (`LineMaterialUnread`; `LinkRead::Wedge`). It is asked first whether the unit on `boxfinish/a-boxed-wedge-keeps-its-plane` cures the wedge's half. The turned edge (`EntersRead::Enters`) goes as evidence into the parked main-red row. The body says both, and that two operations now build there which main refused.
10. **158 `NonManifoldResult` that are built now and refused at rest** (A 6). TAKEN: said in the body, with the count, and in the row of causes not traced.
11. **To trace and answer in a line each**: A's two documents with 6 crossings against 4; B's question whether `claims` can filter a pass's contact out of `joined` (`mod.rs`, before `PairStars::of`).
12. **An overlap in two parts** (B's note on claim 4). ARGUED DOWN for now, as A shows: it needs a sector over half a turn, and none is made before step 3. A line in step 3's row.

**Style.** TAKEN: the comment in `Pinched::of`; the module's header (what does not read; the claim that no order of operands or keys matters, made true or taken back); `SharedVertexCrossings`' "no known pose" and `NonManifoldResult`'s "permanent"; the closure written twice; `ArcInBand::refusal` (it names the partner's edge, and calls a decided tie a reading in band); the box row that moves only a wall which touches nothing (a pose that moves the reading at the point, whole records against three members, beside it); a sentence at the `Frontier` that is moot. **The sweep of readers of a corner's span** (`fate::place`, `within`, `runs_into`, `sector_overlap` in `insert`, `reduce`, `edge_join`, `nary`, `solid_pairs`; `vtxfac`'s `FateEdge`s; `is_substituted`): one line for each, right at such a face or not, as a table in step 2b's or step 3's row. A record made and then filtered, and the two readers of one ray: step 3's row, named at the `&&`. The rest is the author's, a line for each that stays.

**The instrument**: the two counts that the closed row rests on (3,782 and 194 documents) name the branch and commit that can take them again.

**After the fix pass**: whole counts again on the 194 and the 3,588, both directions; the new rows at three ε with their times alone; `topo`, `sweep` and `editor-core` fast hosted at three ε; main merged. Then the orchestrator's read, and report A's author runs its probes on the delta.

---

# Report A


**Verdict: APPROVE-WITH-FIXES.** The arcs are right wherever they read, no crossing is made twice or lost, and I found no wrong volume and nothing that main answered and head does not. The fix needed is MAJOR 1: read the horn, or say at the site that it is not read and keep the names' row open.

Probes and rows: branch `review/true-arcs-a` (5697f7e7b13), `probe/review/11877-a/` (README there). They need `topo::boolean::probe`, on the same branch. I saw nothing of the other reviewer's lane.

**Correction to my early message.** The horn draw *built* 134 documents, not 429. 64 of them reach `Twice`, 11 unions lose their names, and all 11 are among the 64.

## MAJOR

**1. A valid solid reaches `ArcsUnread::Twice` in silence, and its union loses its names.** DEMONSTRATED, sure (claim 2).
- `Pinched::of` (`boolean/pinch.rs`) answers `Tie::FullTurn` for every two edges along one ray. Where two edges of the face are tangent at the point and bend apart, the face is a horn between them. The horn's edge back is passed over, two arcs end at one edge, and `arcs` refuses `Twice`.
- `read_point` drops that error (`let Ok(Some(pinched)) = read else { continue }`) and the corners stand as before. Nothing is logged: it is no reading in band.
- Every horn reading refused so (138 of 138 in the first 220 documents). In each, the corners differ from the face as sampled by its loops.
- Head answers as main in all 134. `b ∪ a`, `a ∩ b` and `a − b` often refuse on loose ends. So it is no regression.
- What it breaks: the body says that no drawn document reached this case, and the P1 names' row closes on a live defect. `[loud-failure]` rules out a fallback that answers where a method declined. `meet_rows` already orders this very tie with `second_order::cusp`, so the reading exists and the Boolean does not use it.
- Red row: `a_union_beside_a_horn_keeps_its_names`.

## MINOR

**2. Three mutants pass all four of the PR's `sweep` rows.** DEMONSTRATED, sure (claim 9). No unit row reaches `pinch.rs` either. Each now has a row in `tests/pinch_rows.rs`:

| Mutant | Kills in the PR's rows | Caught by |
|---|---|---|
| `crossing`: `On::Out` kept at either vertex (the "not twice" rule) | none | cone 24, five operations |
| `Overlap::inside` never used | none | cone 187 `b−a`, pair 16 `b∩a` |
| `overlap_read`: an opposed face's arc not turned round | none | pair 7 `b−a` (panics), pair 16 |
| `crossing`: `On::Off` kept | 3 of 4 | - |
| `overlap` always `AsRead` | 3 of 4 | - |
| `read_point` reads nothing | 3 of 4 | - |
| `runs_inside` always true | 1 of 4 | - |
| the `RunBetweenVertices` refusal lifted | 1 of 4 | - |

**3. An odd count is called a run between two vertices without looking for one.** BY-INSPECTION, likely (claim 5). The fallback in `boolean_reduce_declared_strategy` asks only that the count is odd and that either operand has *some* arc between two vertices at the pair.
- An odd count from another defect at such a vertex would be reported as a limit, where it was a broken invariant.
- `Operand::A` is asked first. Where both solids touch themselves, the refusal may name `a`'s face for a run across `b`'s, and its recourse with it.
- I found no odd count that was false: see claim 3.

**4. An in-band refusal of the arcs builds on at plain f64.** BY-INSPECTION, likely (claim 2). The escalation on the log stops a box. An f64 build does not read the log, and goes on with the corners that this PR shows to be wrong. Not reached in my draws.

## NOTE

**5. A box closes where a member says otherwise. It is main's, and not this PR's.** DEMONSTRATED on both, sure (claim 6). By the brief's rule it would be a MAJOR if the PR caused it.
- *`b`'s corner moves along y by ±3e-10 or ±2.5e-9* (ε 1e-9): the box builds and closes, and its member at the low end refuses `LineMaterialUnread` in some operations. In the others, and moved along z or both at ±3e-10, the records part at a `LinkRead::Wedge` choice. Main has the same count of partings. On head it matters more: `b ∪ a` and `a ∩ b` now build there, where main refused. I did not trace it, and found no row for it.
- *`b`'s edge turned by 0.04 ± 0.001*: the box reads `EntersRead::Enters` Positive where every member reads Zero. Same predicate as `main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not` (parked).

**6. Some refusals change name.** DEMONSTRATED, sure. 158 `NonManifoldResult` of my `twice` draw are now built and refused at rest (`ResultInvalid`).

## Claim by claim

1. **Holds where the arcs read.** The oracle asks 720 directions about the point of the face's loops, even-odd. It agreed at every reading on plane faces with straight and curved edges that are not tangent: over 3,800, two passes at two vertices, or two at one. *Not reached*: a face with three passes (my `three` and `thrice` draws gave two), a slit's tip on a corner, a hole's corner on the outer loop. Curved faces were reached only with both passes at one vertex, where the arcs are not used.
2. **False**: MAJOR 1. `Tied`, and a vertex whose star did not read, never came up.
3. **Holds.** With the refusal lifted, I compared the crossings kept over all pairs at the point with those of the two solids, sampled from their pieces. 2,184 of 2,184 operations agree, in both orders. With both solids touching themselves, 3,192 of 3,210 agree. The other 18 are three documents with 6 crossings against 4. I traced one (spin 12): the two extra are the two coincident edges of `b`'s pinch line crossing `a`'s face, one at each vertex, which my count leaves out. The other two show the same numbers and were not traced.
4. **Holds.** An overlap in two parts would need a sector over half a turn, and the star cuts those. That also keeps `inside`'s sum off zero. It is written at `fate::inside`, and not at `Overlap::inside`, which decides nothing before it divides. I found no pair of fates that contradict and that main did not have.
5. **Holds as far as drawn.** With the refusal lifted, nothing built. Almost all became broken invariants, and the rest other limits.
6. NOTE 5. Otherwise boxes and members agree: the touching face's other edge turned (12 boxes, all closed), two far lengths at once, the far wall through the plane. Two poses (6 and 8 in `boxes.rs`) did not finish or were not run.
7. **Holds.** Main against head: 387 documents with arcs and round walls (cylinder, cone, sphere, torus), identical. About 3,280 with plane faces: no `ok` became anything else, and no wrong volume. Not drawn: lofted walls.
8. **Holds.** `ends_by`, ported, against angles: 14,400 arcs, none wrong, horns and whole turns included.
9. MINOR 2.
10. **Holds.** Merged on main at 12d25eaf54d: `link::` 250 pass, `boolean::sectors` with `recl` 125, `vtxfac` with `boolean::tests` 86. The PR's four `sweep` rows pass. `sweep` and `editor-core` check with their tests.

## Style

Q1, Q2, Q3, Q4, Q5, Q7 and Q8 exercised. Q6: only the filed rows read.

- **Q1, matters most, sure.** Two readers now say where a ray stands on a face's corner: `within`, `runs_into` and `sector_overlap` with the sector passes' levers and bends, and `place_in` and `common` with the link's. `recl_sectors` asks both of one ray, joined by `&&`. They can part in the band, and only the first reads one order down, so an edge that bends into the face off a bound is `true` to `runs_into` and `On::Out`, so `false`, to `runs_inside`.
- **Q4, sure.** `BooleanError::SharedVertexCrossings` says "No known pose reaches it". Main reaches it 351 times in 500 documents of `cone`, and head 102 times in `twice`.
- **Q4, likely.** `BooleanError::NonManifoldResult` calls itself permanent at any tolerance. Head builds 105 operations, right by volume, that main refused so. Its argument rests on corners read one vertex at a time.
- **Q4, unsure.** `vtxfac`'s `FateEdge`s and `is_substituted` were named in the closed row as resting on the same argument. The first goes with `cone_classes`; I did not see the second mentioned.
- **Q7, likely.** A record is made from the corners and then filtered at four sites (crossing, coincidence, kept edge, corner). Every later reader has to remember to ask.
- **Q7, likely.** `Holds::Between`, then `PairRecord::between`, then an odd count: one fact carried three ways, the last a guess (MINOR 3).
- **Q2, sure.** The comment in `Pinched::of` argues that a face holding nothing between the two edges is refused by `arcs`. That is the horn, and the refusal it relies on is the one that `read_point` drops.
- **Q5, likely.** `pinch.rs`'s header lists the run between vertices as its only *Not yet*. The horn, and arcs that do not read, are not there.
- **Q8, unsure.** The closure that turns an `ArcInBand` into a refusal is written twice, in `pair_search` and `recl_sectors`.
- **Q3, sure.** `a_box_of_poses_records_what_its_members_do` moves only a wall that touches nothing, so it cannot see a reading at the point part from its members.

## Run, and only read

*Run*: all of the above at the default ε. *Only read*: MINORs 3 and 4, `link/README.md`, the tracker rows. *Not run*: the other two ε, whole suites, `pncad-py`, the author's 3,782 documents.

# Report B


**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No wrong volume, no lost build, no box that closes against a member. The fixes are a surviving mutant on the PR's central claim, an invariant failure left at the PR's own site with no row, and four things the body does not say. I saw nothing of the other lane.

## What I measured

- **Drawn documents, all six operations** (`probe/tests/hunt.rs`): 1,074 documents, 6,444 operations. Every built volume was held to an oracle outside the kernel (exact strips where all prisms are along x, 400,000 samples otherwise). **No wrong volume, none unnamed.**
- **Head against merge base 65f6af31f0d**, per document: no operation that built on the base fails on the head. 25 that built unnamed now build named. 600 documents whose face passes the point twice *at one vertex* answer the same to 12 digits.
- **Boxes of poses** (`probe/tests/poses.rs`): 10 poses of my own, 76 boxes, members at corners, middle and three random. 800 closed operation-members, **0 contradictions**. Two boxes close on `RunBetweenVertices` and their members agree. Boxes that hold the touching pose stay open, except the author's far wall.
- **Arcs oracle** (`probe/tests/arcs_oracle.rs`, `read-point-dump.patch`): 3,636 operations, 1,028 faces read by arcs and 972 two-pass faces read by corners, each held to its loops at 720 directions. **0 wrong.** Run on head merged with main c6438114eef, not on the frozen head.
- **Mutants** (`mutants.sh`, the PR's four sweep rows): 5 of 6 red.
- **Today's main**: merged (183 commits, `.config/nextest.toml` both sides); `cargo check --tests -p topo -p sweep -p editor-core` clean; the PR's four rows pass there.
- **On the head**: the PR's four rows pass (5.5 s); `link::`, `boolean::sectors`, `boolean::recl`, `boolean::vtxfac` give 424 passed, the body's count.

## MINOR

1. **A crossing minted at both vertices goes unnoticed by every row.** DEMONSTRATED, sure. `pinch.rs:375`, `On::Inside => return Ok(Holds::Between(ends))` changed to `On::Inside => true`: all four rows pass. `pinch.rs` has no unit rows, so nothing else holds it. Under that mutant my hunt changes in 10 of 257 `RunBetweenVertices` operations (to `ClassificationInvariant` and `NonManifoldResult`), all where *both* solids touch themselves at the point. So the body's "a ray inside any other arc is made at neither, and refuses" is reached only there, and no row is such a document. Least: `a` = `touching(6, 3)`, `b` = `touching(7, 2)`, `a ∪ b`.

2. **Three quarters of the new limit is inferred from parity, not read.** DEMONSTRATED (the count), likely (the risk). With `mod.rs:9582` `.filter(|_| odd)` off, 193 of 257 `RunBetweenVertices` become `ClassificationInvariant`. The fallback (`mod.rs:9578-9590`) fires on an odd count and *any* face at either vertex with an arc between two vertices (`Pinches::between`, `pinch.rs:326`). It never asks whether the lone record is of that face. A defect that leaves an odd count beside such a face is now a `Limit` whose recourse is "move one operand". I found no such odd count; I did not find a reason there cannot be one. It also returns inside the loop over pairs, so a later pair's refusal in band is not reached.

3. **A kernel-invariant failure is still reached at the PR's site, with no row.** DEMONSTRATED, sure. `ClassificationInvariant { "a fate cut's end lies in several corners of the dropped face" }`, standing `Aborts`: 8 of 150 drawn `b` on the least document, in `b ∩ a` (6) and `b − a` (2). Least: `b` = prism x 2..4 over (5,3), (3,2), (6,2) in quarters, `b ∩ a`; its other operations say `RunBetweenVertices`. `fate::place` (`fate.rs:869-908`) still places a cut's end by the dropped face's corners, and both corners hold the direction. Three more with a third tip at the point: "the walk order and the corner's geometry disagree on which strut holds a nested strut", `b ∪ a`. **Main has all of these too** (`ClassificationInvariant` in the same operations). The body's "what still refuses" and the not-traced row name no invariant.

4. **`read_point` passes over every failure silently.** BY-INSPECTION, likely. `pinch.rs:265`, `let Ok(Some(pinched)) = read else { continue }`.
   - *In band*: the escalation stops a certificate. At `f64` the Boolean goes on with the corner reading, the one this PR calls wrong, and may build.
   - *`Twice`, `Tied`*: decided readings, so nothing is on the log and box and members agree.
   - A valid solid reaches `Twice`: a horn at one vertex and a corner at another. The tie is always `FullTurn` (`pinch.rs:180`), so the horn's arc runs on to the other pass's edge back, which then ends two arcs. The outcome is main's, so no regression.
   - Reached by a defect it is silent, against `[loud-failure]`.
   - A star that faulted is loud: every vertex of the point is in a pair, and `PairStars::sectors` hands the fault on. A pass can also be missing where `claims` filters its vertex's contact out of `joined` (`mod.rs:9451-9456`); I did not trace that. unsure.
   - My hunt reached none of these (`unread {}` in 3,636 operations).

5. **First-order filters sit after second-order readers.** BY-INSPECTION, likely. All need a curved edge at such a face; I drew none.
   - `runs_into` (`sectors.rs:3202`) lets a kept edge along a bound enter the face by its bend. `runs_inside` (`pinch.rs:415`) then asks `On::Inside` at first order, so that fate edge is dropped (`recl.rs:394-399`).
   - `sector_overlap` reads a `crescent` between tied bounds. `common_from` answers `Off` for a start along another's edge back (`arc.rs:582`), so `Overlap::None` drops the record (`sectors.rs:4572-4583`).
   - `pair_codes` reads a curved bound by its edge; `line_on` by its tangent.

6. **`Overlap::inside` is right only under half a turn, and what bounds it is not written.** BY-INSPECTION, sure. `pinch.rs:63-66` normalises the sum of the two end rays: outside the part past half a turn, the zero vector at half. The bound is that both operands' own sectors are in every list (`pinch.rs:303`) and a `BoolSector` is a divided piece. That is a kernel-drawn divider, which the decision's step 3 removes. Neither `inside` nor `overlap` says so.

7. **A pinched plane face against a cone's apex is not held to its arcs.** BY-INSPECTION, likely. `ray` is `None` where either sector is a fan (`sectors.rs:4620-4629`), so `crossing` is never asked. The module says only that a face *at* an apex is not read.

## NOTE

- **Claim 1, what I did not reach.** Every face read by arcs had two passes and arcs of 18°, 27° or 90°. Two vertices at one point came only where the reduction splits an edge that runs through the point; a tip on a tip becomes one vertex, read by corners (which also agreed, up to 234°). So three passes, a slit's tip, a hole's corner, an arc of half a turn or more, and curved edges were **not exercised through `read_point`**. Sure.
- **A horn.** By inspection it gives main's answer in both shapes I traced (a horn beside a corner: `Twice`, unread; two tangent circles: every arc its own corner, `None`). The decision's item 2 orders a cusp by its bends and two edges on one segment by the line's wedge reading. Neither is built, said in the body, or on a row.
- **Claim 3.** Not falsified by outcome: volumes, both orders, both solids touching (8 second solids), a third tip. I could not count records against the link's crossings from outside. `On::Ends` with ends at two vertices (`pinch.rs:378`) keeps a crossing at both; by reading that is one edge at each, not a double. unsure.
- **Claim 4.** Two parts: `common` gives the first, and `pair_search` only asks none-or-some, so that is sound. In `recl` one `FateCorner` is written for the pair, with a direction in the first part; where the kept face is later divided between the parts, the second gets none. Not demonstrated; unsure. I did not show that the two pairs' fates agree.
- **Claim 7.** No fixture for a cylinder, cone, sphere or torus face that passes a point twice was within reach. Not drawn.
- **Claim 8.** Read entry by entry against `m × n` and the sweep's sign; I found no wrong entry. The author's `two_arcs_meet_as_their_angles_say` passes. I did not write a second oracle or a table mutant.
- **Claim 2 over a box**: nothing found.
- `along-z`, `along-y` (both solids touching, planes square): `VertexReadTwice`, `Limit`, in all six; main too.
- My in-crate row (`in-crate/pinch_review_rows.rs`) is a dead end, kept for the reason: an operand at rest has one vertex at the point.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The three that matter most are marked.

- **(most) Q3, `pinch.rs` whole.** No unit row for `crossing`, `overlap`, `runs_inside`, `between` or `read_point`. They are held only by four sweep rows, one of which moves a wall that touches nothing. MINOR 1 is the consequence. sure.
- **(most) Q4, readers of a corner's span not swept.** The *Not yet* names `cone_classes` and `rest::crosses`. `fate::place` is a third (MINOR 3). `within`/`runs_into`/`sector_overlap` are also called from `insert.rs` (2), `reduce.rs` (3), `edge_join.rs`, `nary.rs`, `solid_pairs.rs`; I did not read whether each is right at such a face. likely for `fate`, unsure for the rest.
- **(most) Q7, a record made and then filtered.** `pair_search` reads codes and `cut_ray` off the corner's piece, then `crossing` asks the arcs whether to keep it (`sectors.rs:4608-4651`). `recl` asks `pinches.overlap` a second time for the same pair (`recl.rs:419-426`). Two mechanisms name one refusal (`r.between` and the parity fallback), and the second hides a fault in the first. sure.
- **Q1, a second place for where a ray stands on a corner.** `place_in`/`common` (first order, `Dir`) beside `within`/`within_curve`/`runs_into`/`bounds_overlap` (curve signs, bends, declarations). `runs_into && runs_inside` is the two disagreeing by construction. sure.
- **Q1, data copy.** The `in_band` closure is written twice, word for word: `sectors.rs:4540-4543`, `recl.rs:174-177`. sure.
- **Q6, the tie.** `|_, _| Ok(Tie::FullTurn)` (`pinch.rs:176-180`) departs from the decision's item 2 with a three-line comment and no row. likely.
- **Q6, the measurement.** 3,782 documents, 194, the table: the instrument is not in the tree and nothing re-takes the numbers. The closed row's "Done when" rests on it. likely.
- **Q5.** The module doc says "None of this looks at which operand is first, or at the order of the keys". `between.get_or_insert` takes A's first (`sectors.rs:4644`); `Pinches::between` takes the first face in key order (`pinch.rs:331-340`); the normal and the point are the first pass's in key order (`pinch.rs:254`, `:315`). These name and place within the band; none decides. unsure whether that matters under `[intrinsic.contingent]`.
- **Q2/Q5, `ArcInBand::refusal`** (`pinch.rs:120-137`) reports the *partner's* sector half-edge as the edge in band of the face. What was in band is an end of the face's own arc, or its rays against each other. It also turns `Unsettled::Zero` and `Contradicted`, which are decided, into a band refusal (`pinch.rs:367-371`). likely.
- **Q7.** `overlap`'s error arm rebuilds which face and vertices to blame with an `unreachable!` (`pinch.rs:441-460`). `Pinches` is a map keyed by vertex that holds one shared value per face. `std::sync::Arc<Pinched>` beside `link::arc::Arc` in one file. unsure.
- **Q7.** `plain_reading` (`link.rs:1293`) exists so that one caller outside `link` can call `arcs`: the reader's home and its user are in different modules. unsure.
- **Q8.** `sectors.rs:4579`: a `Frontier` coincidence is `AsRead`. It refuses in `recl` anyway, so it is moot, and nothing says so. sure.

## Ran and read

**Ran**: everything under "What I measured"; `scripts/work.py lint` (ok).
**Only read**: `PairStars::of`, `pair_search`, `sector_overlap`, `runs_into`, `recl_sectors`' fates, the loop over pairs, `pinch.rs` and `arc.rs` whole, `meet_rows.rs` in part, the body (no comments on the PR), `[one-way.places]`, `[intrinsic.contingent]`, E6, E12 in part, the link README's new sections, the decision, the four tracker rows.
**Not run**: the other two ε; `topo`'s whole suite; `sweep`'s `all`; `pncad-py`; curved bodies.

Probes, logs and the patch: `review-probes/true-arcs-b/` on `review/true-arcs-b`.

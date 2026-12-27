# Review of PR 11877 at c0d6db2a8b9

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No wrong volume, no lost build, no box that closes against a member. The fixes are a surviving mutant on the PR's central claim, an invariant failure left at the PR's own site with no row, and four things the body does not say.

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


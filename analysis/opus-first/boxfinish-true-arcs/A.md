# Review of PR 11877 at c0d6db2a8b9

**Verdict: APPROVE-WITH-FIXES.** The arcs are right wherever they read, no crossing is made twice or lost, and I found no wrong volume and nothing that main answered and head does not. The fix needed is MAJOR 1: read the horn, or say at the site that it is not read and keep the names' row open.

Probes and rows are kept on a branch of the reviewer's own; they need `topo::boolean::probe`.

The horn draw built 134 documents. 64 of them reach `Twice`, 11 unions lose their names, and all 11 are among the 64.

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

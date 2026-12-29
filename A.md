# Review of PR 11130 at 5a97b30c60

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR. `boolean_by_solid` silently loses touches between the two operands, for `∪` and for `∩`. The geometry held everywhere I looked: no volume, shell count or solid count was wrong. The fault is confined to which pairs of cells the gate reads.

## Findings

### MAJOR 1. A touch between a solid of A and a solid of B is lost in silence where both cells were kept whole
**Where:** `by_solid.rs`, `Runs::assembled` (`carried.extend`, line 423), with `MadeCells::of_runs` and `MadeCells::reads` in `made.rs`. **DEMONSTRATED**, confidence: sure.

`assembled` puts the kept cells of both operands into one `carried` set. The gate skips any pair in which both cells are carried. The reason given at `made.rs:66` is "What two carried cells do to each other, the operand's cells already did". That holds within one operand. It is false for a cell of A against a cell of B: that meeting is this operation's to decide, and no operand holds it.

| Scene (hand-written rows on my branch) | Records from the door | Records due | `rows` / `unread` |
|---|---|---|---|
| `∪`: `a` is [0,2]³ and a bar overlapping it, `t` = [2,3]×[2,3]×[0.5,1.5] touches the cube along an edge and joins nothing | 0 | 3 | 0 / 0 |
| `∪`: `t` joins one of two overlapping pieces and touches the other along an edge | 0 | 3 | 0 / 0 |
| `∩`: p=[-2,0]×[0,1]², q=[-1,3]×[-1,2]², s=[-3,1]×[-1,2]², t=[0,2]×[0,1]²; p∩s rests on q∩t over a whole face | 0 | 1 | 0 / 0 |

- **"Due"** is the `⊔` of the runs' own bodies, whose census decides every touch afresh.
- **It is a regression between doors.** In the first scene the pair Boolean over the same operands builds and records all 3.
- **The kernel itself objects.** Asked of every pair (`census_at_rest`), it reports the vertex-on-edge and edge-overlap contacts of the first scene as unrecorded.
- **It breaks the next operation.** A plate united across the lost touch builds after the pair Boolean (solids of 4 and 9.39). After this door it refuses `ResultInvalid { UnrecordedContact { EdgeEdgeOverlap .. } }`, although the input is sound.
- **At `Interval`** the first scene also gives 0 records and 0 unread.
- **Random lattice bricks reach it.** In two seeds, 5 of the roughly 90 unions that built had lost touches. No cut lost one, and no drawn meet did; the `∩` case is by hand.

It breaks claims 1, 3 and 4, `[topology.records]` ("Touching is always recorded"), and the README's "A touch there is the operation's own record". The author's rows cannot see it: the drawn unions skip flush bricks, and no drawn row checks that a record is present.

### MINOR 2. The drawn rows do not test records, citations, `from` or `unread`, and most planted faults survive
**Where:** `crates/topo/tests/a_boolean_of_overlapping_solids.rs`. **DEMONSTRATED**, sure.

I put in 13 faults one at a time and ran that whole module (33 rows). I did not run the `sweep`, `editor-core` or `topo` library rows against them. Two went red: the slit cure removed, and the cut's tool taken as kept material. Eleven survived:

- records of operand **B** between two runs never carried;
- the offset of `Decided` numbers dropped, so that records of later runs cite another run's rows (`cites_what_it_holds` checks only that the number is in range);
- `from` empty for operand B;
- `unread` always emptied;
- a `CarryRefused` from `carry_between` swallowed;
- a union's undecided pair fused in silence (`Side::overlap`);
- records within a standing run dropped;
- only one landing kept for each record;
- the minted edges left out of `fates`;
- the minted vertices left out of `fates`;
- the `shell(wall) == shell(face)` arm of `of_one_material` removed.

The two about minted cells may be nearly equivalent, since the gate can decide those touches afresh; then only the citation changes. Several survivors are the subject of a claim in the PR body, so these are gaps in what the rows were meant to show.

### MINOR 3. In flush draws, a refusal by solid may be anything
**Where:** the same file, line 2236: `Err(e) => assert!(!general, ..)`. **BY-INSPECTION**, sure.

The pair Boolean's flush refusals are held to `FLUSH_REFUSALS`. The new door's are held to nothing, so a `JoinDesync` or `ClassificationInvariant` from it passes. This is a wider hole than `HeldPierceUnbuilt`. Adding that kind hides nothing in general position, where only `Pieces` is let through, and it is a real flush refusal. Letting `Join` through for cuts has a tracker row.

### MINOR 4. `from` is empty in more cases than the README and the PR body say
**DEMONSTRATED**, sure.

Both name only a meet. It also happens for:
- **a union:** `t` inside a piece gives `from[1] = {}`;
- **a cut:** a hollow tool that leaves only what is in its cavity gives `from[0] = {}`, so the piece names no target solid. In a run of two targets, `runs[..].solids` cannot say which target it came from either.

The next unit keys its pieces by exactly this.

### MINOR 5. The cost of many mutually overlapping pieces is steep, and the body does not say so
**DEMONSTRATED**, debug build on a loaded machine, so only the ratios count. Confidence: likely.

| Pieces, all overlapping | cut by a bar | cut by a small tool |
|---|---|---|
| 8 | 5.2 s | 6.4 s |
| 16 | 47 s | 56 s |

- Doubling the pieces costs about nine times as much. The `⊔` of the 16 pieces alone takes 8.8 s.
- Where each piece overlaps only the next, 8 to 16 pieces is about 3 to 4 times (2.4 s to 7.9 s with the bar).
- Where nothing overlaps, the door costs about what the pair does: 15.9 s against 14.7 s for 16 pieces and a bar, but 2.1 s against 1.1 s with a small tool.
- I did not get 50 overlapping pieces measured. 50 pieces apart, cut by a bar, took 92 s; I stopped the run before its pair Boolean finished.

### NOTES
- **6.** `of_one_material` reads only the wall at `he_plus`. On an edge between a wall of A and a wall of B, the answer depends on which half-edge is the plus one. I found no scene where it matters. BY-INSPECTION, unsure.
- **7.** The door takes bare bodies in one frame. The editor's distribution hands its operands over as `topo::Placed`, so the next unit must place them first or the door needs a placed form. BY-INSPECTION, sure.
- **8.** One seat can become nine records, when a cut mints edges in one side of it and `landings` puts a record on each edge and vertex. The one-run Boolean also records minted edges beside the seat, so this is the existing carry's habit and not this unit's. It does strain "on record exactly once". DEMONSTRATED, sure.
- **9.** `t` wholly inside both of two overlapping pieces: this door refuses `SolidsOverlap`. The pair door refused `Pieces(Overlapping)` on my scene, while `[topo.one-run]` says that the assembly "comes back as it was". That sentence did not hold there. DEMONSTRATED for one scene; I did not check whether it predates this PR.

## Claims
1. **Falsified** for records (MAJOR 1). Volumes, shells and counts **held**: 450 scenes in general position for each of `−`, `∩` and `∪`, about 156 lattice scenes, and 80 scenes of triangular prisms checked against the pair Boolean run on each piece alone. No result was wrong, and none was built that should refuse.
2. **Held.** No overlap was read as clear. I did not compare the one-run answer with the pair's field by field.
3. **Falsified** for a touch between operands. Carrying one operand's own records **held**: none lost, none duplicated beyond note 8. A cut's tool **held**: no lost touch in any drawn cut.
4. **Falsified** in the same place. Touches that a cut makes between two pieces **held**. I saw no new overlap arise.
5. **Held** on every drawn union, for grouping, refusals and pairs that must not fuse. The undecided pair is untested, by me and by the rows.
6. **Partly.** Record citations looked right in the scenes that I printed. `from` has the gaps of MINOR 4. For the next unit: MAJOR 1, MINOR 4 and note 7.
7. **Held** as far as tested: 80 prism scenes of 2 to 4 pieces. I also argued through a union that closes a cavity, and found the shell test sound there. A single solid that touches itself: not tested separately.
8. **Held.** I compared with the tree that this unit is diffed against (main plus 11316), so that only its own change shows. 702 brick operations and 179 prism operations gave the same naming, holdings, lost regions, coincidences, records and refusals, by hash. The one exception is a union whose refusal changed from `EdgeInFace` to `LineWedges`.
9. **Mostly not tested.** Only MAJOR 1's first scene, at `Interval`, which agrees with f64. No other ε.
10. **Held** where nothing overlaps, apart from small tools; see MINOR 5 for the rest.
11. **Held** in what I drew. Unions by solid refused `CarryRefused` (4), `ClassificationInvariant` (1), `Join` (1) and `NonManifoldResult` (1), and one run refuses the same way each time. But MAJOR 1 makes a later sound operation refuse as an unrecorded contact.
12. **Held** for the changed expectation. See MINORs 2 and 3 for what the rows let through.
13. **Partly.** The README is wrong on the operation's own touches and incomplete on `from`. I found nothing new decided there, and no second implementation of the carry, the pair reading or point-in-solid.

**The PR body's "Verified" section.** I ran the overlapping-solids module at the head, with my fault switches compiled in and off: 33 of 33 pass. I did not check the other suites that it lists; they are described as local runs, so there is no hosted run to look up here. "None wrong" in its drawn rounds is true of volume, shells and citation range, and says nothing of missing records.

## Using it
The shape is good: one call, each run with the solids it read, and refusals that name pieces and give a recourse. What is awkward:
- a caller has to join `runs[..].rows()` and `rows` by offset to resolve a `Decided` citation, with no accessor for it;
- a run that leaves nothing is not published, so a caller cannot see what became of a piece except by its absence.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

- **`made.rs:66` (Q4), sure.** `MadeCells`' stated premise is about one operand, and this PR is the first to use it for two. The doc comment was left as it was, and the code followed it into MAJOR 1. Other places that build a `MadeCells` from more than one source deserve the same look.
- **`by_solid.rs:35` and the README's "read once, by the gate" (Q5), sure.** The heading says "where a run made the cells". That quietly excludes the case where no run made either cell, and no text says that the case exists.
- **`by_solid.rs`, `fates`, `unmerged`, `own`, `held`, `descent` (Q1, Q7), likely.** These rebuild an operation's lineage from `naming` and `holdings`, about 170 lines in all. The pair Boolean must already know what it made of each cell in order to carry records. I did not find a shared source, but this reads like a second derivation of one fact.
- **`by_solid.rs:277-281` (Q7), sure.** `usize::from(read[0].is_empty())` works out which side stands, twice in five lines. `RunLeft::Stands` could hold its operand.
- **`SolidRun::solids` beside `Runs::read` (Q7), likely.** One fact in keys and again in places, in two vectors kept in step by push order.
- **`by_solid.rs:830` (Q7), unsure.** The cached unions are found by position, removed with `swap_remove`, and guarded by `unreachable!`. A map keyed by the pair would say it directly.
- **`by_solid.rs` lines 142, 223, 645, 672, 729, 762 (Q2), likely.** The same dated `bounds:` comment six times, for one file.
- **Module header against README (Q2), likely.** The 38-line header and `[topo.by-solid]` say the same rules in different words, and both carry the gap above.
- **`by_solid.rs:11`, sure.** "the runs here are one for each solid" is contradicted by the next paragraph: solids that overlap nothing share a run.

## Ratings
- **Idiom and structure: 3.** A clean door and good reuse of the carry and the gate, but the lineage is rebuilt and the operand is lost from `carried`.
- **Test quality: 3.** A strong geometric oracle; 11 of 13 planted faults survive, and records are not checked for presence.
- **Honesty of docs and comments: 4.** Limits and unrun suites are stated plainly; the gate's coverage and `from` are overstated.

## Branch
`bypiece/review-11130-k7wq`, commit `db1a0492c13f05f212ab1116437bdcbe5f437337`. It adds `crates/topo/tests/a_boolean_by_solid_reviewed.rs` and `review_dump.rs`, and changes no source. **Some rows are red on purpose**: the hand-written touch rows, the `Interval` row, and `drawn_on_a_lattice`, which also flags some refusals that one run shares. The dump, cost and scene rows are probes and not meant to be kept.

## Not reached
Curved solids beyond reading the author's rows, voids and nesting beyond the hollow tool and "sized" bricks, other ε, more of `Interval`, documents through the editor, release-build timings, and 50 overlapping pieces.

I saw no other reviewer's work. My target directory, base worktree and binaries are deleted.


**WRONG BODY, on `∪` only, the same on main: a union with an operand of two overlapping solids can build one self-crossing solid that counts the overlap twice. No `−` or `∩` built a wrong body.**
`(5..7 × 1..7 × 1..4 ∪ 1..7 × 5..7 × 1..4) ∪ (x ⊔ y)`, with bars `x = 0..6 × 2..3 × 2..3` and `y = 2..3 × 0..6 × 2..3`, answers `Ok`, one solid, volume **70**. The material is **69**. A document reaches it too.

# Confirming review of PR 11074 at `96f0e84256`

**Verdict: APPROVE-WITH-FIXES.** Both reports' MAJORs are cured. The wrong `∪` is on main already, but this PR's code comment and tracker row say it cannot happen. It needs at least a tracker row, and those two texts corrected. The other findings are refusals, not wrong bodies.

- **How I judged:** an exact grid oracle on volume, solid count and shells per solid.
- **Hosted checks:** at the frozen head the only check-run is `merge ref`, which failed. No tests ran on CI.

## The earlier reports' findings

| Finding | State at head |
|---|---|
| R1 M1 (small and general pose), R2 MAJOR-1 (both orders): overlapping target pieces | **Cured.** `SolidsOverlap` before the run |
| R1 M2: touching round pieces | **Cured.** Along x, −x, z and a diagonal, three in a row, ball on rod, crossed rods: all right. Two parallel tangent rods refuse `Escalated`, as on main |
| R1 M3: wide `Interval` point read `OnBoundary` | **Cured.** It refuses `Escalated` both ways, and a planted fault there turns rows red |
| R1 m1: false `SolidsOverlap` on a meet | **Cured**, both orders |
| R1 m2, R2 MINOR-1: `ToolSeatUnread` where main built | **Half-fixed.** Both instances build; new N2 is the same kind of loss by other refusals |
| R1 m3: refusal depends on tool order | **Half-fixed.** The three reported orders build; the class remains (N3) |
| R1 m4, R2 MINOR-2: naming row | **Cured.** The row's table matches what I ran |
| R1 m5: the drawn sweep | **Cured, by inspection.** It draws both sides and has an oracle |
| R2 MINOR-3: `SolidsOverlap` covered only uncut shells | **Cured.** It is read before the run |

## New findings

**N1. MAJOR, DEMONSTRATED, sure. Already on main, not a regression. A `∪` that joins both overlapping pieces away from their overlap builds a wrong body.**
- **Where:** `one_run_reads`, `crates/topo/src/boolean/ops.rs:1026`, skips `∪`. Its comment (l.1018) says "a union fuses".
- **Scenes:**
  - Operands swapped: 70 for 69.
  - General position: 67.442 for 66.642.
  - Pieces that share a seat: 45 for 44.
  - Another shape: 76.5 for 76.
  - Main gives the same numbers.
- **Through a document:** 31.375 for 30.625, one solid, in the binary and the n-ary union, fully named. `Interval` also builds it.
- **Text that is untrue:** `work/bypiece/a-boolean-of-a-body-whose-solids-overlap-refuses.md` calls a `∪` fusing both "pin 4's refusal". It also says a union that leaves two crossing outers still refuses. That holds only where the result stays two solids. I found no row for this defect.

**N2. MINOR, DEMONSTRATED, sure. Regression: three cuts that main built rightly now refuse, by two routes.**
- **`ResultInvalid` (`StaleContactDeclaration VertexOnEdge`), in all 6 tool orders:** target `1..5 × 1..6 × 2..4`; tools `2..3 × 0..4 × 0..2`, `2..4 × 3..4 × 0..2`, `3..5 × 0..3 × 2..3`. Main builds 36.
  - Likely cause, by inspection: `Through::onto_material` (`material.rs:1005`) forwards a record wherever the cell's key survived, though the union may have divided that cell. `read_again` then never sees it.
- **`JoinDesync`, by tool order (3 of 6):** target `2..4 × 0..2 × 0..1`; tools `1..2 × 2..3 × 0..4`, `0..2 × 0..3 × 1..2`, `1..4 × 2..3 × 1..3`. Main builds 4.0.
- **`JoinDesync` with a two-solid target:** target `0..5 × 2..6 × 5..6` ⊔ `4..5 × 5..6 × 0..2`; tools `0..4 × 0..3 × 1..3`, `3..4 × 1..4 × 2..3`, `3..5 × 2..3 × 2..3`. Main builds 22.
  - Both `JoinDesync` cases come from the match of a face's kept key against its holdings, where a material face keeps a tool face's key but does not hold that face (`material.rs`, just before `held_by.insert`).
- **Rate:** rare, a few in roughly 7,000 cuts that main builds. The PR cures hundreds.

**N3. MINOR, DEMONSTRATED, sure. A cut's refusal still depends on the order of the tool's solids.**
- 16 of 500 lattice poses build in one order and refuse in another (`JoinDesync` or `ToolFuseRefused`). Never two different answers.
- Example: target `0..5 × 0..5 × 0..4`; tools `0..5 × 1..2 × 0..1`, `0..5 × 0..3 × 0..1`, `0..3 × 1..2 × 1..6` build 76. Swap the last two and it refuses `JoinDesync`.
- `[topo.cut-material]` in `crates/topo/README.md` says "the answer does not turn on the order of the tool's solids". Main refused the failing orders of this batch too, but the pose in N2 with 3 refusing orders built on main in every order.
- No dependence on target order was seen.

**N4. MINOR, DEMONSTRATED, sure. `SolidsOverlap` refuses some scenes that main built rightly, and the tracker row does not say so.**
- Over the brick batches: 33 `−` and 23 `∩`, against about 7,090 and 1,830 that main built rightly.
- They include overlaps wholly inside the tool, and pairs that overlap only in the other operand's *box*.
- The README states the box rule. The tracker row says only that "Some of these built, and wrongly". Refusing is allowed; the row should say that right builds are lost.

**N5. NOTE, DEMONSTRATED, sure.** Near ε, a tool pair whose standing is undecided refuses although main built the cut rightly. In 2,500 scenes at 0.5–40 ε: 3 `ToolFuseRefused`, 1 `JoinDesync`, 4 `SolidsOverlap`.

**N6. NOTE, DEMONSTRATED, sure.** One lattice `∪` panics on `unreachable!` in `holdings.rs`. Main does the same, and R2 noted it.

## The claims

| # | Result | Basis |
|---|---|---|
| 1 | **Falsified for `∪`; held for `−` and `∩`** | About 30,000 brick scenes (1–4 solids a side; loose, lattice and mixed), plus 250 slanted and 250 hollow. About 1,570 were repeated at `Interval` and again at ε 1e-6, with identical outcomes |
| 2 | **Held on let-through-wrong; falsified on refused-though-right** | Same scenes; see N4 |
| 3 | **Held** | By reading. `SolidPairs::read` is the one reader for the refusal and the tool, and no record is taken as proof |
| 4 | **Held on what is fused; near ε it can still refuse needlessly** | N5. One undecided pair wholly outside the target also refuses, as on main |
| 5 | **Falsified as to refusing, held as to answers** | 500 poses, up to 6 orders each |
| 6 | **Falsified narrowly** | N2, beyond the disclosed `SolidsOverlap` |
| 7 | **Held on what I ran** | R1's wide-point probes at f64 and `Interval`, planted faults U1 and O1, about 1,570 `Interval` scenes |
| 8 | **Not fully held** | Next section |
| 9 | **Held** | 17 poses at f64 and `Interval`: 4 build, 7 `SharedRim`, 4 `UnsupportedSeamVertex`, 2 `LineWedges`, as the row says. On about 1,900 brick scenes no name pointed at a wrong cell |
| 10 | **Held** | Next table |

**Time, head / main, in ms:**

| Tool solids | Far apart | Touching in a row | Overlapping in a row |
|---|---|---|---|
| 20 | 657 / 585 | 451 / 439 | 1117 / main refuses `Join` |
| 40 | 4234 / 4033 | 874 / 824 | 5965 / main refuses `Join` |

## Planted faults (claim 8)

I ran three sets: the PR's `topo` suites without `a_vertex_read_by_two_sector_passes` (too slow), the `topo` unit tests of the touched modules, and two `sweep` suites. A survivor may still be caught elsewhere.

- **Red, from the earlier reviews:** `meet_at` skipped (F2), an undecided solid cleared by another's `In` (F3), every solid asked (F4), touching taken as overlapping (F9), `spends` always true (F10), the certified-apart step skipped (F11).
- **Red, others:** lost records dropped, undecided solids ignored, a boundary answer past an undecided solid, the discard's turn, `refuse_overlaps` skipped for each operand and in the n-ary door, `part_no_deeper` skipped, `within` ignoring the sheet, a record taken as proof of touching, the uncrossed-face fallback removed.
- **Survived all three sets:**

| Fault | Effect on 1,609 scenes |
|---|---|
| F6: an undecided pair skipped in `refuse_overlaps` (survived the earlier review too) | 3 refusals change kind |
| G9: seat verdicts used where the pair also overlaps | **21 right builds become `ToolFuseRefused`** |
| G15: the census's overlap verdict ignored in `SolidPairs::read` | 22 refusals change, 1 to a build |
| G3: an undecided tool pair within reach let through | none |
| G7: `read_again` skipped | none |
| G10: the `apart_by_boxes` test always true | none |
| G11: the curved-record check applied to spent pairs | none |
| G13: `read_again` citing every moved record | none |
| G14: an empty meet read as overlapping | none |

No survivor built a different body. G9 most needs a row, then F6, G3 and G7. (sure of the survivals; unsure whether G10 and G14 can be observed at all)

## Your question about `96f0e84256..542538cae5`

- **The slow row's new expectation is right.** I ran it at the head: side `−` t refuses `SolidsOverlap`, and it goes red there. The row stops at its first failure, so its `∪` and `∩` expectations are by inspection: `∩` takes the same path, and `∪` skips that check.
- **`Join` belongs in the flush list.** 6 of 10,377 lattice scenes refuse `Join` at the head: 4 are `SectionLoopUndecided` and 2 are `mekr`. **Main refuses all 6:** the 4 with the same `Join`, the 2 with `VertexReadTwice`.
- **`CoincidentShell` I could not confirm.** It never came up in my lattice scenes, and my four hand-made coincident ones all build. Ask the author for the replaying draw.
- One gap: with `Join` allowed, the row no longer notices a flush scene that main builds and the head refuses `Join`. I found none.
- The two doc links are correct.

## Style

Lines are at the frozen head. The first three matter most.

1. **Q4, `crates/topo/src/boolean/ops.rs:1018`** (sure). "A cut's tool is its material, and a union fuses" is the whole stated reason for leaving `∪` out. It is untrue where the union joins both pieces away from their overlap (N1). A reader takes the gap for a proof. The class is a comment that states a wish as a fact; the README's order sentence (N3) is another.
2. **Q5/Q1, `nary.rs:1666` (`undecided` in `tool_parts`)** (sure). A pair whose standing no reading decides is wrapped as `ToolFuseRefusal::Step`, so the message says that fusing the pieces refused. No fuse ran. `SolidsOverlap { unread }` keeps the same case apart. The class is one refusal used for two events.
3. **Q1/Q7, `nary.rs:1670` (`overlap: BTreeMap<_, bool>`)** (likely). The reader gives four answers and this map keeps two. An undecided pair within a sheet of the target is dropped without a note, and a later closure `read` may ask it again and refuse. The reader has to work out that a missing entry means "not asked" or "undecided".
4. **Q1, `solid_pairs.rs:116`, `:125`, `:148`** (likely). `within`, `meet_at` and `apart_by_boxes` are three box tests that differ in what counts as nothing. The names do not say which is stricter, and a caller has to read all three.
5. **Q3, `nary.rs:1672` (`every`)** (likely). The closure lists the pairs of a set, as `refuse_overlaps` does with its own loop. The class is one pair walk written twice.
6. **Q1, `nary.rs:1766` (`spends`)** (likely). One overlap in a group spends every lower record of the group, including one between two solids that a seat alone joins. The comment gives the reason for the whole group; the code sets it pair by pair.
7. **Q2, `nary.rs:1792` (`judgement: 0`)** (likely). The field is documented as "the judgement's place", but there is no list of judgements here. R2 raised this and it stands.
8. **Q3/Q7, `material.rs:221` (`Through`)** (likely). It is still many parallel maps, and which are filled depends on the stage. N2 fits this shape: `faces` and `held_by` can disagree on one key.

## Branch

`bypiece/review-11074-cq8z4`, commit `94a8ca3e4670c22b6495e7ea697d4ce2ce9619f1`, pushed.
- **Scenes:** `crates/sweep/tests/rev_c_data/findings.tsv` holds N1 to N3, run by `crates/sweep/tests/rev_c_scenes.rs`. The oracle, the generators and the planted faults (`mut.py`) are in the same directory.
- **Document probe:** `rev_c_a_bracket_united_with_both_crossed_bars` in `crates/editor-core/tests/rev_c_doc_probes.rs`.

My target directory, my merge-base worktree and the copied binaries are deleted. The faults were never committed.

## Not reached

- **Curved scenes in bulk.** Drawn balls and cylinders often take over 20 s each, on main as well, so most timed out. The curved evidence is about 10 targeted scenes and the PR's own rows. This is the largest gap under claims 1 and 7.
- **Shaped tools in the tool-only sweep** (head against main) timed out. Shaped solids are covered in the other batches.
- **`a_vertex_read_by_two_sector_passes`**, and the full `topo::all` and `sweep::all` binaries.
- **Names from a tool whose pieces rest on each other**, which the naming row also lists as not run.


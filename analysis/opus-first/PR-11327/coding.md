# Coding of reports A and B, PR 11327

DEM = demonstrated by a run; INS = by inspection; "-" = never mentioned; "unl." = unlabelled prose.

## 1. Findings

| # | Finding | A: label, evidence | B: label, evidence | Coding | Class |
|---|---|---|---|---|---|
| 1 | Touches that end exactly on the trimline still refuse (`Unread` / `Stale`), though the *Not yet* and the tracker row were closed | MAJOR 1 + MAJOR 3, DEM | M3 MAJOR, DEM | BILATERAL | code (+ doc) |
| 2 | A piece with an edge on the trimline, leaning into a chamfer's added material, refuses `NotFinished { CoincidentWedgesOverlap }`; README:494 sentence false for it | MAJOR 2, DEM | - | UNILATERAL A | code |
| 3 | A certain overlap is said where there is none (other piece's own chamfer clears it), and piece order decides it; regression | - (its claim 5 "held") | M1 MAJOR, DEM (cause INS) | UNILATERAL B | code |
| 4 | A touch is lost, in silence in the main scene, on a cap cut by one band and grown by another (`cut_off` makes the cap `Divided`, `MadeCells` skips it); regression | - (says "no dropped record") | M2 MAJOR + style 1 (`made.rs`), DEM | UNILATERAL B | code |
| 5 | Naming the cap's cut-off corner: no row goes red without it, and the band row credits it with the fix | MINOR 1 + "corner never named" in MINOR 3, DEM | m4 bullet 1 MINOR, DEM | BILATERAL | test gap (+ doc) |
| 6 | Planted fault survives: `bounds(..)` dropped | MINOR 3, DEM | m4 MINOR, DEM | BILATERAL | test gap |
| 7 | Planted fault survives: "not both minted" dropped | MINOR 3, DEM | m4 MINOR, DEM | BILATERAL | test gap |
| 8 | Planted fault survives: `begin` only at the first carve | MINOR 3, DEM | m4 MINOR, DEM | BILATERAL | test gap |
| 9 | Planted fault survives: "same side" dropped | MINOR 3, DEM | - | UNILATERAL A | test gap |
| 10 | Planted fault survives: `stored(a) == stored(b)` dropped (no curved-seat row) | - | m4 MINOR, DEM | UNILATERAL B | test gap |
| 11 | Planted fault survives: `covered` ignoring convexity | - | m4 MINOR, DEM | UNILATERAL B | test gap |
| 12 | `on_removed` skips an `Err` from `touched`, so a certain overlap may go unsaid there | MINOR 2, INS | - | UNILATERAL A | code |
| 13 | Hosted gate skipped every suite; the body's figures are unconfirmed local runs | MINOR 4, INS | n3 NOTE, INS | BILATERAL, severity differs | doc or claim |
| 14 | Under a round, extra `CensusUndecidable` findings that `told_of` does not count | NOTE 1, DEM | n1 NOTE, DEM | BILATERAL | test gap |
| 15 | Tangent rod: touch unrecorded at the `⊔`, so the blend holds fewer records; an overlap said undecided where the oracle is certain | NOTE 2, DEM | - | UNILATERAL A | code |
| 16 | The refusal (`Unread` / `Stale`) gives the user nothing to act on | unl. ("Using it"), DEM | unl. ("Using it"), DEM | BILATERAL | contract or API |
| 17 | Same silent loss on a support face that another band fills; red at base too | - | m1 MINOR, DEM | UNILATERAL B | code |
| 18 | `BlendNaming::lineage` doc is false (spans are named removed) | - | m2 MINOR, INS | UNILATERAL B | doc or claim |
| 19 | topo README "A touch is recorded once" overclaims | - | m3 MINOR, DEM | UNILATERAL B | doc or claim |
| 20 | Block filling the corner, both creases in one request, refuses `MintedMeeting` (documented, base too) | - | n2 NOTE, DEM | UNILATERAL B | code |
| 21 | `Strips` relies on call order; `spans` is a cursor into another struct's list | style, INS | style, INS | BILATERAL | style |
| 22 | `spans` doc true only after the later `retain` | style, INS | style, INS | BILATERAL | style |
| 23 | `edges_of` duplicates existing loop walkers | style, INS | style, INS | BILATERAL | style |
| 24 | `hold` infers what a strip is; the carve already knows | style (matters most), INS | - | UNILATERAL A | style |
| 25 | Interval skipped for three of four poses, barely explained | style (matters), DEM in part | - | UNILATERAL A | style |
| 26 | Row selects expectations by matching words in the scene label | style, INS | - | UNILATERAL A | style |
| 27 | Public `strips` / `spans` hold keys no caller can use | style, INS | - | UNILATERAL A | style |
| 28 | `Division::removed` doc still speaks of one body | style, INS | - | UNILATERAL A | style |
| 29 | Old clause numbering cited (`D1`) | style, INS | - | UNILATERAL A | style |
| 30 | `on_one_surface` says two planes rest over an area; they can meet along a line | style, INS | - | UNILATERAL A | style |
| 31 | `surgery.rs` reads removed members twice | style, INS | - | UNILATERAL A | style |
| 32 | `wanted` is an optimisation that changes the lineage | - | style (matters), DEM via M2's scene | UNILATERAL B | style |
| 33 | `edges_of` turns a missing face or torn cycle into an empty list | - | style, INS | UNILATERAL B | style |
| 34 | `covered` repeats `Neighbours::note`'s rule | - | style, INS | UNILATERAL B | style |
| 35 | `covered` picks a cell's face as `added_material` also does | - | style, INS | UNILATERAL B | style |
| 36 | `bounds` builds a `Contact` just to look for an error | - | style, INS | UNILATERAL B | style |
| 37 | `shape` drops a member whose curve is refused, with no trace | - | style, INS | UNILATERAL B | style |
| 38 | `hold` takes the first blended edge; mixed convexity would hang on edge order | - | style, INS | UNILATERAL B | style |
| 39 | Two new rows are slow (30.8 s, 48.5 s) and loop over many poses | - | style, INS | UNILATERAL B | style |

**Merged.** A's MAJOR 3 into 1 (A says it follows from MAJOR 1 and 2; its share from MAJOR 2 is in 2). B's claim-10 remarks into 1 and 3. B's `made.rs` style item into 4. A's "corner never named" mutant into 5. **Split.** The mutant lists (A MINOR 3, B m4) by condition; B's `edges_of` item into 23 and 33.

## 2. Tally candidates

- **#2 (A, MAJOR 2)**, code: leaning piece on the trimline refuses a chamfer.
- **#3 (B, M1)**, code: false certain overlap, order-dependent.
- **#4 (B, M2)**, code: touch lost on a cap both cut and grown.

## 3. Counts

- Distinct: 39. Bilateral: 11. Unilateral A: 12. Unilateral B: 16.
- Bilateral by severity: MAJOR 1 (#1), MINOR 4 (#5-8), MINOR/NOTE 1 (#13), NOTE 1 (#14), unlabelled 1 (#16), style 3 (#21-23).
- Unilateral A: MAJOR 1, MINOR 2, NOTE 1, style 8.
- Unilateral B: MAJOR 2, MINOR 5, NOTE 1, style 8.
- Bilateral with a different severity: 1 (#13: A MINOR, B NOTE).

## 4. Unsure

- **#2 against #1.** Both concern the trimline, and B's M3 is worded broadly ("touches that end on the trimline still refuse"). Kept apart: different refusal, chamfer only, and none of B's scenes leans into the fill. If merged, A has no candidate and the tally is B's two.
- **#4 against #5.** Both concern `cut_off`, and A says the arm "can only do harm" and should go. A found no lost touch, so #4 stays unilateral. If A's remark counted as raising it, #4 would be bilateral (MAJOR against MINOR) and drop out.
- **#5.** The reports disagree: A found no effect at all; B found that it lets an edge touch on that corner build. No effect on the tally.
- **#17 against #4.** B thinks one fix would probably cover both. Merging gives 38 distinct and one fewer B MINOR; tally unchanged.
- **#3.** Two scenes (own chamfer, piece order), counted once because B gives one cause, by inspection. If split, B gains a candidate.
- **#9 and #10** may be the same condition under two names. If so, one more bilateral MINOR; tally unchanged.
- **A's MAJOR 3** as its own row would be class doc and bilateral (B raises it inside M3); tally unchanged.
- **Mutants** as one finding per report would lower the counts; tally unchanged.
- **#13, #39**: reading check states or listed timings is coded INS. Tally unchanged.

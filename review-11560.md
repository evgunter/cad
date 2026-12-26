# Review of PR 11560 at aba77fdb03

**Verdict.** The main fix works and is a large improvement on the base. I found no name landing on the wrong thing. Three things fall short of what the body says:
- One ordinary recipe shape still strands (M1).
- "If anything of a deleted node is left, the whole name stays as it was, and is reported" is false in two ways (M2, M3).
- Some deletes refuse outright (M4, M5).

**Method.** I wrote a probe through the public doors. It takes every named face and edge of every body as a selection, deletes, and compares geometry in space before and after.
- About 60 hand-made cases.
- Random chains of 2 to 5 features over a plain block or a placed part, one delete each. Seeds 1-523 gave 1850 deletes, 2000-2489 gave 1745, and an earlier harness gave 1780.
- The hand cases and a shorter random run were repeated with `continuation.rs`, `take_over.rs`, `names/{mod,role,successor}.rs` from the base merge 01f4e52c0d ("on base" below).

"Missed" means the geometry is still on the body, but the rewritten name does not reach it.

## Findings

**M1 MAJOR. A member that is re-pointed in the same delete that ends its union still strands everything past it.**
- Input: block A, extrude X, `T=place(X)`, `C=A−T`, `B=place(X)` elsewhere, `U=C∪B`, a chamfer of U at an edge of A, a second chamfer. Delete X.
- C, B and U all go, and U continues A. The chamfer refuses `SelectResolve NodeGone`, and so does the one after it. 16 names `U:[From{C, A-edge}]` are missed.
- The same happens with ⊔, with a cut above (44 missed), and with `C=A−T, U=C∪T`, delete T (16 missed, 2 nodes fail).
- Cause: `continuation.rs:522` compares the name's old read (`C`) with `now.read`, which `fate` has already moved to A. With that comparison made through `live(read)`, all the missed names in the shared-extrude cases return (planted and run).
- It also refuses on base, so it is not a regression. It is the body's bullet 1, not met. The door does report it.

**M2 MAJOR. Names are half rewritten, and nothing reports it.**
- Input: placed part I, notch `C=I−T`, `U=C∪boss`, cut `D=U−T2`. Delete T.
- A face piece `U:[From{C, [I:[Copy(wall)], Borders(C:[From{T,…}])]}]` becomes `U:[From{I, [wall, Borders(C:[From{T,…}])]}]`. The mark is gone and the dead C is still inside.
- 13 names in the union case (3 of them still have their geometry), 6 for ⊔, 6 for split-then-union. The random run hits it as well (22 names in seeds 1-523, all on placed parts).
- They refuse later and do not mis-resolve.
- Cause: `continuation.rs:548`. `Carry::Replace` puts back the unmarked name with its qualifiers never walked, so `strands` is never set. `refactor.rs` `Landing::descended` (~2844) walks first and unmarks after.
- Base has the same fault on other names (6 in the union case).

**M3 MAJOR (claim text) / MINOR (behaviour). "It strands and is reported (DM7)" holds only for a name whose own top node died.**
- The door's report looks at the top node (`edit.rs` ~7011-7060, `stranded_references` / `names_node`). A dead name nested in a live node's name is not reported.
- In seeds 1-523, over 650 names that still spell a deleted node were left with no maintenance row.
- The door's limit is older than this PR. The body and the module doc (`continuation.rs:49-52`) state the opposite.
- This PR also turns one reported case into a silent one. With `U=I∪B` over a placed part, delete B: on base the blend's names (`BandCut`, `BlendFace`, `EndArc`, `TrimEdge`) stayed and were reported. Here they are rebound to an unmarked name that does not exist, and nothing is reported. The body discloses that this placed-part shape refuses, but not that it is now silent.

**M4 MAJOR, also on base. A selection of several names can refuse the whole delete.**
- Input: `F=chamfer(A)`, boss B, `U=F∪B`, one chamfer of U selecting an edge of A and a top edge of the boss. Delete B.
- Refused: `SelectionShape { NotCanonical { at: 0 } }`. The person cannot delete the boss.
- Cause: `handed`'s `Select` arm (from `continuation.rs:582`) maps the names and does not put them back in canonical order. Whether it refuses depends on how the ids sort, so it looks random to a user: the same recipe without F applied.

**M5 MAJOR, also on base. A delete under a mated placement refuses.**
- Input: chamfer F of A (or `U=A∪boss`), a copy of it placed by a mate. Delete F (or the boss).
- Refused: `MateRefused { NotOnTheCopy }`. The placement's source is rewritten before the mate's own side, and the state between them is not legal. This falsifies "each legal in order" for that shape.

**m6 MINOR. Picks are not followed.**
- Input: `P=place(⊔[F,B])`, a `Pick` of F's piece, a cut reading it.
- Delete F: it applies, then the cut fails `NoSuchPiece`, because the pick still spells the deleted output (claim 1, for picks).
- Delete B: refused, `SourceReaderRefused`. Delete the chamfer's tool: refused, `SharedVarNeedsName`.
- All three also fail on base. No tracker row that I found names this for a delete.

**m7 MINOR. The filed row is narrower than the defect.**
- It says "A union or a cut in the intersect's place is right". With a **cut** over `⊔[A,B]`, delete B: 54 names are missed and silent. They are the tool's walls and the pieces they bound, `C:[From{A, C:[From{T,wall}]}]`, where a rebuild says `C:[From{T,wall}]`.
- Under an intersect, 52 are missed. All refuse and none mis-resolves.
- The PR's row passes for a cut because it only ever selects the block's upright edge.
- P3 looks low: a cut across an assembly is a more ordinary recipe than the intersect it was filed for.

**m8 MINOR. Paint is lost with no report.**
- Input: `F=chamfer(A)`, `U=F∪B`, a face of U painted. Delete F.
- The paint's key denotes nothing afterwards, and the only maintenance row is `AnonymousVarRemoved`. When the union itself goes, `StrandedAppearance` is reported.
- The body says paint is not rebound, but not that this is silent.

**Notes**
- After a delete that leaves a union reading one body twice (`[A, A]`), the kernel refuses `CoincidentShell`. Same as building it by hand.
- A piece whose `Borders` or `Merged` set changes because the deleted feature bounded it strands. This is consistent with the stated rule.
- A family member handed to a cut's `from` refuses `MemberAtSeat`, as documented.

## Claims

1. **No surviving reader reads a deleted node.** Held for operand, list, product and selection seats: no dangling read in the hand cases or the random runs (base has many). Falsified for picks (m6).
2. **Never the wrong thing.** Held. No name moved to another entity's place in any run. Every differing row either kept its carrier or was the same wall undrafted. One flag (seed 82) was a name the delete did not touch, on a face whose extent changed. An intersect of a ⊔ and a cut of a ⊔ refuse, never mis-resolve.
3. **Minted names strand, are reported, are never half rewritten.** Falsified: M2, M3.
4. **Same state as building without it.**
   - Seeds 1-523: 1118 comparisons. 946 gave the same body, 18 failed to build and 154 gave another body.
   - Of the other bodies in seeds 2000-2489 (143), 61 come from my harness removing two tools where the delete removes one. The rest follow a mirror, split, placement or old-body union. Those I opened fit DM6 taking the readers along; I did not open them all.
   - The refusals I opened were M1-like, m7, the disclosed placed case, or a selection on a copy that went.
5. **`rebinds` asks every selection.** Held for `Select` definitions, which is where sources and mates hold them. Picks and paint are not asked (m6, m8). Measures, clearances and poses I did not exercise.
6. **Legal in order, refusal leaves the document, one undo.** Every applied delete replays from its recorded edits to the same document. Falsified for legality in M4 and M5: the gesture's own edit is refused. I did not run the viewer's undo.
7. **Reads names, evaluates nothing.** Held. Where names cannot tell (m7) the rule leaves them. I found no wrong guess.
8. **The table is true and the tests can fail.**
   - With the base sources, 8 of the 11 tests in `delete_hands_over.rs` go red and 3 stay green, including the held-names row. I did not run the table's three cases separately.
   - Planted faults, all caught: dropping the `from` edit reddens 1 test, dropping `rebinds` 5, dropping the nested return 2, and 1 each for `of_member`, the piece qualifiers, `strands` and the unmarking.
   - None of the 11 fails for M1-M5.
9. **The filed case refuses and never mis-resolves.** Held. Its text and priority are off (m7).
10. **`Carries` and `recarried_by` gone, forward direction unchanged.** No caller left. One stale comment remains (style 4). The forward half I checked by reading only: the inlined callback was always `false` in forward use.

## Not run
The existing suites, the viewer tests and the viewer's undo, clippy, a merge with #11250, and measures, clearances and poses.

## State
- Branch head is still aba77fdb03, PR open, no conversation or inline comments.
- Tree restored and clean, target directory deleted, nothing pushed or posted.
- Probe, scripts and logs are in `/root/.local/share/cad-work/review-delete/review/`: `probe.rs`, `hand2.log`, `placed.log`, `random2.log`, `random3.log`, `hand_base.log`.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. The ones that matter most are 1, 2 and 3.

1. **Q1, `sure`. The same walk is written several times, and they already disagree.** `Returning` (`continuation.rs` ~499-575) sits beside `Landing` (`refactor.rs` ~2837-2862), the rewriter in `names/successor.rs` (~149) and `PassOn` (`names/emit_union.rs` ~366). Each takes a carried name off a node and keeps its qualifiers. `Landing` descends before it unmarks and `Returning` does not, which is M2. The class: one rule about names with a private rewriter per gesture.

2. **Q3, `sure`. The tests watch the one selection that works.** `delete_hands_over.rs` selects the block's whole upright edge almost everywhere, and compares face count and volume (`:26-35`, `:309`). No row selects a wall the tool made, a piece on a placed part, a boss's edge or two names at once, and none reads the delete's report. M1-M5 and m7 all sit in that gap. The class: a cross product over features with a single selection held fixed.

3. **Q2/Q5, `sure`. Prose promises a report that the code does not make.** `continuation.rs:49-52` says a minted name "strands, which the delete reports (DM7)", and `returned`'s doc (`:423-436`) says the name "stays as it is … and it strands". Neither holds for a nested name (M3) or for an unmarked one (M2). A reader checking the rule against the doc would conclude these cases are covered.

4. **Q4, `sure`. One stale comment about copies.** `crates/viewer/tests/gesture_placements.rs:~2027-2030` still says the delete's hand-back rebinds down the `names::verbatim_edge` chains and cites `take_over::carrying_chains`, which this PR deletes. I grepped for the removed names and "carried back" and found no other leftover.

5. **Q1, `sure`. `pieced` is new and its two hand-written twins stay.** `StableName::pieced` (`names/role.rs:~2791`) is "this name, plus qualifiers, in canonical form". `names/placed.rs:~44-60` and `names/emit_union.rs:~368-388` still spell that out, with their own empty-tail handling.

6. **Q1, `likely`. "Which member is this read alone" is answered in two places.** `handed` works it out in a local `member` match (`continuation.rs:626`) and `rebinds` calls `read_alone` (`:477`). They split one rule by whether the selection's body died or lives, with different tests for "indexed". Someone changing the family rule has to find both.

7. **Q7, `likely`. Asking every selection is the right rule, but its reach is not stated.** `rebinds` (`:1183`) walks and clones every name of every selection in the document, including those upstream of the delete, which cannot change. It is simpler than following chains, and it found what the chains missed. The doc does not say that upstream names are safe by construction, or that picks and paint fall outside it.

8. **Q5, `unsure`. `strands` is a sticky flag in a rewriter that is asked twice.** `rewrite_path`'s doc (`names/role.rs`, above `pieced`) says a rewriter's answer must be a function of the question. `Returning` returns a plausible half-rewritten name and signals failure through a side field that the caller must check (`continuation.rs:453`). A path that never reaches `carried_by` leaves the flag unset, which is how M2 stays quiet.

# PR 11874, delta review at 3b05bea2587: decisions and report

Decisions of the BOXFINISH orchestrator, 2026-12-27. The report stands below, whole.

- **m1** (a record cites a decision about another place): TAKEN, cured now. An end takes the cites of the line's own record, or of the parting's own row, and no other end's. A vertex that is on the loops by the operand's structure takes none. `shape` compares the cites by what each cited row says, and the pocketed plate is a row in every turn.
- **m2** (PR 11920's row): TAKEN. Its `left_out` lists go, the P0 row `a-groove-inside-a-ring-parted-after-it-refuses-ring-inside-ring` closes, and the body names both.
- **m3** (three parts of `Settled` without a row): TAKEN. The mutants are asked again with the cites compared. A part that no mutant reddens then has a pose found for it, or is taken out.
- **Old m4** (5225): TAKEN, the text gets the cause.
- **S7**: TAKEN in its small form: the two lists that follow joints and copies do so in one function. The list itself stays.
- **S9**: goes with m1. **S10**: TAKEN, a named type in place of `(bool, Option<Cites>)`.
- **n1**: the 42 `RingOutsideOuter` turns are run again on the tree with 11920 in; the 47 `EndOnBoundary` turns refuse on main too. **n2**: no change.
- Found after the freeze, and not by this review: an imported solid that rests on itself refused `Unbacked` where main builds. Its cure (the parting states its own row) is read by the orchestrator.

No third review: no MAJOR. The orchestrator reads the delta.

---

# Delta review of PR 11874 at 3b05bea2587

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. **M1 is cured, for the class and not just for my document.** Two things are owed: a decision on m1 below, and one step when it lands after PR 11920 (m2).

## MINOR

**m1. `Settled` makes a record cite a decision about another place, and the join's order decides which record gets it.** DEMONSTRATED, sure of the behaviour, likely on the line that does it.
- Example, my seed 7: a plate with a pocket in its side y=0, less a wedge whose edge runs from (0, 0, 0.5) to (1.5, 0, 0.5), then less a prism with its edge on x=1.5. That edge is parted in two, z 0..0.5 and z 0.5..1.
- In most turns the record of the **upper** pair cites the crossing at (1.5, 0, **0**), which that edge never reaches. In turn 4 the **lower** pair cites the one at (1.5, 0, 1) instead. Main cites only the right ones, in every turn.
- In my drawn set this is new in 394 of 6,064 comparable turns. 36 operations cite differently from turn to turn, against 2 on main.
- Likely cause: `ends.map(|(_, own)| own.unwrap_or_else(|| cites.clone()))`. An end with no decision of its own takes **all** of the edge's cites, the other end's included. The next edge at that vertex then inherits them.
- **What it costs today:** nothing that I could find. The decisions are real ones of the same operation, no right cite is missing in the cases that I read, and I found no reader that decides by an edge pair's cites. But the brief calls a decision cited for a cell that it is not about a wrong certificate, and the PR's own claim is one body whatever the order. `shape` compares cells and not cites, so no row sees it.

**m2. PR 11920's row goes red when this lands.** DEMONSTRATED on its head 43edc2397a, by reading on its newest, 5df5cd5e8d.
- `a_closed_rim_parted_second_divides_its_face` asserts by number which turns refuse. With this PR none of them do, so the row fails. That is the cure showing.
- Whoever lands second has to empty those `left_out` lists and close the P0 row `a-groove-inside-a-ring-parted-after-it-refuses-ring-inside-ring`. This PR's body does not mention either.

**m3. Three parts of `Settled` have no row.** DEMONSTRATED, sure.
- These mutants leave all 23 rows of the two files as they were: reading entries for a vertex off the loops, not following a joint, and not giving copies their end's entry.
- The first is held by a unit assertion (`line_backing_rows`), by reading.
- Not copying changes only cites in my 28 drawn documents, so m1's blind spot hides it. Not following a joint changed nothing there, so I cannot say that it is needed.

## NOTE

- **n1** (demonstrated). In the drawn set 47 turns that main refused now come further and say `EndOnBoundary`, and 42 say `RingOutsideOuter`. The second kind should go with PR 11920, but I did not run this set on the merge.
- **n2** (by inspection, unsure). An end tied to a vertex that an earlier parting settled cites only the tie, and not what put that vertex on the face. Main does the same.

## The claims

1. **M1 cured: holds.** 124 drawn documents gave 6,930 built turns: square, half-round and pocketed plates; prisms with flat and round sides; wedges at any slant; tools flush with the plate; offsets of ±3e-10; subtraction and intersection both ways; and one more operation on many results. Head has **no** edge pair unrecorded and no 3′ refusal for one. Main has 102 such turns among the comparable ones. **Nothing that main builds refuses here.** The three unions after my document build, V 15.75 for the first.
2. **`Settled` for the wrong pair: FALSIFIED for the cites** (m1), and not for whether a line is backed. I found no entry read for a face whose loops do not hold the vertex. The same surface with a vertex settled on one face alone is excluded by `on_loops`.
3. **`Unbacked`: not reached** in that set, which includes edges from corner to corner and ends on a pocket's rim. A mutant that ignores `Settled` does reach it, so the refusal works.
4. **Over a box: holds.** Four poses with three edges that share an end, four ways each, three bases, six members, cites included in the comparison: 48 cases at ±1e-6 with 30 certified, 48 at ±1e-3 with 12. None is wrong, none panics.
5. **With PR 11920 under it: holds, but for m2.** Merged with 43edc2397a:
   - A ring with a groove inside, a groove beside, two grooves, or a second ring gives one body in every turn: 2, 3, 4 and 3 solids.
   - Both `Unrecorded` seeds, 18 and 92, build the right count in every turn tried.
   - On 123 drawn plates no count is wrong, but for the one whose groove is at the plate's edge, where my counting misses a strip.
   - The chains that still refuse `SolidsOverlap` are PR 11920's M1.
   - The other red row there, the bored ball, refuses in its first step on main and on this head alike. It is `work/sect/a-path-reading-offers-no-detour…`, and 11920's newest head has moved off that pose.
6. **The rows can fail:** ignoring `Settled` in `end_backing` turns `three_edges_in_a_side_that_share_an_end…` red. The other three are m3.

## My old findings

- **M1**: cured.
- **m1** (rows blind to cells): cured. `shape` names both cells and the rows ask 3′. Cites are still not compared.
- **m2** (`Recorded` had no row): cured, and the HELDRECORDS row is closed.
- **m3** (two bodies by order): cured with PR 11920 under it. The body says to land it second.
- **m4** (5225): **not cured in the text.** The body still says "It is not traced". My smaller document and its cause were in the findings. I did not check the filed row.
- **n1 to n4**: not looked at again.
- **S1, S2, S5, S6**: done. **S4**: done in the two rows that I named. **S3**: unchanged, still filed. **S7**: below. **S8**: the words stand, and PR 11920 makes them truer.

## Style

- **S7 again** (likely). `Settled` is an eighth list. It has a type and a stated meaning, which is better than the other seven, but it must follow joints and copies by hand, as `over_parting` does for the records just after. The two updates stand side by side and can disagree, which is how the first M1 arose.
- **S9** (likely). The doc of `Settled` says that an end placed by the edge's own decision "cites that decision as it stands". The code hands over the union of everything that the line cites. That gap is m1.
- **S10** (unsure). `end_backing` returns `(bool, Option<Cites>)`. Only the call shows what the pair means, and "decided, by nothing" is again a case that callers must know about.

## Ran, and only read

- **Ran**: `share`, `chain`, `least`, `rest`, `plane`, `boxc` and `bored` in `/home/user/rv-lab2`, on main 82484eb79a, this head, and this head merged with 11920 at 43edc2397a. Main is a day older than this head's own base. Both row files ran on the merge at ε 1e-9, 1e-6 and 1.37e-12, with the same two reds at each. The mutants are in `mutants-11874-delta.patch` there.
- **Only read**: the delta of `slit.rs`, the new rows, the tracker changes, and 11920's newest head.
- **Not run**: 11920 at 5df5cd5e8d, any suite, clippy or gates. It took well over the hour and a half, mostly waiting for the build lock.
- **State**: nothing pushed or posted. One local merge commit sits in the detached worktree `/home/user/rv-11920-merged`.

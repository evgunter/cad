# Review of PR 11872 at 7ad244c884883b590f9b77db12766465e57d3069

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No body was put on a wrong side in any hunt, and nothing that main answers was seen to refuse. The fixes are one untracked sibling refusal, one price the body does not show, unpinned arms, and stale docs.

"Main" below is the merge base 63971a42213. Everything was built at opt 1, at the default ε unless said.

**Something for you to know first.** The scratchpad directory is shared with the parent session. Before I noticed, I overwrote three files of it that were there already: `chain.sh`, `mut.py` and `merge.log`, all under `/tmp/claude-0/s/968426572641/scratchpad/`. Their old contents are gone. `chain.sh` still holds my text. My `mut.py` is now `rv11872/mutants.py`, so that name no longer exists. `merge.log` holds my build log. Redo them if you need them.

## MAJOR
None.

## MINOR

**M1. The same document is cured for ∩ and − and still refuses for ∪, because the join reads one sheet only. DEMONSTRATED, sure.**
- The document is a cylinder (radius 2, y −1..0) less a turned triangular ring whose apex circle (r = 1) lies in its top. A half ball of radius 1 then stands on that circle.
- Head builds ∩ and −, both ways round. Main refused them `CoincidentShell`.
- ∪ refuses `Join(SectionLoopUndecided)` both ways round, on head and on main. With a brick in the cylinder's place it is the same. Without the ring every operation builds.
- By reading: `seam_germ_side` still asks `holding_side`, which is `sheets_at(.., most = 1)`. Two sheets hold the rim (an edge where the top face is split, and the ring's), so it passes.
- This answers claim 7: yes, there is such a document. The new comment in `resolve_roles_geometric` gives another case as the one that is left ("flush along every chord ... that part further on"). I found no row for this one. It wants a tracker row at least.

**M2. A body met with itself costs about twice as much; the body's timing does not cover that case. DEMONSTRATED, sure on the ratio, likely on the cause.** A comb and the same comb again, medians of 3:

| faces | operation | main | head |
|---|---|---|---|
| 404 | ∩ (3 alternated runs) | 1,474 to 1,888 ms | 2,546 to 3,048 ms |
| 404 | ∪ (3 alternated runs) | 1,479 to 1,497 ms | 2,551 to 3,681 ms |
| 804 | ∩ (one run) | 7,376 ms | 11,529 ms |
| 804 | ∪ (one run) | 6,241 ms | 11,085 ms |

- What is added goes up about fourfold for twice the faces.
- By reading: the teeth's tips lie on one plane, so settled pairs go by the square. `riding_edges` lists every edge of each pair, and `beside_line` places each, both ways across. A shell that is `On` stops at no line, so it pays for all of them.
- Two different flush combs of 404 faces with ∩ and − showed no loss (head 854 and 1,200 ms, main 1,139 and 1,533). The body's "costs nothing that shows" holds for that shape only.

**M3. Three behaviours have no red row among the rows I ran. DEMONSTRATED for those rows, sure.** I ran 157 rows on the merge with main: this PR's two new files, `a_body_cut_in_two`, `on_verdict`, and 122 of topo's unit rows (`shell_witness`, `standing_rows`, `stands`, `wedge_side`, holding). These survive all of them:
- In `side_of`, not counting an unread convexity as unread. So "the two read apart about an edge whose convexity is not [read]", which its doc promises, is unpinned.
- In `side_of`, refusing where a face is unread although the other face settles the side.
- In `complex_side`, reading `Beside::Undecided` as `Along`. The body's point 5 ("a line left in the band keeps the question open") is pinned at `out_of_boundary` and not at the verdict.
- Also survived: dropping every fourth entry of `riding_edges`. Other lines cover for it, so I count that as expected.

Red, as they should be:

| fault | rows red |
|---|---|
| `riding_edges` without A's edges | 2 |
| `riding_edges` without B's edges | 3 |
| a face's band ignored in `side_of` | 1 |
| band ignored in `out_of_boundary` | 1 |
| "no sheet" read as out | 1 |
| `placed_in` ignored | 11 |

**M4. Docs that the change made false. BY-INSPECTION, sure.**
- `shell_witness.rs`, the module's opening list: "Two answers come from two sources", with the side "from the complex's own points". Lines are now a third source.
- `Against::Off`: "a witness of the complex reads it".
- `complex_side`: "read off its first decisive witness".
- `ShellVerdict::Side`: "The ladder's first decisive witness".
- `ShellWitnessExhausted` (`boolean/mod.rs`) and `ShellOpen::Witnesses`: both name "an edge of the other operand" as what was left open. The shell's own edges are asked too and can be what is open.
- The sentence shown for `Witnesses(None)` counts points only ("N lie on the other's boundary, 0 too near it to tell"), so it says nothing of the edge that was the cause.

## NOTE

**N1. "Into any sheet is in" rests on a premise that is not stated. Likely.**
- `beside_line`'s doc says a self-touching solid's material "is what lies in any of them". That holds where the wedges are disjoint.
- It is false for a void whose edge lies in the outer face from within. There the face says in and the void's wedge says out, and the truth is out.
- `insert_voids` followed by `topo::finish` accepts such a body (DEMONSTRATED: a ring void under a face finishes).
- I could not get a wrong answer from it: every Boolean I tried refuses first (`PartnerAlongFace`, `VertexReadTwice`). The Boolean's own route splits the face at the circle, and two tunnels that touch refuse `LineWedges { Overlap }`.
- So what protects the rule is a refusal elsewhere. The doc should say so.

**N2. `ShellOpen::Parted` was not reached** by any drawn document of mine either (claim 5).

**N3. A line's midpoint at a corner of the other** (claim 3): I tried a void's corner, and a second solid's corner, at the middle of an edge, each body met with itself. All build. By reading, the twin's own corner splits the edge.

## Claims

| claim | result |
|---|---|
| 1, no wrong side | Holds in every hunt. See the table below. |
| 2, lines that say nothing | Holds by reading, apart from N1. Cusps: the block with a cylinder inscribed in it, met with itself, answers for ∪ and ∩ of the two. The block less it does not build, so that cusp was not reached. |
| 3, midpoint | No counterexample. |
| 4, `Across` | By reading (`he_plus` runs with the carrier, both halves of a seam are asked), and the hunts agree. |
| 5, `Parted` | Not reached. |
| 6, over a box | No member differed from its box in answer or record. Limits below. |
| 7, the join | M1. |
| 8, mutants | M3. |
| 9, on main | Holds. Merges clean with 7f582c3cf49. `topo`, `sweep`, `editor-core` and `viewer` pass `cargo check --tests`. The rows above pass there. |

**Hunts for claim 1**

| family | operations | oracle | wrong |
|---|---|---|---|
| lattice prisms, results met again, several solids, reflex edges, z layers | 130,788 | exact volume by counted cells | 0 |
| the same, tilted by 1.1 | 17,550 | same | 0 |
| the same, tilted by 0.7 and 300 m out | 17,520 | same | 0 |
| turned lattice profiles, seeds 0 to 60 | 1,902 | Pappus, exact | 0 |
| coaxial balls, tori, cones, grooves, half balls | 8,279 | 72³ points, and V(∪)+V(∩)=V(a)+V(b) | 0 |

- On 1,500 of the prism seeds main refused `CoincidentShell` 1,053 times and head 30. Every other kind of refusal has the same count, and 1,023 more operations build.
- Coaxial seeds 100 to 260: 39 such refusals on main, 0 on head.
- **Volumes that did not read.** 85 coaxial results on each side have no volume that `mass_properties_structural` reads (NaN). They are unchecked, and my tool printed them as "WRONG".
- **The grid flagged a few plain coaxial unions** (17.148 against 17.408, for one). I put those down to the grid's own error of about 1.5%, since the exact identity held on them.
- **Runs that hit their time limit** without a total: turned seeds 1000 up, coaxial 0 to 100, and tori, balls and blocks at mixed axes. The turned run showed nothing wrong up to the cut. The mixed set showed only unread volumes, so it is weak evidence.

**Boxes for claim 6.**
- Two lattice prisms, one sliding or with one corner moved by t. Half-widths 1e-4, 2e-7 and 3e-8 at the default ε, and 1e-4 and 1e-5 at ε 1e-6 with K 2.1.
- Members at both ends, the middle, two more inside, and points in the band where the box holds them.
- Wherever the box left nothing open, each member had the same answer and record: over 17,000 comparisons, 0 differences.
- Few of them turn on a line: 15 boxes in the three sets that I ran on main as well.
- No box left `BesideLine` itself open in the set where I printed what was open. So "one line open and another answers" was not exercised on a body.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 only by reading the three filed rows. The first two below matter most.

- **Q1, `join.rs` `beside_line` against `seam_germ_side`'s `chord` closure. Sure.** Midpoint, tangent, extent, `held_normal`, `inward`, then the side read at the sheets: the same steps written twice, with different handling of what is unread. M1 is the drift that this allows. `held_side` against `side_of` is the same pair one level down: one drops "unread", the other keeps it.
- **Q1/Q5, borrowed names. Sure.** `placed_in` and `sheets_at` ask under `GermJoinUnraisedRead::SeamGermOnPlane`, so the reading of an uncut shell is named as a seam germ's. `HOLDER_GONE` and `HOLDING_OFF_SURFACE` say "a section chord" on a path that has none.
- **Q7, `riding: Vec<(Operand, EfContact)>`. Likely.** Its own doc says "It is no contact of its own", and that whether the edge is in the face is not read. The type says contact. Probably one of several loose uses of `EfContact`.
- **Q7, `beside_line` tells whose edge it has by `core::ptr::eq(holder, body)`. Sure that it is odd.** The caller knows, since it builds the two lists apart.
- **Q7, the `unreachable!` for `SideCode::On` in `beside_edges`. Sure.** `BesideLine` carries `SideCode` where `Strict` is the two-valued type and is what the caller wants.
- **Q7, `Option<(ShellKey, Settled)>` on `complex_side`. Unsure.** The shell key is there only to fill in a refusal, and `None` means "do not ask lines", which the signature does not say.
- **Q2, `ShellOpen`'s doc. Likely.** Two paragraphs on why the façade does not carry the rung are longer than the enum.
- **Q8, `shell_witness.rs`. Likely.** The header argues at length and has grown by sections until its opening list is wrong (M4). The point ladder is still needed first: a shell off the boundary has no line to ask.
- **Q3.** The rows that hold volumes in all operations both ways round can fail, and did under my faults.

## Ran, and only read

- **Ran:** the hunts, timings, boxes and mutants above; a trial merge; `work.py lint` (ok, 1 warning that is not this PR's).
- **Only read:** the diff of topo's `boolean` sources, the PR's body (it has no comments), `stands.rs` in part, `climb_agreeing`, and the tracker rows. I did not read DESIGN's clauses or ERROR-DESIGN E6 and E12 in full, nor `implementer-discipline.md`.
- **Not run:** the changed rows in `editor-core` and `viewer` (compiled only), `a_node_failure_carries_its_site`, clippy, the gates, and rows at ε 1e-6 or 1e-12. The checkout stayed shallow.

Nothing was pushed or posted. My worktrees and target directories are removed. The hunt sources, the mutant patch and the logs are in `/tmp/claude-0/s/968426572641/scratchpad/rv11872/`; its crates point at worktrees that no longer exist.

# Decisions of the orchestrator (2026-12-27, 14:12Z)

Verdict taken: no MAJOR, so the fixes land after my own read, with no second reading by a reviewer.

| finding | decision |
|---|---|
| M1 (∪ refuses where ∩ and − build) | TAKEN as a unit of its own, not in this PR: file the row now (P1 M) with the document in it, name it in the comment in `resolve_roles_geometric` beside the case that stands there. The unit gives the join and the shell ONE reader for "which side of this body lies beside this line" (style point 1 and `held_side`/`side_of` close with it). It settles N1 too, below |
| M2 (a body met with itself costs about twice) | TAKEN: the table goes into this PR's body now, and the sentence "costs nothing that shows" says of which shape. Cure tried in the STACKED unit, at most 30 lines: a pair whose shared area is shown answers for its own lines, so that a shell that is `On` need not ask every line. If it does not come out, a P2 row with the table |
| M3 (three behaviours unpinned) | TAKEN: a row each, at the reader if no body reaches it. A behaviour for which no pose at all can be written is not kept |
| M4 (docs made false) | TAKEN, all six. The sentence shown for `Witnesses(None)` says that an edge was left open, if one was |
| N1 ("into any sheet is in") | TAKEN here as a sentence: the premise (the sheets' wedges of material are disjoint), and which refusals keep a void's edge in the outer face away today. In M1's unit the rule itself changes: the sheets about the line are read in their order about it, and the nearest on either side says what lies there, which is right for wedges and for voids. The ring void under a face, by `insert_voids`, is that unit's row |
| N2 (`Parted` reached by nothing) | NOTED. It stays: two lines that disagree have to be told, and it costs one arm. The doc says that no drawn body reaches it |
| N3 | nothing to do |
| Style: `EfContact` for a riding edge; `core::ptr::eq`; `Strict` for `SideCode`; borrowed names | TAKEN. A small type of its own for a riding edge, which carries whose edge it is; `Strict`, and the `unreachable!` goes; a question's own name for the shell's reading if the two callers' records need telling apart, else a neutral name for both |
| Style: `Option<(ShellKey, Settled)>` | TAKEN if it falls out of the type above, else a sentence |
| Style: `ShellOpen`'s doc, the header of `shell_witness.rs` | TAKEN: cut, and the opening list says the three sources |
| Q1 `beside_line` / `seam_germ_side` | M1's unit |

Not covered by the review, and asked of the lane: the boxes in which one line is open while another answers. One row at the reader: box against three members, whole records.

# Review of PR 11443, last reading

Head 37b33c41a0, merge base 4c336bbfb1. 2026-12-29, 01:46 to 06:20 UTC.

## Verdict: NOT-MERGEABLE-AS-IS

One finding blocks: `topo::shell` panics on a rod built in two lengths with a branch at the joint, where main refuses in words.
Nothing else I found blocks. The new design (move first, take a line off only where the move refuses) answers all three blocks of r1 and my own MAJOR.
Of my 573 scenes main shells 106. The head shells all 106 with the same cells and volume and with plain origins, and 247 more. No volume was wrong because of this unit.

Scene notation: `op arcN radius lo hi spin tilt azimuth dx dy dz`, mm and degrees. `arcN` is a rod of N equal arcs. All scenes are in `r2-scenes/` on this branch.

## Findings

### MAJOR 1. `shell` panics where a seam's new end lies on an edge inside its own wall. DEMONSTRATED, sure
`moved_cells.rs:353`: "entered unreachable code: VertexKey(10v3) is where a cut meets the edge of its wall".

- **Smallest body** (`solo2`), t 1: `+ arc1 10 -30 0 35`, `+ arc1 10 0 30 35`, `+ arc1 6 0 30 77 90`. That is a rod united from two equal lengths, with a branch at the joint.
- Main refuses it: `CornerSection`, "use a thinner wall, or turn a round wall so that its seam stands clear".
- 9 of my 16 two-length rods with a branch panic (`stack2+ 4+ 6+ 8+ 12+ 14+`, `flip0+1`, `flip0+2`, `flip6+1`). None of those with a hole does.
- **Cause.** The union keeps the circle where the lengths meet, and both sides of it lie on one chart. `landings` knows such an edge (`within`, `cuts.rs:1512`). `Trace::vertices` looks for a face of another chart at each new corner and calls its absence unreachable. A seam that leaves the branch's loop and ends on that circle has none.
- The class is a new corner on any edge interior to a wall. Through an app document it is by inspection only: I ran the kernel's door.

### MINOR 1. The row on arcs that trade names is false on main. DEMONSTRATED, sure
`work/shell/two-arcs-of-a-loop-whose-corners-pass-each-other-trade-places.md` says the move "refuses nothing". The PR says "main does the same; that is read off the code".

- I ran the row's body on main (frustum seam 1.429 rad, rod r 6 tilted 0.1 rad, t 1). It refuses `MovedCornersPass { cause: Seam }`.
- 40 poses of it and near it, t 0.2, 1 and 2, both sides: 18 refuse, and in the 22 that shell no edge is farther from the one it is said to be than the corners moved. So no arcs traded.
- The unit's own test body, with the hole, refuses the same way when the loop of attempts is off (mutant 99).
- On the head the row's body shells and each arc is `PartOf` the two, which is right. As written the row asks for work on a fault that nothing shows. It also has no `priority` or `cost`.

### MINOR 2. The read-back class that refuses is wider than stated. DEMONSTRATED, sure
The PR says "Thin slanted holes are the bodies known" for `ArcsUnjoined`, and the honejoin row names two of them. 22 of my bodies with holes or branches at right angles refuse so, read back. I ran 12 of them as they were made too, and 9 shell.

- One hole: `one71`, `+ arc5 10 -30 30 30.0249`, `- arc4 5.8302 -30 30 47.7959 90 246.8163 -1.20101 0.51435 0`, t 0.3899.
- Three arcs with two crossings: `one8`, `one17`, `one44`. A collar: `collar7-`.
- All but one have three to six arcs, and most an axis off the rod's. Of 16 plain on-axis cases with three to six arcs, one refuses, and for another reason.
- Main refuses all of them, so nothing is lost. P1 for the row is right, and its list of bodies is not.

### MINOR 3. A tracker row that stays open now asks for the opposite. BY-INSPECTION, sure
`a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed.md` ends: a loop whose seams do pass "is right to refuse", citing the row this PR closes, and "Done when" asks that it "still refuses". This PR makes those loops shell. Its new item 6 stands: the body refuses `CornerSection` on the head, as it says. Main refuses it as `MovedCornersPass`.

### MINOR 4. No row holds two faults that my scenes show. DEMONSTRATED, sure
- **The sides of a cut read the other way** (`cuts.rs:322`). This is the author's surviving mutant, and **the code is needed**. A rod in two lengths, the second drawn from its other end, reaches it: `flip4-2` is `+ arc2 10 -30 0 39`, `+ arc2 10 -30 0 141 180`, `- arc2 6 -30 30 77 90 0 0 0 -15`. Without the swap 5 of 13 such bodies change their record; three that stood now fail the unit's oracle.
- **A wall that loses a face** (`Unlaid::PartLost`). With the check in `parts_are` off, `many1` and `stack0+` panic and other records change. No row that I ran goes red. The tracker row lists three such bodies and no test pins that they refuse in words.

### MINOR 5. "Wherever their seams are" is too strong for five and six arcs, and the row is ranked low. DEMONSTRATED, sure; the ranking is my judgement
Scenes drawn so that the inset changes what a seam meets, closed, opened and read back:

| Arcs of the rod | shell | refuse on the wall's faces | refuse `ArcsUnjoined` |
|---|---|---|---|
| 1, 2 | 43 | 0 | 1 |
| 3 | 51 | 2 | 4 |
| 4 | 41 | 10 | 3 |
| 5 | 45 | 40 | 5 |
| 6 | 42 | 48 | 8 |

(Left out: imports that do not build, and blind holes opened at their floor, which main refuses too.)
`a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses` is P2. A four-arc rod with a 6 mm hole across two corners is an ordinary part, and `work/README.md` puts verb breadth, and by default a disclosed gap, at P1. The PR body does disclose the class; its title does not.

### MINOR 6. The repeated attempts are fit to merge and not a final state, and no row says so. DEMONSTRATED, sure of the times
Orchestrator's question (d). Each line costs one whole refused move, with every section marched again.

- Two holes, seams in the way 11.7 s, clear 4.2 s. The same rod in two lengths 23 to 37 s. Median of 99 changed bodies 10 s, worst 40 s (loaded machine, opt level 1).
- It grows with the number of lines, not worse, and a body whose cuts stay pays nothing.
- It gives main's result exactly where main succeeds, which is worth the cost now. The PR lists the time under "What is lost" and schedules nothing.

### NOTES
1. **`moved_edges_apart` on the laid cuts** (`replace_face.rs:2781`), question (a). I found no body that reaches it: off, 98 refused scenes and the 12 mutant scenes answer the same. `landings` already meets the line with every edge of the wall's faces and refuses a touch, so the check looks redundant. It costs a renaming of keys in two refusals. DEMONSTRATED as far as run; the reason is by inspection, likely.
2. **`refused_on`**, question (b). In the 573 scenes nearly every refusal of a body whose inset builds is of a disclosed class. Two very thick tees (`thick5`, `thick9`) are not: a section with two branches equally near, "no way through yet". On `thick5` main names two ways out, so the head's words are the worse ones there. The other kind is poses 3e-6 to 1e-5 past two seams' passing, which refuse as raw `DescriptionUncertified` ("radius ladder is empty"). That is a set of almost no width. Sure.
3. **`TakenOff::passed`**, question (b). Forced empty, one row goes red (the frustum). Forced to all pairs, records get coarser and no row goes red. As written it gave no wrong origin in any scene.
4. **The unit's oracle is stricter than the record's rule.** On `flip1-2` and `flip5-2` it says an edge "is between [..] and Edge(..) is not". The arc runs between the same two corners, and the seam has slid past both the joint and the hole's seam, so its wall face changed. By the documented rule the origin is right. On `thick0` (branch left 0.08 mm thin) it reads an arc as turned; at 2.8 mm the same origins pass. Likely.
5. **A wrong body on main and head alike.** Cone r 10, slope 0.5, half height 11, rod r 6 out of its top, t 2 (`cap9`): the inset rod no longer covers the cone's inset top, and the shell gives 5.70754e-6 where the inset solids give 5.70760e-6, with 4 faces for 5, and tier 3 passes. It is outside this unit. I looked for a tracker row by title only and found none. Likely.

## Every finding of both reports

| Finding | Status |
|---|---|
| r1 MAJOR 1, panic on three faces | **Answered.** mixA, tri-hole 30 and 32, quad-2branch shell native, opened, read back; hex-tee refuses in words. Lines no longer nest. MAJOR 1 above is another panic, new with this design |
| r1 MAJOR 2, false refusals | **Answered** as a class: farA (4), farBore give main's body in all three forms |
| r1 MAJOR 3, names for nothing | **Answered** as a class: farA, back2, mir2 are all plain; so are all 106 bodies main shells |
| r1 MINOR 4, `OtherFaces` sentence | **Answered**: gone, main's refusal is returned; quad40 checked, quad45 as `row-lost-face-quad` |
| r1 MINOR 5, slant 11 2 | **Argued down** to thin-loop row 6. Right: it is listed, and it refuses as said |
| r1 MINOR 6, rows do not hold the record | **Half answered.** Faces, corners, starts, sketch records now go red. MINOR 4 is what is left |
| r1 NOTE 7, `Touches` 20 eps inside | **Answered**: "touches, or all but touches" is true |
| r1 NOTE 8, raw `DescriptionUncertified` | **Half answered**: gone for grazes, still there for passing seams (NOTE 2) |
| r1 NOTE 9, merged corners | **Answered** in the doc of `VertexOrigin::Vertex`; by inspection |
| r1 NOTE 10, one edge named twice | **Answered**; by inspection |
| r1 NOTE 11, `Divided` for a whole | **Answered**: `Held`. No row I ran holds it |
| r1 Style | Answered: stale keys, wedge copy, F98, random row (four arcs, three crossings), `Unread(&str)`, `on_one_line`, module page. Half: `join`'s arguments, now packed |
| Mine MAJOR 1, corners across a wall | **Answered** as a class: 20 crosses, 8 bored branches, moved branches, read back too |
| Mine MINOR 1, equal holes | **Answered**: 24 of 24 poses shell |
| Mine MINOR 2, names for nothing | **Answered**: both spur scenes are plain |
| Mine MINOR 3, "no way through yet" | **Answered**: `ArcsUnjoined` names the ways out. The class is still understated (MINOR 2) |
| Mine MINOR 4, stale lost-loop row | **Half answered**: closed, and another row leans on it (MINOR 3) |
| Mine NOTE 1, threshold sentences | Half, as r1 NOTE 8 |
| Mine NOTE 2, red CI, cancelled probes | **Answered**: three probes green on this head |
| Mine NOTE 3, opened bodies refuse as main | **Unchanged**: those I ran are blind holes opened at the floor, and main refuses them with the seam clear |
| Mine, mutants uncaught | **Answered** for those three kinds |

## The 13 claims

| # | Claim | Result | By what |
|---|---|---|---|
| 1 | Bodies are right | **Held** | 353 bodies of 573 scenes, no wrong volume, membership or tier 3. For two-length rods my inset reference is wrong at the joint, so I held them to the same rod in one length: volumes agree to 1e-8 |
| 2 | Nothing silent when too few cuts come off | **Held** | By design the move refuses first; no scene shows otherwise |
| 3 | A cut that need not come off changes nothing | **Held** | 106 of 106 bodies: same cells, volume, plain origins |
| 4 | Several cuts at once | **Fell** in part | One to three crossings and equal holes are right; MAJOR 1; faces lost (MINOR 5) |
| 5 | Near the threshold | **Held** on bodies | 92 poses at 1e-9 right or refused; NOTE 2 on words |
| 6 | The map is right; callers | **Held** but for MAJOR 1 | The unit's oracle and my distances on every scene; NOTE 4 |
| 7 | Names | **Held** | 16 documents, 10 of which gave a thin and a thick shell to compare: each name both give stands in one place |
| 8 | Records | **Held** | Shell again, cut again, moved walls (21 of 24; main 12) |
| 9 | Read back from STEP | **Fell** in part | Shells where both sides build, but MINOR 2 |
| 10 | Nothing main shells is refused | **Held** | 573 scenes on both; lost: none |
| 11 | The loop's tip | **Held** as far as run | The three slanted families shell native |
| 12 | Rows go red | **Fell** in part | Table below; MINOR 4 |
| 13 | Cost | **Held** for bodies whose cuts stay | MINOR 6 for the rest |

## Mutants

31 mutants of mine on the new code, against 14 seam rows (sweep), 8 read-back rows and 2 name rows, except where said.

- **Caught (13):** unjoined corner ignored; corner order reversed; nothing matched; sides of the parts swapped; ring to the wrong side; designation skipped; `starts` flipped; sketch record dropped; `passed` empty; all cuts whole; side of the crossing inverted; closed edge's turn ignored; first piece only.
- **Not caught, and my scenes show a change:** `parts_are` checks off (panics); first refusal lost; line's sides not swapped (tried on my scenes alone; the author reports it surviving) (all MINOR 4); inside flags of the match need no line here, but a wall across the rim ignored changes `collar1-`'s record; `passed` all pairs and an arc's ends unoriented (coarser record); direction of the split inverted (keys move).
- **Not caught, no change seen:** inside flags; old corner's place; uncovered cut; ends of laid cuts in the join; `moved_edges_apart`; `as_it_was`; the three of `MovedCells::state` and `gone` (my scenes do not read lineage); `was` of a live corner; spent lines forgotten (not run on the read-back rows).

## Tracker rows

| Row | True of main? | Priority |
|---|---|---|
| two arcs on splines of their own | Yes; list too short (MINOR 2) | P1 right |
| a cut that touches | Yes, `row-graze` refuses on the head as undecided | P3 right |
| keyed shaft | Not run as the row draws it. A keyway of the shaft's full length, seam at 25 deg, shells on both | P1 right by the README, if the row is true |
| a face used up | Yes, two of three bodies run | P2, I would say P1 |
| thin loop, item 6 | Main refuses too, in other words | P1 right; closing text stale |
| two arcs trade places | **No** (MINOR 1) | none given |

## Deviations

- **Reported:** touching cuts, keyed shafts, read-back joins, used-up faces, time, 1e-6.
- **Silent:** MAJOR 1; the wider read-back class; a claim about main that a run refutes; no row for the time; "the reviews drew some 360 bodies" was not on this head, as the PR itself says.

## Rubric

- **Idiom and structure: 4.** Main's path first and a fresh clone each time makes the hardest claim true by construction. One false `unreachable!`.
- **Test quality: 4.** The origin oracle is strong and turns 13 mutants red. The face-loss path is unpinned.
- **Doc and comment honesty: 4.** It says what was only read off the code. That one thing is wrong, and a kept row contradicts the change.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only on the PR body and rows. ★ marks the ones that matter.

- ★ **Q7, the refusal drives the algorithm.** `cuts.rs:358` `refused_on` and `cuts.rs:375` `corners_named` match on refusal variants made for a reader, to choose the next step. A refusal reworded into another variant, or a new one, silently ends the search, and no type says that this function must learn of it. Sure.
- ★ **Q2, `unreachable!` with a claim about all bodies.** `moved_cells.rs:353` states a geometric fact as a program invariant, and `cuts.rs:1512` in the same unit handles the case that breaks it. `replace_face.rs:3032` is of the same form, and its invariant is a pairing of two variables in one loop. Sure of the first, unsure of the second.
- **Q3, a random row that may excuse half its draws.** `shell_pipe_tee.rs:474` lets `2 + wanted / 5` refuse, which is 2 of 4 at the default scale, for any reason, and any number above eps 1e-7. A new false refusal in a third of draws would usually pass. Sure.
- **Q7, four pieces of state for one retry.** `replace_face.rs:3008-3014` keeps `lines`, `spent`, `unjoined` and `first`, and which refusal is returned depends on their order of filling. I had to trace it by hand to know which words a user sees. Likely.
- **Q4, prose that the change overtook.** The thin-loop row (MINOR 3). A search for the closed row's id finds it. Sure.
- **Q6, a cost with no register.** MINOR 6: the times stand in the PR body alone. Sure.
- **Q7, `join`** (`cuts.rs:934`) now packs its arguments into tuples, which quiets the lint and leaves the reader the same load. Likely.

## What ran, and what did not

- **Ran:** 573 scenes on the head (hosted, eps 1e-9) and on main (locally); r1's blocking bodies and my first report's 196 scenes; 42 two-length rods; 40 poses of the trading arcs on main; 31 mutants (run 52430100473 for read-back, names and scenes; run 52453598640 for the seam rows); topo's own tests, 7,525 pass and the 32 that fail are my probes, which fail on purpose to print.
- **Did not finish:** run 52430100473 hit its 180 minute limit after my scenes, read-back and name rows; I ran the seam rows in the second run.
- **Did not run:** my scenes at other eps on this head; sweep's, step-import's and editor-core's whole suites; MAJOR 1 through a document; demos, Python and viewer; the keyed shafts as their row draws them.
- **Read:** the rewritten PR body for this head. It had no comments and no review threads. I read r1's branch and no other review branch.
- **Tokens, this reading** (to 06:06 UTC, by message id): input 154, output 79,695, cache write 4,220,858, cache read 14,129,651.

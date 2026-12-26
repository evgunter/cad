# Review of PR 11443 at a86c3d2c67 (r2)

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: on some bodies the record says a cavity corner is the corner on the *other side of the body*, so it gets that corner's name, with no refusal. Some of these are bodies that main shells and names correctly. A one-line reordering cures it. I found no wrong *body* in about 240 random and 100 hand-made scenes.

Start 13:45 UTC, end 16:54 UTC, 2026-12-26.
Tokens, from my own transcript, each message id once, up to the writing of this file: input 132; output 77,823; cache write 3,903,342; cache read 13,079,673 (66 message ids).

How it was tested: `crates/step-import/examples/r11443.rs` on this branch reads one scene per line. It compares each shelled body with a reference that the kernel's booleans build at the inset sizes (volume, cell counts), with an analytic inside/outside test on the mesh, and with tier 3. It also compares each cell's origin in the record with that cell's position ("`dv`" is the farthest a vertex lies from the vertex it is said to be). Scenes are in `r11443-scenes/`: `op kind r a b spin tilt az dx dy dz`, in mm and degrees. Mutants are switched by `R11443_MUT=n`.

## Findings

### MAJOR 1. Corners swapped across the wall, so names go to the wrong corner in silence
`cuts.rs` `TakenOff::lay` (l. 614–650), `moved_cells.rs` `Trace::vertices` (l. 389 on). DEMONSTRATED, sure.

- **Cause.** `lay` walks `faces`, a `BTreeSet<FaceKey>`, and pushes to `LineTrace.laid` in face-key order. `vertices` pairs the k-th corner of `laid` with the k-th of `ended`, which is in the line's order. Where one line of cuts runs over several face pairs (a cross's branch on both sides of the run, a rod with a collar or a groove), key order need not be line order.
- **On a body that main shells (a regression).** `+ rod 10 -30 30 50`, `+ rod 6 -40 40 200 90`, `- rod 2.5 1 10 100 0 0 25 -0.6 0`, t 0.5. The vertex at [-9.31, 1.88, -5.17] is said to be the one at [9.79, 2.05, -5.64], 19.1 mm away. The same happens for 4 of 8 poses of this family. Main builds the same body and keeps one twin per key. With this branch's choice of cuts switched off (mutant 3), the same body gives `dv` 1.085.
- **On a body that is new here.** `+ rod 10 -30 30 2.347`, `+ rod 5.978 -30 30 167.078 90 0 0 -0.7746`, t 0.9746: 19 mm. Of 20 crosses made with a passing seam, 12 or 13 swap. So do several collared and grooved rods.
- **Through `replace_faces_offset`,** the public door: the cross above with the branch moved by ±1 mm gives `dv` 20.0.
- **Confirmation.** With `laid` sorted along the line (mutant 26), all six crosses retried and the regression body above give the right corners (`dv` 1.09 to 2.5).
- **Effect on names.** `emit_shell` names a `VertexOrigin::Vertex(src)` as `Inner(src)`, and `Fragment(Ends)` reads those names. That step is by inspection: I did not run a document.
- No row covers it. See "Test quality".

### MINOR 1. Two equal parallel holes refuse, and the sentence is not true
`cuts.rs` `corners` (l. 1176–1206). DEMONSTRATED, sure.

- `order(&mut splits, ..)` sorts splits of *different* edges by one parameter and escalates when two are close. Two congruent loops give nearly equal parameters on unrelated edges. Only splits of one edge need an order, as the comment there says.
- Rod r 10, two 6 mm holes at z = ±12, t 1, ε 1e-9: when the hole seams are turned independently, 12 of 12 poses refuse `Escalated topo::CutRead::Order`. With the same turn, 12 of 12 shell. Ordering per edge (mutant 25), 6 of 6 retried build correctly.
- The user reads that where the edges land "is undecided", and is told to move the geometry. Nothing about the geometry is undecided. Main refuses these bodies too, so it is no regression, but it contradicts "wherever its seams are" for a common part.

### MINOR 2. A cut taken off for nothing changes names on a body that main shells
`cuts.rs` `displaced`. DEMONSTRATED, sure of the effect, likely of the cause.

- `+ rod 10 -40 40 22.334`, `- rod 5 -30 30 10 90 0 0 0 14`, `- rod 5.3 2 30 80 90 0 0 1.9 -14`, t 1. Main and head build the same body, cells [18, 54, 36]. On head two seam pieces that each have one twin come back as `PartOf([21v1, 24v1, 27v1])`, so `Inner(seam piece)` becomes `Fragment(Ends)` of a merged name.
- Likely cause: `displaced` counts meetings with the whole cylinder, and this hole is blind (it starts at x = 2), so it counts one the body does not have.
- The PR says "A cavity whose seams all stay as they were keeps every name" and "a cut that it takes off for nothing is laid as it was". For names, neither holds.

### MINOR 3. "There is no way through yet" where there is one
`CutTrouble::Unread`, `cuts.rs` l. 79. DEMONSTRATED, sure.

- The read-back slanted hole that refuses at t 0.5 shells at t 0.1, and at 0.5 with the run's seam at 40°. A collared rod with a through hole, read back, refuses at t 0.8419 and shells at 0.1.
- For the collared rods, main's sentence was better: it named a thinner wall and turning the wall. The sibling variants `Touches` and `OtherFaces` still do.
- The read-back class is also wider than the two bodies the PR lists: collared rods with a through hole are in it (2 in the first random survey), and so is one read-back cross in the second.

### MINOR 4. The tracker row for the lost loop is wrong at this head
`work/shell/a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through.md`, added by this PR. DEMONSTRATED, sure.

- It says that the same body refuses `MovedCornersPass` at 0.5 and 1.5 mm. Both shell correctly here.
- It says "The refusal is right" at 2.5 mm. The reference inset body builds, so this is a passing seam that the unit does not reach: the edge plan errors before `cuts::passed` is asked.

### NOTES
1. **Near the threshold, two sentences are off** (DEMONSTRATED, sure). 3e-6 short of the graze pose refuses "touches … without crossing it" where the cut does cross. Three poses within 1e-5 of passing refuse with "rung-3 … radius ladder is empty".
2. **CI on this head is red.** `test (kernel)`: all its tests pass, but the slow-test bar fails on `shell::side_turn_rows::a_vertex_on_the_axis_records_what_every_member_records` (0.260 s; the log quotes a 0.25 bar). The three probe runs that the PR cites as "Running on this head" ended *cancelled*, so the body's evidence at 1e-6 and 1.37e-12 does not exist for this head.
3. **Opened crosses and collars** refuse in a few poses ("designated chart's faces do not merge", "a hole reaches outside the outline"). Main refuses the same ones.

## The 13 claims

| # | Claim | Result | By what |
|---|---|---|---|
| 1 | Bodies are right | **Held** | 240 random bodies (closed, open, read back) and about 100 by hand. No wrong volume, cell count, membership or tier 3 where a reference exists. Two cones have no reference; head and main both build them |
| 2 | No silent wrong body when too few cuts are chosen | **Held** | Mutants 1, 2, 3 on 15 scenes: each body is right or refuses (`MovedEdgesMeet`, `CornerSection`, `MovedCornersPass`) |
| 3 | A cut taken off for nothing comes back the same | **Fell** for names | Geometry and counts held on all 14 bodies with every line taken off (mutant 19). Edge origins changed on 3 of them, and one cross had corners swapped by 19.6 mm. MINOR 2 is an unforced case |
| 4 | Several cuts at once | **Fell** in part | Bodies right for two and three holes, crosses and collars. MINOR 1 refuses equal holes; MAJOR 1 is a several-faces fault |
| 5 | Near the threshold | **Held** on bodies | 92 poses at 1e-9 and 96 scenes at 1e-6: right or refused. At 1e-6 most poses within 1e-3 of the threshold refuse as undecided. NOTE 1 on sentences |
| 6 | `MovedCells` is right; callers | **Fell** | MAJOR 1. By inspection only shell reads the map outside `replace_face`, and no user of `inner_edges`/`inner_vertices` was missed in the demos, Python, tools or viewer |
| 7 | Names | **Fell** | MAJOR 1 and MINOR 2, from the record. No document-level probe was run |
| 8 | Records | **Held** | Shell again, cut again and STEP round trip on 14+ scenes. Every line edge carries a sketch record, off by at most 1.4e-17. Moving a face of an already shelled body, and a unite, were not run |
| 9 | Read back from STEP | **Fell** in part | The four rows pass. The list is short and the sentence untrue (MINOR 3) |
| 10 | No body that main shells refuses now | **Held** | 182 random bodies shell on both, 38 only on head, 13 refuse on both, none only on main. Volumes and counts agree |
| 11 | `past_the_loops_tip` | **Held** as far as run | Switched off (mutant 13), `two_seams_that_pass_on_a_slanted_loop_shell` goes red; on, slants of 30° to 60° are right. I did not count which other bodies use it |
| 12 | Rows go red under mutants | **Fell** in part | See "Test quality" |
| 13 | Cost | **Held** | Best of 5 or fewer runs, opt-level 1, loaded machine, main then head: plain rod 10, 13 ms; box with boss 13, 17 ms; tee whose seams stay 1682, 1701 ms; bored rod 4102, 3922 ms; cross 4785, 4672 ms. The 3 to 4 ms on small bodies is within the noise I saw |

## Test quality: which mutants the rows catch

Run: six seam rows of `shell_pipe_tee.rs` (slides past, leaves the loop, moves alone, passes on a slant, two crossed holes, grazes).

- **Caught:** 4, 5 (displaced only on a rise, or a fall), 7 (corners always new), 10 (ring side), 13 (wider ball), 15 (split order), 16 (first piece only), 17 (faces not traced), 22 (outer loop).
- **Not caught, with a wrong result:** 6 (the two halves of a parted face traced to the wrong old faces: `df`, the same distance for faces, goes from 1.7 to 7.8 mm on a tee and from 2.1 to 13.4 on a bored rod), 23 (sketch record dropped: `tee-pass` keeps 9 records of 10), 24 (`Crossing::starts` inverted, which the map then states).
- **Not caught, and I saw no wrong result either:** 8, 9 (record not moved: the records still lie on their edges), 12, 18, 19 on these rows' bodies, 21 (sides not swapped in `along`).
- The editor-core names row and topo's own tests were not run under mutants. They may catch 6 and 24.

`a_hole_that_moves_alone_cuts_a_seam_and_leaves_one` (l. 637) asserts only that each origin is a live key of the old body. A swapped map passes it, which is how MAJOR 1 stands. No row compares an origin with where the cell is.

## Deviations from the PR and the tracker

- **Reported:** cuts that touch, keyed shafts, read-back joins, used-up faces, more undecided poses at 1e-6, that no test had finished on the last merge.
- **Silent:** MAJOR 1, MINOR 1, MINOR 2, the wider read-back class (MINOR 3), the stale row (MINOR 4), the cancelled probes and the red job (NOTE 2).

## Rubric

- **Idiom and structure: 3.** The choice of cuts is made before anything is written and failures refuse, but `cuts.rs` repeats readings that topo has, and an ordering that the design rests on is only a comment.
- **Test quality: 3.** Bodies are held to volume, tier 3 and mesh, and 9 of 18 mutants go red. What the PR newly returns, the map, is held only to live keys.
- **Doc and comment honesty: 3.** The PR is open about what refuses and what did not run. "In the line's order", "keeps every name" and one tracker row are false.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q7. Q4, Q6 and Q8 were not looked at in earnest. The two marked ★ matter most.

- ★ **Q2, an invariant that is only prose.** `moved_cells.rs:207` says "One edge laid on a line, in the line's order" and `Trace::vertices` depends on it. Nothing in the type or in `lay` establishes it, and it is false. The class is positional pairing of two lists built in different places, with no key to check. Sure.
- ★ **Q1, readings written again.** `cuts.rs:861` `edge_faces` repeats `wedge_reach.rs:697`, which the sister file `moved_cells.rs` uses. `cuts.rs` `leaving`, `wedge` and `in_wedge` (l. 1001–1078) run parallel to `tied_vertex.rs:115` and `census.rs:4168, 4309`, and `goes_round` (l. 932) to `shell.rs:3304`. The class is local topology read afresh per file, each copy with its own refusals. Sure of the first, likely of the others.
- **Q7, a payload of prose.** `CutTrouble::Unread(&'static str)` (l. 60) carries a sentence fragment as its only data. Seven or more unlike causes share one variant and one ending, which is how a case that has a way out says it has none. Sure.
- **Q7, comparing what has no common scale.** `corners` orders parameters of unrelated edges, scaled by each edge's own starting speed (l. 1193). The number means something only within one edge. Sure.
- **Q5, a wide signature.** `join` takes eight parameters, some of them tuples, under `#[allow(clippy::too_many_arguments)]` (l. 711). A reader must hold the whole of `lay` to read it. Likely.
- **Q3, a test that excuses what it should find.** In `shell_pipe_tee.rs:411`, at ε over 1e-7 any "Indeterminate" redraws the pose. A false escalation such as MINOR 1 would be redrawn, not reported. The row also draws one hole only. Sure of the reading.

## What ran and what did not

- **Ran** (release, opt-level 1): the scene runner on head and on main 4e3bb727fd; 13 seam and tee rows of `shell_pipe_tee.rs` (all pass, ε 1e-9, seed 1); the 4 read-back rows (all pass); 18 mutants on six rows; mutants 1 to 3 on 15 scenes; ε 1e-6 on 96 scenes, where the four refusals with a reference that I compared are the same on main.
- **Did not run:** topo's own tests; editor-core's tests, so no document-level names; ε 1.37e-12; mutants 1 to 3 on the test rows; any mutant on the read-back rows; demos, Python and viewer. One "shell again" scene with three holes timed out at 300 s under load.
- **Isolation.** A `grep -l` listed the file names `docs/dual-review-log/rows/PR-4191.md`, `PR-5768.md` and `docs/DUAL-REVIEW-LOG.md`. I opened none of them. One `git fetch` took all branches; I opened no other review branch.

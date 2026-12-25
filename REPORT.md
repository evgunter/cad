# Review of PR 10916, lane A

Frozen head `a2ef64cabc`, merge base `743ae7862b`. Branch `shell/review-10916-a` (probes in `crates/sweep/tests/r16a/`, `crates/step-import/tests/r16a_omega.rs`).

## Verdict: APPROVE-WITH-FIXES

The reading is sound for two distinct edges. I found no body that it lets through that two distinct edges cross, and its refusals are true. Two claims fall as written. (1) A single edge that crosses itself is never read, so a self-crossing cavity is still served; main does the same, and nothing discloses it. (2) At mm size and ε = 1e-6, a few sound bodies that main serves are now refused, loudly. Neither blocks: one is old, the other is loud and narrow. No MAJOR.

## Findings

**MINOR 1. An edge is not read against itself, and the text says that a moved boundary is simple.**
`edges_apart.rs::edges_stand_apart` (pairs of distinct edges, `:125-126`); `shell.rs`, doc of `walls_cross`.
Input: a prism of height 3 whose outline includes one cubic B-spline edge with a neck of half-width 0.197, imported from STEP. At ε = 1e-3, `shell` with t = 0.2 and with t = 0.22 return `Ok`, and both cap outlines (one NURBS edge each) cross themselves twice, leaving a lens about 0.37 long at t = 0.22. `replace_face_offset` of that wall alone does the same.
Main serves the same bodies, so this is **not a regression**. At ε = 3e-4 the same shells refuse, because the wall's fit runs out (`WallReached`), so I have shown it only at ε = 1e-3. Tier 3 does not read NURBS edges and passes it.
"What it does not read" names only the carried hole; the PR's "Not covered" and README O4 do not name this either. `walls_cross` now rests on "every offset door has read the boundaries ... as simple", which is false here.
DEMONSTRATED (`r16a_omega`, head and main). Confidence: sure.

**MINOR 2. Sound mm-size bodies that main serves are refused at ε = 1e-6.**
`census/curved.rs::meet_off_joints`, reached from `edges_stand_apart`.
- *Simplest:* a frustum of radius 1e-4 (100 ε), t = 1e-5 (10 ε), closed or open: main `Ok`, head `MovedEdgesUnread`. It is a narrow pose: 0.5 ε and 2 ε neighbours (ε = 5e-7, 2e-6) answer alike on both.
- *Posts on a block, size about 1 mm:* seed 2027 (t = 5.6e-5), 2059 (t = 7.7e-5), 2074 (t = 1.54e-4). The pair is the post's upright seam (a line) and its rim circle, on the post's cylinder. They meet square at the one corner that they share. Seed 2059 still refuses at ε = 3e-7 and serves at 1e-7.
- *Revolved, open:* seeds 2005 and 2112 refuse `Escalated` where main serves.

That is 5 shells over 131 seeds of up to three thicknesses each. In all of them main's body looks sound by my sampler: no two edges come near except at shared corners. The cause I read for the posts: the new fallback past a shared corner needs a plane that holds both edges, and there is none on a cylinder. The sentence gives no way out: "could not be decided: the meeting reading of two edges did not settle: a residual the band cannot meter".
At ε = 1e-9 and 1.37e-12 I found no loss (configurations under claim 2).
DEMONSTRATED (`r16a_compare`, `r16a_round`; head and main). Confidence: sure of the refusals, likely that the bodies are sound.

**MINOR 3. The axial door's reading has no row, and the general door's has one.**
With the call taken out of `offset_axial.rs`, 201 `sweep` rows and 179 `topo` rows still pass. With it out of `offset_charts_staged`, the same rows pass, and only `shell_pipe_tee::a_seam_the_inset_moves_into_a_hole_refuses` goes red. The axial reading does real work: seed 2092 (revolved, mm size, ε = 1e-6) is served by main with a spiric edge crossing a line, and refused by head. Subset limits are under claim 9.
DEMONSTRATED. Confidence: sure for the rows run.

**MINOR 4. The random row cannot see the reading removed.**
`shell_flat_parts.rs:227`: without the planar reading, tier 3 refuses the same bodies `NotValid`, which the row accepts when the oracle sees a fault. So it passes with the reading gone (`no_planar`, seed 7). Only the fixed table row and the `verbs_shell` and `an_opened_face` rows hold it. DEMONSTRATED. Confidence: sure.

**NOTE 5. The face named can be the wrong one.**
`replace_face.rs::moved_edges_apart` (`:6200`) drops `EdgesMeet.face`, and `shell.rs::offending_face` (`:4749`) takes the first edge's `he_plus` face instead. In 2 of 27 curved refusals the named face does not hold the second edge: seed 185 names `1v1` where the shared face is `3v1`; seed 468 names `4v1` where it is `2v1`. DEMONSTRATED (`r16a_cure`). Confidence: sure.

**NOTE 6. "Tier 3 refuses that" holds only for a caller that finishes.**
A box with a square hole, wall x = 3 moved in by 1.5 with `replace_face_offset`: `Ok`, and the hole is outside the face (`RingOutsideOuter` when finished). At 0.7 it is `MovedEdgesMeet`. The limit is disclosed; that a public door returns the body is not. DEMONSTRATED (`r16a_hole_passed_whole`). Confidence: sure.

**NOTE 7. The five moved rows lose a measure.**
`OffsetsCross` gave both walls and the overlap. `MovedEdgesMeet` gives neither a face pair nor a size, so it says "thinner" but not by how much. BY-INSPECTION. Confidence: likely that it matters.

**NOTE 8. The body undersells the change.** "Main no longer serves a wrong body here" is right for the row's flat pose, but main does serve one through the axial door (seed 2092). DEMONSTRATED. Confidence: likely.

## The claims

1. **Fell**, by MINOR 1 only. For distinct edges it held: about 550 curved draws at ε = 1e-9 and about 150 flat seeds, with nothing served that met itself by a sampler (curved) or by the PR's oracle (flat). The sampler does see faults: without the general reading it flags seeds 6, 53, 74, 75, 145 and 151.
2. **Fell** at about 1 mm and ε = 1e-6: the frustum and seeds 2005, 2027, 2059, 2074, 2112 (MINOR 2). **Held** where I drew otherwise: size 1 at ε 1e-9 (about 550 seeds) and 1.37e-12 (124); 3.5 times that size, near 10 m, at 1e-9 (125) and 1e-6 (130); mm size at 1.37e-12 (125). I ran main on the seeds that head refuses. Seeds that ran out of a 20 s limit are not counted, and main ran out on one more (736).
3. **Held.** The row does go red: with the past-corner reading off, `loop_crossing_rows::a_corners_two_arcs_meeting_again` fails at `f64` and at `Interval`. It also fails if a shared corner is excused wholly. But the reading works only in a plane (MINOR 2).
4. **Held.** No silence found. At `Interval`, over 250 seeds, nothing served that `f64` refused as crossing. 97 arc prisms that `f64` serves are `Escalated` at `Interval`; the 14 that I tried on main are the same there. By inspection, an edge with no certified curve returns `OnlyJoined` and is left to the validator; I found no way to reach that.
5. **Held for distinct edges**, by inspection: every edge of a moved face, and every edge re-anchored at a moved corner, is in `written`. An edge against itself is outside it (MINOR 1).
6. **Held in the main.** 27 of 27 `MovedEdgesMeet` closed curved shells were cured by halving t. With the reading off, the refused bodies came back crossing or refused elsewhere, and none sound. The edges named are right; the face is not always (NOTE 5). Of the five rows: the recourse is as good, the measure is gone (NOTE 7).
7. **Held.** The dropped part is pairs of two unmoved edges, by inspection. With the draft's call removed, three `draft_plane_walls` rows go red. I did not compare sentences case by case.
8. **Held for order, fell for the premise.** Both callers (`moved_walls_cross`, `draft::faces_stand_apart`) read outlines first, but a self-crossing spline edge passes that reading.
9. **Partly held.** The oracle is independent and right in what I checked. 248 served shells were all sound, and no real fault was hidden among the served. Unjudged refusals with a sound cavity: 71 `OpenFaceRimNotExpressible`, 6 open `NotValid`, 5 `OpenFaceChartPartial`, 4 `WallClearance`, 1 `OpenFacesDisconnect` (87 of about 640 lines). The row can fail, but not for the reading's removal (MINOR 4). Mutants below.
10. **Held**, lightly: the moved oracle is the old one but for the corner solve, and `draft_fuzz` passes. I did not mutate the draft beyond removing its call, which `draft_fuzz` does not catch at seed 7.
11. **Held for what I timed** (see below). A long spline outline was not timed.

### Mutants

Rows run: 201 in `sweep` (shell, draft, `shell_flat_parts`, `verbs_shell::`, `an_opened_face`; without `interval`, `klein`, `tee`, `valid_bodies`) and 179 in `topo`, seed 7. All pass unmutated. The skipped rows were not run, but for four `shell_pipe_tee` rows.

| mutant | red |
|---|---|
| planar door does not ask | `sweep` 6 (table row, `verbs_shell` 3, `an_opened_face` 2) |
| axial door does not ask | **none** |
| general door does not ask | none in the subset; one `shell_pipe_tee` row |
| draft does not ask | `sweep` 3 (`draft_plane_walls`) |
| first face only | `sweep` 3 (`an_opened_face` 2, `a_bore_elsewhere...`) |
| one loop only | `sweep` 1 (`a_bore_elsewhere...`) |
| pairs of two loops only | `sweep` 8, `topo` 5 |
| shared corner excused wholly | `topo` 3, **`sweep` none** |
| undecided passed | `topo` 2 (the two-arcs row), **`sweep` none** |
| no-answer passed | **none** |
| past-corner reading off | `topo` 2 (the two-arcs row) |
| `corners_passed` off | `sweep` 2 |

So `MovedEdgesUnread` as a refusal, claim 4's second half, is held by no row that I ran.

### Cost

Same binary, reading on and off, not quiet, one run each (best of 3 for the door).

| part | offset door, on / off | shell, on / off |
|---|---|---|
| straight gear, 48 teeth (192-edge cap) | 187 / 77 ms | 11.4 / 11.4 s |
| plate, 64 square holes | 279 / 111 ms | 17.0 / 17.7 s |
| arc gear, 48 teeth | 2105 / 1761 ms | 24.0 / 21.6 s |

The pair reading grows with the square of a face's edges and is a small part of a shell.

## Deviations

Reported: the carried hole, the two curved walls, the renamed refusals, the runs not made. Silent: an edge against itself (MINOR 1); the loss at mm size (MINOR 2); a public door returns the carried hole (NOTE 6). The tracker row says that a cylinder or cone gets "the reading, the same one"; the past-corner part is asked only in a plane, so it is not quite the same.

## Rubric

- Idiom and structure: **4**. One reading replaces two copies, and four callers share it.
- Test quality: **3**. A strong oracle, but no row for the axial door or for the no-answer refusal.
- Doc and comment honesty: **3**. The body is candid about runs not made, but "simple" overstates what was read.

## Style

Exercised Q1 to Q8. Most important first.

1. **`replace_face.rs:6200`, `shell.rs:4749-4761`** (Q1, Q7). The reading finds the face, the mapping throws it away, and another function guesses it again from an edge's half-edge side. The guess can miss (NOTE 5). `an_opened_face_is_no_wall.rs:385` asserts the guessed face, so it passes by which side the edge happens to have. Probably a class: every arm of `offending_face` that starts from an edge. Confidence: sure. **Matters.**
2. **`edges_apart.rs:1`, `:14-19`** (Q5). The headline, "a moved face's boundary meets itself only at its corners", promises more than a pairwise reading of distinct edges. `walls_cross`'s doc and README O4 cite it as "simple". The list of what is not read was written by loop, not by edge. Confidence: sure. **Matters.**
3. **`shell_flat_parts.rs:219-234`** (Q3). The sorting of refusals into judged and unjudged is a hand-kept list with a catch-all of "judged". `NotValid` counts as a good refusal, so the row gets easier as the reading gets worse. The same shape may sit in the draft's row. Confidence: likely. **Matters.**
4. **`replace_face.rs:6215-6250`** (Q7). `corners_passed` recognises a passed corner by matching a certificate's refusal two enums deep, after the fact. If that certificate's shape changes, the sentence quietly goes back to a raw one. The general door has its own test for the same fact (`turned_over`), so there are two ways to one name. Confidence: likely.
5. **`census/curved.rs:813-845`** (Q7). `flat: Option<Vec3>` means three things: a plane's normal, "shares an end and no plane, so do not ask", and "any direction", for which a made-up z axis is passed. That last is right but reads as a mistake. Confidence: likely.
6. **`edges_apart.rs:138-143`** (Q7). The plane is looked for again for each pair, over both edges' faces, though the loop already stands on one face. Confidence: unsure.
7. **`.config/nextest.toml`** (Q2). The new rows are added to a hand-kept list with timings in comments, which nothing here renews. Confidence: unsure.
8. **`edges_apart.rs:17-19`** (Q4). "Tier 3 refuses that" is a premise about the caller, which the one-face door does not meet (NOTE 6). Confidence: sure.

## What I ran, and did not

Ran: the probes above on head and on main; the mutants; the PR's two new rows on head; the `f64` and `Interval` comparison. Did not: the workspace, clippy, the author's battery, the skipped slow rows under each mutant, a long spline outline's cost, or the flat row at higher effort. Some configurations used an earlier build of my probe binary, of the same kernel.

Two slips of mine. I pushed main's tip to my own review branch by mistake, and put it right with a merge commit and no force-push. I also started a bare `git fetch origin`, which would have brought in other branches. I stopped it before it wrote any ref: no other review branch was fetched or read.

Start 03:53:51 UTC, end 05:16:37 UTC, 2026-12-25. Tokens from my transcript, each message id once: input 186, output 91,745, cache write 416,210, cache read 22,758,198 (up to the commit of this report).

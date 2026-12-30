# Review of PR 12362, head 668765ea (merge base ead2af0c)

**Verdict: NOT-MERGEABLE-AS-IS.** The flat reading is sound: I could not get a wrong flat body out of it. Two things block:
the round walls of a body are no longer asked in a case where main asks them (silent wrong body), and the PR's
random row is red in about one run in seven.

Probes: `crates/sweep/review12362/`, `crates/step-import/review12362/` (own test targets `rev12362`, `rev12362_step`).
Mutants: `review/mutants.patch`, switched by `REV_MUT=<name>`; `REV_MUT=main` is main's gate put back.

## MAJOR

**M1. Two flat walls that were near, and whose moved boxes part, no longer have the round walls asked: a shell that main
refuses is served with a cavity that crosses itself.** `shell.rs`, `near_walls_part` (`passed_near |= !by_boxes`),
`in_plan.rs`, `Facing::boxes_part` and `Parted::ByBoxes`. DEMONSTRATED, sure.
- Input: a drum of radius 4, z -1 to 3, centre (1, 5); two arms out of its side, `[0,1]x[0,1.5]x[0,1]` and
  `[1.1,2.1]x[0,1.5]x[1.1,2]`; a round void (axis along z) of radius 2.9 at (1, 6), z 1.35 to 1.65, so its rim is 0.1
  from the drum's wall; wall t = 0.1, `f64`. Probe `a_void_beside_two_arms_of_a_drum`.
- Main (its own `shell.rs`, rebuilt, not only the mutant): `CavityCrosses`, the right answer. Head, unmutated: `Ok`,
  volume 26.43. Same with the rim at 0.15 (26.24). The rim's twin (r + t = 3.0 about y = 6) reaches y = 9.0 and the drum's twin
  stands at 8.9, so the cavity runs through itself, and the final validation does not catch it.
- With the second arm's foot at 0.9, main refuses `WallClearance` and head serves the same wrong body. There main's
  reason was wrong, but its refusal stood in front of the crossing, which is the argument of `CavityGate::asked`'s own doc.
- Cause: main asks wherever the operand's boxes, grown by `t`, overlap. Head asks only where the *moved* boxes overlap.
  A moved face draws back at a convex edge, so pairs with convex edges toward each other (two arms, two bosses, a post
  beside a peg) fall between the two. The PR body's item 4 ("in such a body every curved solid is asked") and the docs
  of `near_walls_part` and `CavityGate::asked` do not say this. The body's one admitted difference goes the other way.

**M2. `cut_blocks_shell_to_the_grids_volume` is red on right behaviour.** DEMONSTRATED, sure (the author knows of a part of it).
I judged its own draws a second time by `flat_parts`' polygon oracle. ε = 1e-9, 600 parts, 60 runs' worth of 12 served:
774 served, all sound; 0 sound ones refused; 9 refused that `has_room` calls roomy and the oracle calls unsound.
- The author's explanation holds: every such draw is `has_room`'s error. But they are not only `MovedEdgesMeet` (3): 6 are
  `WallClearance`. The smallest fixture is the PR's own cup: `flanged_cup(2.0, 0.7)` by 0.2 has `has_room` = true and
  must refuse. A replacement has to call that one unsound too. The oracle in `flat_parts` already gets all of them right.
- **A second cause, which a new judge will not fix.** At ε = 1e-6 (500 parts, 46 runs' worth) 3 sound parts refuse in band:
  2 `Escalated`, and one `WallClearance` 0.7 µm short of deciding. The row excuses neither. That is about one run in 15.

## MINOR

**m1. No test holds the new half of the cavity question.** `slots::a_round_pocket_beside_a_flanges_foot_shells` says that
its round walls "are asked whether they cross", but only checks shells that pass. Mutant `asked_air_only` (ask only for
pairs across air, not for faces side by side) leaves all 19 rows of the three suites green, and serves a wrong body:
a turned cup, foot at 1.99, floor at 2.0, with a round void whose rim is 0.1 or 0.15 from the wall, t = 0.1
(`a_void_beside_a_flanged_cup`). Head refuses it `CavityCrosses`. DEMONSTRATED, sure. This is a ready fixture.

**m2. The crate already has this reading, twice.** `census/in_plane.rs` (`apart_in_plane`, "`B` on `P`"): two planar faces in one
plane are apart where every edge pair is and a point of every loop is `Out` of the other, by the proof in
`one_carrier`. That is `Facing::parted`. `census::planar_interiors_meet` asks what `Facing::over` asks. The new
module names neither, nor says why it needs its own. What is new is the projection along a normal and the halving of
curves. BY-INSPECTION, sure of the parallel, unsure how much can be shared.

**m3. `Piece` states an edge's region a second time**, against DESIGN `[one-way.places]` ("The region ... an edge ... can occupy: its
cover") and `cover.rs` ("topo's one reading", "none matches on the carrier's kind"). It matches on `Curve3::Line`, takes
`carrier.cover_over` without hulling in the end vertices (which stand on the carrier only to its residual), and reads
an uncertified edge as its chord, where `edge_cover` says that such a chord "is not a bound". I found no input that this
turns: a finished cavity has none uncertified. `cover_over` is also called without the `cover-reader:` note its
neighbours carry. BY-INSPECTION, sure of the duplicate, unsure of any effect.

**m4. What the PR says of `ChartSenseMixed` is wrong.** The body and the note added to
`shell-refuses-a-finished-body-wearing-one-chart-both-ways` say that a floor exactly level with the foot, "both faces from one cut each,
is such a body, and refuses". The PR's own row at foot = 1.0 is that body and shells, and so do my level pockets, up to 8x8.
In every one of the 540 such refusals whose cause I tallied (three ε, three sizes), the oracle finds a corner whose moved
planes do not concur: the slot comes out at the foot. So these are the four-plane corner of the *other* row
(`a-corner-of-four-flat-faces-...`), and closing this row would only change their error. The evidence for raising its P3
should go to that one. The excuse hides no sound part that I could find. DEMONSTRATED, sure for these draws.

**m5. A test's expectation was loosened without a word in the body.** `shell5_r1_probes.rs`, S-bend: it pinned the gap (0.2) and the two
risers by name. It now takes any `MovedEdgesMeet`. The refusal is right, but it no longer names the thin wall or a figure.
This is common: of main's `WallClearance` refusals in 3480 random shells, 204 are now `MovedCornersPass` and 34 `MovedEdgesMeet`.
All are true refusals and all lose "gap and need". The body says of the operand's refusals only that they keep their words.
DEMONSTRATED, sure.

**m6. No row holds the corner reading.** Mutants `no_corners`, `no_corner_a`, `no_corner_b` leave every row green and change none of
1290 random shells. I think that it is a backstop: for one moved face to lie wholly inside another, some other pair is already too
near and shown so. The doc presents it as half of the proof. Say that it is a backstop, or pin it. `no_climb` (the projection onto the
second plane left out) also lives. DEMONSTRATED that they live; the reason is argued, unsure.

## NOTE

- n1. The words at a neck can be false, as on main: `flanged_cup(2.0, 0.7)` by 0.2 says "face each other across 0 m of material". The two
  named faces stand in one plane, and no material is between them. The body discloses which pair is named, not that the sentence is untrue.
- n2. The one-in-ten floor did not flake: 0 of 147 runs' worth at the three tolerances in millimetres (3 unbuilt of 1550 parts). It is still an
  anti-vacuity floor on a seed that varies, which implementer-discipline section 8 rules out. On parts of 6 µm, 5 of 18 would fail.
- n3. `shell_flat_parts` excuses a `WallClearance` by a tilt of 1e-9. One sound part of 700 of mine met it (gap 0.268, need 0.188), as the row filed says.

## The claims

1. **Held**, and the framing is better than the argument given. A pass shows the two moved faces' *projections* along one normal disjoint, so
   they are disjoint in space whatever the tilt. "Parallel planes meet only where they are one" is not needed for a near pair.
   3480 random shells (floors tilted 1e-10 to 0.2, 0 to 2 faces opened): no wrong body. With the gate removed (`near_out`)
   1290 still give none, only other words: `moved_walls_cross` catches them. It fell for round walls beside such a pair (M1).
2. **Held.** An outer corner of each outside the other is enough for connected faces with disjoint outlines, holes included. Ring in ring, disc in
   ring, off-centre circles of 2 and 3 arcs, 42 shells to closed forms. Conics and splines: only arcs were run. A face with
   no edge refuses (`outlines` is `None`).
3. **Held for refusing**, partly for words (m5, n1).
4. **Fell in the other direction** (M1). No loss found: of the same 3480 shells main serves none that head refuses, and head serves 108 more, all
   sound; likewise 1750 at 1e-6, and 44 shells of imported files. I did not find the acute-corner kind, though the draws have acute corners. Cost: 8x8
   level pockets, 17.8 s against 17.4 s in a dev build.
5. **Held.** Turned bodies, one or two opened faces (level ones among them) and voids agree with the oracle.
6. **Fell** as M2. The seed varies. `flat_parts` is independent: it solves corners from planes and reads winding numbers, nothing of `in_plan`.
7. One probe is only reworded and true. The S-bend's expectation was moved to fit (m5); the new refusal is right.
8. See the table.
9. **Held**: cut blocks at 1e-9, 1e-6, 1.37e-12, at 6 µm and at 360 m; layered parts at the three ε; cups read back from STEP to the closed form. At 6 µm
   9 sound parts of 251 refuse, 8 of them in band.
10. **Fell** (m2, m3).

| mutant | the three suites (19 rows) |
|---|---|
| near pairs not read; touch passes | red (S5 voids, the cup) |
| doubt passes | **lives** at three fixed seeds; its one red was at a random seed, the row's own flake as likely |
| edges left out; operand read in place of the cavity | red (S5 voids alone) |
| corners left out, both or either | **lives** |
| no climb onto the second plane | **lives** |
| `over` never, or one direction only | red (a thin wall beside a slot) |
| cavity not asked | red (the two rows beside a slot) |
| cavity asked across air only | **lives**, and serves a wrong body (m1) |

## Deviations
Reported: the admitted slower kind; which pair is named; touches refuse. Silent: M1; the S-bend row (m5); the change of error kind (m5).

## Rubric
- Idiom and structure: 2. A clean module, but a third reading of coplanar faces and a second one of an edge's region (m2, m3).
- Test quality: 2. Volumes come from an independent grid, but the random row is red on right behaviour and the new cavity question is unpinned (M2, m1).
- Doc and comment honesty: 3. Limits are stated, but the docs say that every such body is asked, and the chart note is wrong (M1, m4).

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **The ones that matter most are 1, 2 and 3.**

1. **Q1, sure.** `in_plan.rs` `Facing` beside `census/in_plane.rs` and `planar_interiors_meet`: names one letter apart, the same edges-then-points argument,
   its own proof text. See m2. Probably a class: `edges_apart.rs` `Reach::apart` and `draft.rs` `rings_nest` are further cuts of the same two steps.
2. **Q7, sure.** `Parted::ByBoxes` / `ByFaces` is evidence about a proof that `near_walls_part` turns into policy (whom to ask). That is how M1 got
   in: a proof that got easier switched a check off.
3. **Q1, likely.** Boxes in plan are now read three ways: `PlanarFace::box_u/box_v` with `footprints_may_overlap`, `Outline::reach` with `Facing::apart`,
   and `boxes_part`. The first is now only a filter before `over`, in the same frame as the others.
4. **Q7, likely.** `Near::too_near: Option<..>` means "across air" when `None`, and `refused` panics on it. Two variants would say it.
5. **Q2, sure.** `near_walls_part`'s doc is longer than its body and argues for other gates (`moved_walls_cross`, inside-out walls). Its parallel-planes
   argument is not what makes a pass sound (claim 1).
6. **Q4, sure.** `r1p3_diagonal_voids_refuse_at_the_grown_footprint_gate`: nothing is grown any more. The comments keep "(R1's row; written when ...)" history.
7. **Q7, unsure.** `Answer for Parted` maps "by boxes" to Positive and "by faces" to Zero. Zero reads as a coincidence everywhere else.
8. **Q3, likely.** `too_near("a neck of 0.3")` asserts only `gap < needed`, which 0 meets. The figure it gets is 0, not 0.3.
9. **Q1, unsure.** `Piece` halves arcs as `shell.rs` `ArcPiece` does, with another bound and another budget.

## Executed, not executed
Ran, all in dev builds: the probes above on head, and with main's gate; M1 also on head's and main's own sources; 13 mutants against `a_slots_air_is_no_wall`,
`shell5_r1_probes` and `shell_flat_parts` (copies, in my target); head's suites green at effort 2. Not run: topo's unit tests, the whole `sweep` battery, clippy and
the lints, `Interval` and `Sym`, the release cost table, spline edges between flat faces, a hand-written file of one-vertex circles (imported files with
closed edges did shell). `eccentric` at 300 m did not build, so round parts of that size are not covered.

The coordinator sent the author's own finding on `has_room` while I worked; M2 confirms and widens it. I opened nothing under the isolated paths.

Start 03:46 UTC, end 05:02 UTC, 2026-12-30. Tokens: input missing, output missing, cache write missing, cache read missing.

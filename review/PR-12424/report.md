# Review of PR 12424

**Verdict at 1f285a20d72: APPROVE.** Both MAJORs are cured, and the merge with
main reads clean. Lofts at the three ε are identical to main. The PR merged while the last
draws ran.

The first round read 30db5ab17d2 against its merge base 7be8f2974de, and its
findings are below as they stood then. The second round is this section.

## Second round: the cure (916beff8908) and the join (1f285a20d72)

**The cure of M2.** A cone's apex on a cylinder or on another cone, in random
poses, both operand orders, the sphere 3e-7 m to 0.1 m inside or outside the
apex, in half of them running along one of its arcs (`r12424_cube.rs`).

- On 1f285a20d72, with the apex on the partner or up to some centimetres off it:

  | ε | reads | carried, main / head | gained | lost | desyncs, main / head |
  |---|---|---|---|---|---|
  | 1e-9 | 1,200 | 397 / 683 | 288 | 2 | 354 / 32 |
  | 1e-6 | 1,800 | 298 / 567 | 269 | 0 | 258 / 8 |
  | 1.37e-12 | 1,556 | 772 / 990 | 220 | 2 | 268 / 22 |

- With the apex on the partner, none is lost. The four lost reads are two poses
  with the apex slightly off it (next note).
- Each end is on the sphere or at the apex, to 4ε, and nothing sampled inside the
  ball is missed. A carrier doubles back in six reads at 1e-9, with the same
  answer on main.
- Where both carry, the cost is main's. Some gained poses, with the apex about
  1e-5 m outside, are slow: 7 to 18 s a read at 1e-9, and 70 to 90 s at 1.37e-12
  (`kk 26 1 1 0 1`), where main refuses in 2.5 s. Main takes as long on such a pose
  that it carries (`kc 44 1 1 0 1`).

**NOTE, an apex slightly off the partner.** Two sections that main carries refuse
`TubeProbeSilent`, in both orders: `r12424_cube kc 48 1 1 0 2` at 1e-9 (the apex
3.8e-6 m off, 1 mm outside the ball) and `kc 68 1 1 0 2` at 1.37e-12 (3.3e-9 m off,
0.2 mm outside). Of 90 poses around the first the head loses none and gains one,
where main gives the same refusal (`R_OFF=-3.8e-6 R_DEP=-1.4e-3`). Of 48 around the second, both trees carry the
same 16 and refuse the same 32, five of them `TubeProbeSilent`. Such an apex is no node, so the cure's graded steps do not reach it. I did not trace the probe.

**NOTE, the cube's entry is held against the sphere before it is settled**
(`NodeExit::meets`). A chord outside the ball whose arc is inside would end a
branch off the sphere. In 200 reads at 1e-6 the two sides never disagreed, and 600
draws aimed at it refuse earlier, by name. I have no pose for it.

**m2 has poses.** Grazes of about 1e-6 m and less answer `Desync("a listed cut
end lies on a closed branch")` (`r12424_draw kc 5013 1 1 0 1e-6`, and 5014). In
the full set at 1e-9, 1,588 reads 1e-6 to 1e-4 m from grazing, main carries 1,399
and the head 1,421, with 0 lost. This desync goes from 39 to 67, and none of the
28 more is a pose that main carries. A smaller set down to 1e-8 m (336 reads)
also lost none. It refuses and is never silent, since a listed cut end has to fall on a
branch's end.

**On main as well.** Three poses, `r12424_draw cc 5021 1 1 0 1e-6` (two
cylinders), `kc 5035 1 1 0 1e-5` and `kk 5078 1 1 0 1e-5`, panic on both trees
on the debug coverage check of the march: a meeting inside the ball lies in no found branch's tube. Release builds keep debug
assertions, so they panic too.

**Mutants of the cure** (1f285a20d72, ε 1e-9; `delta-mutants.diff`), against the
51 unit tests of `ssi::march` and the 43 integration rows that name an apex, a
node or a crossing tangency. All are green unmutated.

| n | mutant | result |
|---|---|---|
| 31 | an apex outside the region still ends a branch | red, `an_apex_past_the_regions_sphere_ends_no_branch` |
| 32 | the chord is not held against the sphere at the cube's face | green |
| 33 | no graded step beside an unlisted apex | red, the same row |
| 34 | the entry, once settled, is not held against the sphere | green |
| 35 | the first cube listed, for the first along the chord | green |
| 36 | samples in an unlisted cube halve, as in a listed one | red, the same row |
| 37 | those samples are not held against the sphere | red, the same row |

**NOTE.** 32, 34 and 35 have no row. On 800 apex reads at 1e-9 and 1e-6 each
alone changes nothing. 32 and 34 together end a branch off the sphere, by 1e-6 to
3e-5 m, in 6 reads, and nothing refuses. So one of the two checks is needed, and
no row holds it. Poses for a row, at 1e-9: `r12424_cube kc 28 1 1 0 1`,
`kk 27 1 1 0 1`, `kk 39 1 1 0 1`. I have no pose for 35.

**The join.** In each conflict main's new names are kept and the open end's text
stays deleted. In `march.rs` the other side changes an error's name alone.

**Lofts** (`r12424_loft.rs`, 7be8f2974de against 916beff8908). Asked for after the
first round, which had not drawn a spline wall. Polygon and bulged sections, of
degree 1 and 2, turned and tapered, against boxes, rods, frustums, balls and
each other. No sketch segment is a spline, so an extruded or revolved spline
profile cannot be built.

| ε | results, same of compared | Booleans built / refused | time, main / head |
|---|---|---|---|
| 1e-9 (36 pairs) | 504 of 504 | 140 / 4 | 2,040 s / 2,032 s |
| 1e-6 (36 pairs) | 442 of 442 | 116 / 28 | 906 s / 914 s |
| 1.37e-12 (36 pairs) | 504 of 504 | 140 / 4 | 9,031 s / 9,081 s |

"Same" is verdict, counts and volume to 1e-7, over union, intersection,
difference, swapped union, three offsets of flat faces and a STEP round trip.

- Volumes at 1e-9 and 1.37e-12: S+I = vol(A) and U-S = vol(B) in all 70 cases
  of each, to 3e-6.
- At 1e-6, 36 of 58 miss 1e-5, by up to 0.5 %, on both trees alike. In the four
  worst draws each identity holds within the kernel's own volume intervals. The
  other misses were not checked that way.
- Most STEP round trips refuse (84 of 105 at 1e-9), alike on both trees, for the
  most part `NotYetSupported`. So reading a spline back is covered thinly.

# First round: 30db5ab17d2

Verdict then: APPROVE-WITH-FIXES.

## MAJOR

**M1. Two tests are red at `CAD_TOLERANCE_EPS=1e-6`, on pins that the merge left
stale.** (claim 5; sure: both run) In both the new answer looks right and the
pin is what is wrong.

- `crates/geom-brep/tests/cone_pair_section.rs:3766`,
  `a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc`. The 0.86 bite, the
  0.88279 bite, its two motions and the oblique rod all carry now, and the head
  pins them `READ`. Main had already re-pinned 0.86 as carried (502d154557a).
  The merge took the branch's older pins, so a re-pin of main's was lost.
- `crates/step-import/tests/tier_gate.rs:345`,
  `every_corpus_import_passes_the_shared_gate`. `gripper_trigger.step` at 1e-6 is
  pinned to "has gone past the edge's own end is undecided", a text that this PR
  deletes. It now refuses with "entity #422: a LINE edge whose end projects at or
  before its start", as it does at 1e-9 and at 1.37e-12. The gate passes at those
  two. Stale with it: the constant (`:415`), the comment above the cell
  (`:340-343`), and the same text tolerated in `tests/common/mod.rs:175`.

**M2. A cone's apex that lies on the partner, slightly outside the region's ball,
makes a section refuse that main carries.** (claims 2 and 4; sure) 12 of 594
poses (`r12424_node.rs`): 7 at 1e-9, 1 at 1e-6, 4 at 1.37e-12. Eleven answer
`Desync("a march ended a branch at a node the section does not list")`, and one
`TubeProbeSilent`. One pose is gained. The apex is 1 to 3 mm outside at 1e-9,
30 mm at 1e-6 and 0.03 to 0.3 mm at 1.37e-12, on surfaces of about half a metre.

- Cause, by mutant at 1e-9. `BallExit::reads_at` is always true
  (`ssi/march.rs`), so a march steps on past the sphere, and `NodeExit` asks for
  the node's cube before it asks the ball. The march therefore ends at a node
  that lies outside the region, and the section does not list that node. Put
  `reads_at` back to "inside" (mutant 3) and 6 of the 7 carry again. Ignore a
  node's entry where the entry point is outside the ball (mutant 20) and the same
  6 carry, with 7 more that main refuses. The `TubeProbeSilent` pose answers to
  neither, and I did not find its cause.
- Main has the same desync with the apex nearer the ball. This PR widens it.
- No solid that I tried reaches it. 192 Booleans of a frustum cut short of its
  apex with a rod through that apex (`r12424_apex.rs`, 1e-9 and 1e-6) give main's
  verdict, counts and volume. Three refuse on both trees, for another reason.

## MINOR

- **m1.** README C5 (`crates/geom-brep/README.md:278-283`) says that a cut branch
  ends at the ball "wherever the march's steps happened to land". M2 contradicts
  it: a step that lands beyond the ball in a node's cube ends at the node. (sure)
- **m2.** `BallExit::after_step` reads only the step's end, so a section that
  leaves the ball and comes back within one step is not seen to leave. It should
  surface as a desync, since the section's own components are matched one to one
  with the branches. None of my grazing draws produced one. (likely)
- **m3.** `march_both` calls a branch `Closed` when the backward march closes,
  although the forward one was cut (`ssi/march.rs:2729-2741`). The matching
  should refuse it downstream. I have no input that reaches it. (unsure)
- **m4.** `MarchShortOfFit` says that a midpoint settled "outside the domain (a
  wall's rectangle, a region's ball)" (`ssi.rs:760-775`). `refine.rs`'s `halve`
  tests the search cube, which is the ball's box widened by 1.01 (`ssi.rs:2588`).
  A midpoint outside the ball and inside that cube is not counted. (likely)

## NOTE

- **n1.** `a_drilled_rod_read_back_shells` passes at 1e-9 and 1e-6, all three
  rows. `work/importgate/main-red-a-drilled-rod-read-back-refuses-its-import-at-1e-6.md`
  has it red on main, so that row can close with this PR. I did not run main's.
- **n2.** `sphere_torus_ssi::the_teapots_handle_meets_each_belly_sphere…` stands
  down at 1e-6, where main asserted it. It is filed in
  `work/ssi/a-sphere-torus-section-is-read-over-the-spheres-ball-where-the-torus-is-smaller.md`.
  So one direct sphere and torus read is lost at that ε, knowingly.
- **n3.** `a_short_arc_in_a_long_arcs_end_box_is_traced` is removed. I found no
  other row that asserts that guarantee end to end. Pairs cut by a region still
  use that lane. (likely)
- **n4.** In the body draws, one STEP read-back at 1e-6 trades a `SectionExit`
  refusal for a `Meeting` one (draw 17, scale 0.05).

## The claims

1. **The search is complete**: not falsified. 3,040 random reads of cut pairs
   (cylinder and cylinder, cone and cylinder, cone and cone; bites down to
   grazing) give no missed component against an independent sampling.
2. **Ends**: falsified at a node by M2. Elsewhere every end of those reads is on
   the locus and on the sphere.
3. **Pose**: not falsified. Draws were turned, scaled by 0.01 and 0.05, moved 300
   away, and had their operands swapped. The swap asymmetries I saw are on main.
4. **No answer lost**: falsified for sections by M2, and not for bodies.
   - Cut pairs: 0 lost of 3,040, 94 gained, 1 refusal changed.
   - Ball and ring pairs: 864 of 864 identical (three ε, three placements).
   - Random bodies: 2,232 results compared (union, intersection, difference,
     swapped union, each then shelled, filleted and read back from STEP). 0 lost,
     25 gained, 1 refusal changed, and the rest equal in counts and volume.
   - Volumes, in closed form: S+I is the volume of A, and U−S that of B, in all
     382 identities on the head, to 2e-7 (474 on main). Each gained STEP solid
     has its source's counts and its volume to 2e-7.
5. **The merge**: M1 is the one loss found. The other conflicted files read as
   coherent against both parents.
6. **`holds` and `reads_at`**: no caller found using one for the other, by
   reading. M2 is a consequence of `reads_at`, and not a misuse.
7. **Cost**: no change. The body draws took 9,023 s on main and 9,024 s on the
   head, with a median ratio of 0.99 per operation. One draw was run on both trees
   side by side, twice: 35.8 s and 35.9 s of CPU time.

## Mutants

At 30db5ab17d2, ε 1e-9. The unit tests are those of `ssi::march`, `ending_tests`,
`refine`, `pose`, `section` and `held_tests` (93, green unmutated). The
integration rows are `cylinder_pair_section`, `cone_pair_section`, `m5_pr7_ssi`
and `ssi_limb3_one_arc` (187). Only mutants 2 and 5 ran all 187. I stopped the
others to free the machine for the lofts, so "no red" there covers only the rows
that had run.

| n | mutant | unit tests | integration rows |
|---|---|---|---|
| 1 | the ball's inside test late by 1e-3 R | red, 4 | red, 3 (132 passed) |
| 2 | keep the overshooting state as the end | red, 1 | red, 4 of 187 |
| 3 | `reads_at` is "inside" (main's rule) | red, 1 | no red, 182 passed |
| 4 | no check of a seed against the ball | red, 1 | no red, 110 passed |
| 5 | no fallback for a seed that settles over a side | red, 1 | green, all 187 |
| 6 | `BallExit` for every cylinder pair | green | the 26 of `cylinder_pair_section` green |
| 7 | `HeldExit` for every cylinder pair | green | red, 6 of `cylinder_pair_section` |
| 8 | push the crossing without `close_at` | red, 1 | no red, 182 passed |
| 10 | 6 bisections for 32 | red, 2 | not run |
| 11 | a certain failed settle always reads as outside | red, 1 | not run |
| 12 | the searched cube at 0.9 of the ball | red, 1 | not run |
| 13 | `NodeExit::reads_at` does not ask the cube | green | the 62 of `cone_pair_section` green |
| 20 | a node's entry past the ball is ignored | green | not run |

So 6, 13 and 20 have no row known to go red. 13 is a check that no test I ran
holds (NOTE). 20 is no fault: it is half of the cure that M2 needed.

Mutant 3 cures most of M2 and is red, so the fix is not simply main's rule again.

## Style

Q1 to Q8 were exercised on the files of the diff. The first two matter most.

- **s1 (Q4, sure). Words for the slab outlived it.** `ssi/certify.rs:2781-2864`,
  `3990-4078`, `4917` and `5203-5284` name a `slab`, as do
  `one_arc.rs:16, 1788, 1893-1922` and `refine.rs:1682`. The mutant site
  `slab-miss-is-outside` (`march.rs:216, 2658`) and the comment at
  `march.rs:3787-3789` do too. What is searched now is the ball's cube, so a
  reader looks for a slab that the PR removed.
- **s2 (Q4, sure). Rows cite a deleted decision as live.** `BranchOpenEnd` or
  `ssi_branch_open_end` is named by `docs/K-REPORT.md:1740`,
  `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md:222`,
  `work/shell/shell-region-ladder-may-have-only-the-sweeps-cuts-left.md:16` and
  three `work/sectcone` rows. The K-REPORT line is a dated snapshot, so it may
  be meant to stay.
- **s3 (Q4, sure). A tracked row names a test by its old name.**
  `work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md:16`
  lists `a_far_quadric_pair_outside_the_box_refuses_by_its_step_budget` as red.
  The PR renamed it `…_by_its_steps` and made it accept either refusal
  (`tests/m5_pr7_ssi.rs:3059`). The row's list is wrong by one.
- **s4 (Q3, likely).** That same test now accepts `StepBudget` or an escalated
  `StepProgress`. It no longer says which limit stops the march, so a change from
  one to the other passes unseen.
- **s5 (Q1, sure; on main already).** `NodeExit`'s entry is, in its own words, "a
  copy of the chart lane's `super::ends::Ends::enter`" (`march.rs:1376`). M2 is in
  the one that this PR feeds new states to.
- **s6 (Q5, likely).** `topo`'s `march_in_band` (`offset_derive.rs:218`, used at
  `replace_face.rs:6837`) was written for a refusal that the march no longer
  gives. `work/shell/shell-region-ladder-may-have-only-the-sweeps-cuts-left.md`
  tracks it.
- **s7 (Q2, unsure).** That `reads_at` answers for where the residual is read, and
  `holds` for the domain, is carried by comments and by call order. Nothing in the
  types stops an exit from ending a march at a place where `holds` is false, which
  is M2's shape.

Q6: the deviation found, n2, is filed. Q7 and Q8 gave nothing beyond the above.

## Not covered

- Lofts: no spline profile extruded or revolved (none can be built), no `shell`
  of a loft (too slow to draw), and few STEP round trips that come back.
- Second round: the analytic bodies were not redrawn at the cured head, beyond
  the apex solids and the drilled rod.
- Offsets beyond `shell`, fillets beyond one rim for each body, and tori cut by a
  region.
- At 1.37e-12 the random cut-pair draws are partial: some of cylinder and
  cylinder, none with a cone outside M2's probe. The body draws there, and those
  300 from the origin, had not all finished at the head.
- Main's own run of the drilled-rod rows, and the suites that the author runs
  (geom-brep at the other ε, topo, sweep).
- One early batch of my draws was stopped by a time limit. Its partial files are
  not counted.
- The cause of M2's one `TubeProbeSilent` pose.

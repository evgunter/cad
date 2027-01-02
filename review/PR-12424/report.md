# Review of PR 12424 (head 30db5ab17d2, merge base 7be8f2974de)

**Verdict: APPROVE-WITH-FIXES.** Both MAJORs are to be fixed in this PR: two
tests are red at ε 1e-6, and twelve sections that main carries refuse. No wrong
answer was found, and no solid body that main builds is lost.

Every number below is from release builds of the merge base and the head.
Probes are in `probes/`, and `probes/switchable-mutants.diff` holds the mutants
(`R_MUT=n`).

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

Run against the unit tests of `ssi::march`, `ending_tests`, `refine`, `pose`,
`section` and `held_tests` (93 tests, all green unmutated). `cylinder_pair_section`,
`cone_pair_section`, `m5_pr7_ssi` and `ssi_limb3_one_arc` are still running.

| n | mutant | unit tests |
|---|---|---|
| 1 | the ball's inside test late by 1e-3 R | red, 4 |
| 2 | keep the overshooting state as the end | red, `a_branch_ends_at_the_regions_sphere_wherever_a_step_lands` |
| 3 | `reads_at` is "inside" (main's rule) | red, `a_state_just_short_of_the_sphere_steps_over_it` |
| 4 | no check of a seed against the ball | red, `a_seed_that_settles_outside_the_region_is_no_branch` |
| 5 | no fallback for a seed that settles over a side | red, `a_seed_on_the_locus_that_settles_over_a_side_is_marched_where_it_stands` |
| 6 | `BallExit` for every cylinder pair | green here; integration rows pending |
| 7, 8, 10, 11, 12, 13, 20 | see the diff | pending |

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

- Spline walls were not drawn. The exits' change does not touch theirs, by
  reading only.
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

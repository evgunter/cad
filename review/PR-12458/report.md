# Review of PR 12458

**Verdict: APPROVE.** No MAJOR, one MINOR (a row to file), notes.

Read and run at f171412cae6 against its base b1354fb3ccb. The head has since moved to
53f7f8c46fa, which only merges main: the one conflict is a row's frontmatter, and
main changes nothing in `march.rs` and nothing in `march_cone_ruled`. I ran
nothing on the merge. All runs are release builds on a shared machine, so times are rough.

## Findings

**MINOR. The closed row leaves a case that no row holds: the apex inside the ball.**
`a-section-that-passes-a-cones-apex-within-microns-refuses-in-scattered-poses` is
titled and closed for an apex just outside the ball. Its two poses are carried, and its
title is met. With the apex inside the ball and a little off the partner, a section
still refuses `TubeProbeSilent` here and there, on main as well: at 1e-9
`kc 18`, `kc 84`, `kc 9` (`1 1 0 2`; apex 4e-8 to 2e-7 m off), at 1.37e-12
`kk 29 1 1 0 2` (2.5e-8 m off). Of the apex draws' reads this is 30, and 80 more have
the apex outside, 73 of those within 1e-6 m of the sphere. File a row for what is
left, with these poses.

**NOTE. Four of the change's choices have no row.** The floor (`least`), `CUT_GRADE`
at 4, the leaving out of a listed apex, and the two questions' absence: see the
mutants. The last is as it should be. The floor's reason (an apex clear of the partner
by little more than the band) has no pose that shows it, mine included.

**NOTE. What the rule covers.** `march_cone_ruled` alone holds `Apexes`, so it is a cone
with a cylinder, a sphere or a cone. A cone with a torus is marched on charts, without it. The
body's "a cone and another wall" and "every such apex" read wider.

## What was asked

**1. The apex draws.** Both orders of the operands; the apex on the partner or off it,
the sphere 3e-7 m to 0.1 m from it (`probes/r12458_cube.rs`, `kc` and `kk`, modes 0, 1, 2).

| ε | reads | carried, main / head | gained | lost | desyncs, main / head | over 10 s, main / head | time where both carry |
|---|---|---|---|---|---|---|---|
| 1e-9 | 1,794 | 1,038 / 1,048 | 10 | 0 | 34 / 34 | 45 / 45 | 2,884 s / 2,804 s |
| 1e-6 | 1,516 | 455 / 455 | 0 | 0 | 8 / 8 | 0 / 0 | 231 s / 236 s |
| 1.37e-12 | 1,476 | 871 / 875 | 4 | 0 | 24 / 24 | 127 / 119 | 5,996 s / 5,897 s |

- This is 4,786 reads, the same kind of draw as the 4,556 of PR 12424 and not the same list.
- No carried section has an end off the sphere and the apex, a point off a surface, or a
  piece missing or extra. A carrier doubles back in nine reads at 1e-9, in the same nine on main.
- The two poses that PR 12424 lost are carried in both orders: `kc 48 1 1 0 2` at 1e-9 and
  `kc 68 1 1 0 2` at 1.37e-12. The second takes 17 to 20 s, where main refuses in 1.4 s.
- The slowest reads are the same poses on both trees, 109 s and 108 s at the worst
  (`kk 26 1 1 0 1`, 1.37e-12). Six reads refuse on both with another reason.

A cone and a sphere take the same march, and the earlier draws had none (`ks`, mode 2).
None is cut by the ball here: every carried section is held whole.

| ε | reads | carried, main and head | lost | time, main / head |
|---|---|---|---|---|
| 1e-9 | 200 | 84 | 0 | 1,055 s / 171 s |
| 1e-6 | 200 | 135 | 0 | 99 s / 91 s |
| 1.37e-12 | 156 | 20 | 0 | 799 s / 184 s |

Main's extra time is in poses that both refuse: `ks 1` spends its step budget in 261 s
on main, and refuses in 0.6 s here.

**2. The two questions taken out.** The theory holds in everything I drew: the settled
entry is needed, and it is enough.

- Without it (34) branches end 1e-6 to 3e-5 m off the sphere, in `kc 28`, `kk 27` and
  `kk 39` (`1 1 0 1`, 1e-9). With the chord's question back (32), or the cube's in
  `reads_at` (38), those poses read as on the head. I ran these mutants on those poses
  and the tests only; the body's 650 poses at each of two ε are the author's.
- By reading, one difference is left. Where Newton does not settle at the cube's face and the chord
  had already crossed the sphere, main cuts the branch and the head refuses by name.
  No draw shows it, and the refusal is not silent.

**3. The floor, and the apex where branches end.** Neither leaves the scattered poses
refusing.

- At 1e-9, 20 poses further off the partner (1e-8 to 1e-5 m) lose nothing. Most refusals
  below 1e-6 m are of the section's own read, before the march, as on main.
- The `TubeProbeSilent` poses that I tried refuse the same with the floor at zero (39) and
  with the grade at 2 (41). `ks 32` does also with the floor fifty times higher (40), and so does
  `ks 74`, which refuses `StepProgress`.
- On 320 reads with the apex on the partner and 3e-8 to 1e-4 m outside, at 1e-9 and 1e-6,
  39, 40 and the grading out (33) all read as the head.
- Listed apexes graded too (42) leaves every test green. I did not draw it.

**4. Thousands of spans.** Main does the same. `kk 26 1 1 0 1`, control points of
the arc nearest the apex:

| ball short of the apex by | 1e-9 | 1.37e-12 |
|---|---|---|
| 1e-3 m | 153 | 410 |
| 1e-4 m | 333 | 827 |
| 3e-5 m | 774 | 3,151 |
| 8e-6 m | 794 | 3,958 |
| 2e-6 m | desync | 3,976 |
| 5e-7 m | refused at the read | refused, tube certificate |

Every count is the same on main and the head, and so is every refusal. With the grading out I ran
two of them (1e-4 m at 1e-9, 3e-5 m at 1.37e-12), which also count the same. In this pose
the count levels off near 4,000 and then the section refuses, so it does not run away.
That is one pose, and I did not trace what stops it. The row's "grows faster"
holds down to 3e-5 m only, and its table could say that it levels off. The row's facts otherwise match mine.

**5. Cost far from an apex.** None. 1,200 reads with the apex 0.05 to 0.3 m off the partner
and the ball ending 0.03 to 0.5 m short of it are identical to main, to the
last bit of the sampled sums and in the number of control points.

## Mutants

On f171412cae6 at ε 1e-9 (`probes/mutants.diff`), against the 52 unit tests of
`ssi::march` and the 154 integration rows named for an apex or in `cone_pair_section`.
All are green unmutated, at 1e-9, 1e-6 and 1.37e-12.

| n | mutant | result |
|---|---|---|
| 32 | the chord is asked of the sphere again | green |
| 33 | no grading | red, `an_apex_that_the_partner_misses_by_microns_is_passed` and `an_apex_past_the_regions_sphere_ends_no_branch` |
| 34 | the settled entry is not held against the sphere | red, `a_branch_that_leaves_the_region_at_an_apexs_cube_ends_at_the_sphere` |
| 35 | the first cube listed, for the first along the chord | red, `a_chord_through_two_cubes_enters_the_first_along_it` |
| 38 | the cube is asked again in `reads_at` | green |
| 39 | no floor | green |
| 40 | the floor fifty times higher | green |
| 41 | the grade at 2 | green |
| 42 | listed apexes graded too | green |

33, 34 and 35 go red where the body says. 34 and 35 had no row in PR 12424.

## The sweep's row

`two_rounds_that_cross_square_are_cut_wherever_a_step_lands` passes at the three ε on the
head, and on the base at 1e-9 and 1e-6. So it does not test this change, as the body
says. I ran it in a target of its own, since the crate's whole test binary did not build in this
machine's memory.

## Not covered

- The merge 53f7f8c46fa, and the crate's whole suites, clippy and gates, which I take from the body.
- Mutants 32, 38 and 42 on a wide draw.
- Whole Booleans and lofts beside an apex: the draws are of sections.
- Scaled or shifted poses.

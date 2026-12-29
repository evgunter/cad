**Review report, PR 12167**

**Verdict: APPROVE-WITH-FIXES.** Nothing that truly crosses was certified. The fixes are to tests, docs and the PR body.

I ran everything on the frozen head at opt-level 0. My mutants were switched at run time in one instrumented build. I did not build a4e61df7f2b. "Base" below means that build with the old plane-only condition restored.

## Findings

**MINOR 1. Two rows cannot go red for what their docs say** (sure, run at 1e-9).
- `crates/topo/src/link/touch_rows.rs:681`, `halves_that_do_not_join_refuse`, says "Red where a verdict reads a link with that cut open". I made `Link::seamed` always answer false, which blinds all its readers. The row stays green in `f64` and `Interval`. Only the two rows that assert `seamed()` directly go red. So no row shows that the `seamed` guard changes a verdict.
- `touch_rows.rs:597`, `a_hollows_edge_behind_the_line_refuses`, which this PR extends to rods and bores, says "Red where a whole sheet is parted at a ray another sector holds". With `clear_of` skipped it stays green. The rows that do go red are `a_ray_behind_the_line_that_is_not_clear…` and `an_end_inside_both_faces…`.

**MINOR 2. A row's doc claims a case it does not run** (sure, by inspection). `touch_rows.rs:805`, `another_face_is_not_cut_behind_the_line`, says "a sphere, a torus or a cone". It builds a sphere and a torus (`saddle`). No cone is tried. The PR body describes the row correctly.

**MINOR 3. Half of the id is unguarded, and I think unreachable** (survival: sure, run; unreachable: likely, by inspection).
- `link.rs:1204`, `:3515`. With `face` always 0, all 60 rows I ran pass. With `touch` always 0 they also pass.
- One touch can never cut both its faces whole: each holds the ray the other is parted at, and `clear_of` refuses. So `face` distinguishes nothing.
- `touch` matters only if two different whole sheets are cut at one point. The only row that covers it writes the `Seam` by hand.

**MINOR 4. A valid body is refused after a very long run, and the body does not list it** (run; cause likely).
- The body is a half-disc rod of radius 0.3 exactly touching a half-disc wall of radius 0.8. The line stands at azimuth 1.57 on both, about 8e-4 rad off the quarter point, at ε = 1e-6.
- The gate answered `Refused(Budget { Pairs 65536 })` after 1,059 s, on a shared machine.
- Azimuth 1.571 passed my 40 s cut-off. π/2 exactly, 1.56 and 1.6 certify in 1 to 2 s. At 1e-9, 1.5707713 passed 40 s too.
- The question is probably the cause, not this PR. The existing post-against-a-block fixture also passes 40 s at 1.57 and 1.571, and at 1e-9 is refused `Uncertified` after 23 s.
- It is new for cylinders, because the link used to refuse them first.
- I could not reproduce it through the boolean door: joined bodies at seven azimuths near the quarter point build in seconds.
- It belongs under "What it doesn't reach", or in a tracker row.

**NOTE 5. The bend is stated, and nothing reads it.** With the bend set to zero, or its sign reversed, or the seam taken for a line, only `the_cut_behind_a_line_bends_as_its_sheet` goes red. The readers of `Bound::bend` are the cusp reading in `corner_fan`, horns, `one_circle` and `parts`. None is asked along a clear seam. The body's claim holds.

**NOTE 6. Leaning is conceded less than the body suggests.** Leaning by 0.6 ε over the metre is refused "sides undecided" for every sink I tried, at 1e-9 and 1e-12. The body's "ε/2" is accurate and near the limit.

## The claims, answered

1. **The id.** I found no way to join two sectors that are not halves of one sheet. A second touch on an already cut face goes through `cut_at`, so its seam stays on exactly two sectors. If a pair consumes a half, the seam is left unmatched and `seamed` sees it.
2. **The ray behind.** `clear_of` covers sectors, their bounds and horns, and refuses beside a cone's nappe. A third body that is not recorded at the point is not in the link at all. It is left to the question, which caught every one I finished (7).
3. **The bend.** The sign is right on rod and bore, off the ruling included, by the PR's own row. See NOTE 5.
4. **`stitched`.** Nothing is lost by inspection: `clear_of` already forbids any third sheet at the seam's ray.
5. **Which surfaces.** `plane_exact` is set exactly where the surface kind is a plane, and the census always names the carrier. So no real body's plane is newly cut.
6. **Records.** 126 combinations of sink and lean, on rod and bore, all ran at 1e-9 and 1e-12, with 24 skews across the ruling at 1e-9. None was certified past 1 ε at any point of the line. All skews were refused, 0.5 ε included.
7. **Oracle.**
 - 36 valid poses (wall azimuth, rod azimuth, radius, rod and bore) certify at 1e-9, as built and turned.
 - About 375 crossing cases ran near the line's end, 0 to 30 ε and 1 mm from it, sunk 3 ε, 30 ε or 1 mm. They used blocks (square, askew, beside the line, into the rod's underside), a second rod and a few cone tips. **None certified.** The 30 ε cases were also turned.
8. **Bodies.**
 - Unions of rod in bore and rod beside rod: touch made first or last, both orders, one or both ends inside, two azimuths and radii, all three ε. All 32 at each ε build as one solid, with volumes within 1e-7 of inclusion–exclusion.
 - Faces: 16 for the bores, 14 for the rod pairs. Records: 3 each.
 - On the base emulation, the first 18 cases at 1e-9 all refuse.
 - By difference (block less "bore less post") the tool itself is refused, with and without the PR.
 - A rod in a bore, not joined, builds at ±0.5 ε and refuses at 1.5 and 3 ε. Sunk 30 ε, it merges at 1e-6 with the overlap removed as it should be, and refuses at 1e-12. I stopped the 1e-9 case after about 11 minutes.
9. **Mutants.** Seven of the body's eight are caught. The eighth, "left open", looped forever in the form I wrote, so I have no verdict on it. My additions: `face` left out and `touch` left out both survive; the ray turned 90° is caught by 17 rows; `seamed` blinded is caught by 4.
10. **The body's claims.** Every link row and this PR's census rows pass at all three ε (252 in my filter). I did not re-run the reds it calls the gate's, the 1,000 ε bore, or the 50 m interval loss.

## Ratings

- **Idiom and structure: 4.** `joined` removes a real duplicate, and the cut stays in one place. The id and the bend carry more than anything reads.
- **Test quality: 4.** The whole-gate rows name the refusing step, and most conditions have a killer. Two rows' "Red where" is false.
- **Honesty of docs and comments: 4.** The body discloses its limits and its unrun sets, and its numbers matched wherever I checked them. MINOR 1, 2 and 4 are the exceptions.

## Style

- **(matters most)** `link.rs:3668`: the seam's bend is computed, explained in three places and pinned by a row, though no verdict uses it. A value kept only to be true invites a later reader to trust it. Likely.
- **(matters most)** `link.rs:1197`: the `Seam` doc argues for uniqueness that the cut's own refusals already give. See MINOR 3. Likely.
- `link.rs:3647`: `.filter(\|_\| matches!(self.face.surface, …))` tests something other than the value it filters. It reads as a check on `tangent`. Sure.
- `link.rs:3647` and `second_order::developable` are two hand-written lists of which surfaces hold a line. They differ by the cone, and neither names the other. Unsure whether that is worth a shared home.
- `link.rs:3625`: the doc for `cut_whole_at` is broken mid-sentence across short lines, and says `back` is "`r` turned half round, or near it", while rows part it by up to 40°. Sure.
- `touch_rows.rs:768`: `a_bore_that_does_not_clear_the_rod_refuses` accepts any `Unread`. At its far apex at 1e-12 in `Interval`, valid ends refuse too by the PR's own account, so that part may prove nothing. Likely.
- `crates/topo/src/link/README.md:83`: a sentence is printed twice. It predates this PR. Sure.

**Questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7, Q8. On Q6, MINOR 4 is a limit that is neither disclosed nor filed.

## Not checked

- The full cone cases, and most cone tips: too slow. Some runs at 1e-6 and 1e-12 were cut off by my time limit; the 1e-6 sink-and-lean grid stopped at 12 of 126.
- Mutants at 1e-6 and 1e-12, and bodies on a real build of the merge base.
- The slow list's timings, clippy, docs, other crates, and whole suites.


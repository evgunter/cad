HEAD'S END REVIEW

**Verdict: APPROVE-WITH-FIXES.** No station and no path was placed on the wrong side, and no certified head left the level. The new guesses still end some heads early beside a point side, where the PR says they do not. Nothing on main asks for a head yet.

## MAJOR
**M1. Heads from a side that is a point still end early where the fan has creases.** DEMONSTRATED. Class: code, and doc claim. Falsifies claim 2.
- Probe: random fans of 2 to 4 rays (degree 1), 12 directions each, all four sides; truth is the exact distance to the trimmed triangles. ε 1e-9.
- 8 of 384 heads end inside the band (seeds 1-8), and 4 of 288 on fresh seeds 11-16. Without the new start (`nostart`) it is 61 of the first 384, so the PR is a large gain and not a cure.
- Example: side 0, seed 6, k 0, n 4, 1% off a crease ray: the end stands 7.0e-9 off (level 1.1e-8), and the stop says `Leave`. Seed 4, k 8: 5.4e-9 off, `Leave`.
- All 12 listed cases have 3 or 4 rays; I saw none on a one-cell fan. Likely cause, by inspection: `off_a_point` picks one ray from a coarse sample, and the search then stays in the sector it starts in, while a neighbouring sector is nearer.
- What it contradicts: the tracker row this PR files says a crease through a vertex that is also a point side "is read". `off_face`'s doc says such a side "is searched for".
- Cost: a valid body refused, nothing admitted. Correcting the two texts and widening the filed row would do, if you prefer that to code. Whether a real loft has such a tip I did not test.

## MINOR
**m1. `LEADS = 32` binds; it does not "only keep the loop finite".** DEMONSTRATED. Class: code, doc.
- At ε 1e-12 with rays of about 100 m (inside the 1e3 m session box), 10 of 48 heads stop short with 32 leads: 4 inside the band, 6 past its top but under a leave. With 40 or 48 leads it is 2 of 48.
- The PR's own row is already red at 1e-12 with 28 leads.
- The domain and the stops end the chain anyway.
- The arithmetic is off by two: the last lead ends 2^31 bands out, about 21 m at ε 1e-9, not "four thousand million bands, 40 m".

**m2. Nearly collapsed sides still end heads early.** DEMONSTRATED, and predates the PR. Class: code.
- Side 1e-7 long: 12 of 288 early. The table is the same without the new start, and with `point_side`'s threshold at the whole level. Side 1e-5 long: 11 of 288.
- 1e-9 and 3e-9: my fixture does not build, so no answer.

**m3. `chart_clearance`'s doc is stale** (cell_region.rs, "`None`, and the station is placed at the band by the point door"). A spline station with `None` is now placed in the chart at the band. The comment in `spline_chart_placement` that names only `path_on_face` as the engine's caller is stale too. Class: doc.

**m4. New choices with no row that goes red** (`path_rows`, at 1e-6, 1e-9 and 1e-12). Class: test gap.
- `beside`'s new hold at a point side (`noabout`): green at all three.
- the places between seeds (`nobetween`): green at all three.
- the `neither == inside` clause of the skip in `off_face` (`skipneither`): green at all three. This is the clause that keeps claim 4 true.
- `point_side`'s threshold, at 1e-6 and at 1 of the level: green at all three.
- the first lead 100 times longer: green at all three.
- chain against one long path (`onelong`): green at all three; the PR body discloses it.

**m5. `witness`'s change, the one the walk on main reads, has no row that fails on an answer.** With the old door put back, `cell_region`, `spline_stops` and `spline_region` rows stay green (80 rows). The `path_rows` run did not finish in 100 s, so it shows only as time. Class: test gap.

## Claims
1. **Held.** `piece_within` certifies, by `within_by_path` / `about` over `foot.off` and `path_on_face`. Leads and starts only choose what is asked. No sampled point passed the level in any probe (401 points a head).
2. **Falsified**: M1, m1, m2. Both sides collapsed: 2 of 192 early; another 48 were not read (window refused as unsupported).
3. **Could not tell in full.** `point_side` reads one partial at one place, so a corner with a doubled control point passes for a point side (demonstrated: it returns `Some` there). In 20 searches from such a corner, 16 found the foot; the 4 that missed were all 1e-6 out, and I did not compare those with the old search. Cone: untouched by inspection, off a spline `point_side` is `None`.
4. **Held on what I ran.** 288 heads with the side always asked and with it skipped give the same table and the same printed ends. By inspection the skip condition is exact. One side effect: a skipped ask no longer moves `self.last`, where later guesses start.
5. **Held on what I ran; no wrong side found.** 5,680 stations on 71 charts (crossing itself, folded, slanted, thin hole, over a seam, a point side at each of the four ends), each with certified stops and with all stops forced to the band: 0 wrong.
   - The other way: on the seeds where I also ran the point door, 3 stations it placed are now undecided, all by a trim near a point side. That run hit its time limit, so I have no total.
   - On 8 of the 31 point-side charts every station was undecided; likely my hole there was under the band wide, not checked.
   - Not tried: a fitted image, a trim running along a seam, a curved point side.
6. **Held on what I ran.** 5,680 paths against the same trims, holes down to 1e-6 wide in the chart: none accepted that leaves the face or crosses a hole. Links share their end place exactly, and each is cleared of all stops. A chain ends at the domain's end, so it never crosses a seam.
7. **Could not tell.** I built no base binary, so I have no before/after times. By inspection planes and cylinders do not enter the new code. Where no lead serves, an axis-parallel path runs the same chain twice (`[1,1]` and one axis are then one step).
8. **Partly**: m4, m5. Red as claimed: no new start; 0, 8 and 16 leads; no axis leads at 1e-12; side asked always.
9. **Falsified in places**: M1's two texts, m1, m3. `work.py lint` is ok.
10. **No, on one point**: S1.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not swept: Q6, Q8.
- **S1 (matters most). `point_side` is a second definition of a collapsed side.** part_distance.rs `point_side`; `chart_singularity::collapsed_sides`; clearance.rs `singular_lines`. The repo's rule is "all one stored point, with no band"; this one is a sampled partial under a hundredth of the level. The window already holds the answer in its `singular` field, but `FaceRead` does not carry it. About 15 places in `topo` ask through `singular_points` or `collapsed_sides`; this is the only one I found with a rule of its own. Q1, sure.
- **S2. One station has two doors.** `witness` reads a spline station in its chart, while `station_region` (`RegionAsk::Station`) still reads it by its point in space. `witness`'s doc and the PR body say "always" and "never" without naming the sibling. Q1/Q4, sure that they differ, unsure that it matters.
- **S3.** `path_on_face`'s doc says the chain in prose at length, and one line there runs far past the wrap. Q2, sure.
- **S4.** `off_face` now takes a closure and compares its answers. It reads well at the call sites, but `inside`, `outside` and `neither` are three answers whose rule lives in one untested `if`. Q3/Q7, likely.
- **S5.** `Leave` is returned for ends that stand at half the level (M1). The variant's doc does say "read by plain values", but a refusal that trusts it will name the wrong cause. Q5, likely.

## Spec deviations
Reported: that a chain is needed shows only on bodies that come with evgunter/cad#10220. Unreported: none found.

## Rubric
- Idiom and structure 3: clean call sites, but S1.
- Test quality 3: the main row is strong and reds on the start and the leads; m4 and m5 are open.
- Doc and comment honesty 3: the guess is owned as a guess; m1, m3 and the "is read" claim are wrong.

## Executed, and only read
- Executed: the probes above and 18 mutant settings, on a release build at opt-level 1 with debug assertions; `path_rows` at eleven ε for the new row or the module.
- Only read: the PR's tour and body figures (15,037 rests, the lune times), its 5,026 rows, claim 7's timing, and evgunter/cad#10220.
- Time: about 55 minutes, some 25 of them builds.

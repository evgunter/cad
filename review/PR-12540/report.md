# PR 12540 at 680b572667e: three edges that our own export writes and the import refused

Base: main at f0534150b6c, which has PR 12479. u is the file's stated uncertainty,
ε the run's.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. All three cures do what the body says.
The level-edge row closes more than is cured: finding 1.

## The sets, base against head

| set | files | base reads | head reads | lost | same bytes |
|---|---|---|---|---|---|
| 62 drilled bodies, 1e-9 | 62 | 62 | 62 | 0 | 62 |
| the same cut to 7, 8 and 9 digits, 1e-9 | 186 | 124 | 124 | 0 | 124 |
| variants, 1e-9 | 248 | 215 | 215 | 0 | 215 |
| the three kinds at 1e-6 | 264 | 260 | 260 | 0 | 260 |
| at 1.37e-12 | 48 | 40 | 40 | 0 | 40 |
| cones, 1e-9 | 312 | 232 | 232 | 0 | counts the same, bytes not compared |

No body of the 808 changed, so none needs a cause. None was gained here either: these
sets hold no cut of this kind. The gains are in my new bodies.

## New bodies

`cw.rs` cuts a closed spline wall with a brick, or bores a ball, by the API, exports
it and reads it back. `cases.tsv` has the cases, `results.txt` every answer.

| bodies | built by the kernel | base reads | head reads |
|---|---|---|---|
| cuts of round, lens and peanut walls, 1e-9 | 26 | 2 | 23 |
| balls bored off centre, 1e-9 | 45 | 35 | 45 |
| 100 m balls, 1e-6 | 5 | 3 | 5 |
| the 10 cm balls at 1e-6 | 25 | 25 | 25 |

- Every body that head reads has the counts of the one exported, and its volume: to
  1.4e-12 m³ for the cuts at 1e-9, 3e-10 at 1e-6 and 2e-18 for the small balls.
- The cuts include both rows 9 mm apart at the top of the wall, one of four rows, a
  slanted wall, a cut through the seam itself, and the far side.
- At 1.37e-12 seven of seven cuts read.
- The three of the 26 that head refuses it refuses in words: a plane that leans by 1e-9
  and 5e-9 (in the file's band, refused alike on the base), and a vertex 5e-9 m from
  the seam, which is finding 1.

## `level_row`: can it take the wrong row?

**At import, not that I could find.** The edge lies on its own row, so the distance
asked about is about nothing for the right one, and `shown_nearest` proves the other
further.

**For a moved face, yes, and it is then refused.** "Nearest the old edge's middle" is not
where the row went. On a wall that slants by 1.7 and is 0.4 m thick, a face moved by
0.15 m has the other side's row nearer. The corners are found apart, by travel along the
held edges, and do not stand on that row: "two edges move one corner of the face to
points 0.379 m apart". So no wrong body came of it in 46 moves over 10 bodies, of which 26 were made and 20 refused.

Of the 26, 20 were checked against the same body cut directly at the new plane, and each
has its volume, to the 12 decimals printed. The other six I did not cut. On the base all
of the 33 moves that I also tried there refused.

## `knot_beside`

`probe_knots.rs`: 6936 arcs on 400 uneven closed curves, each end within 0.12 ε of a
knot on either side, each vertex up to ε off in any direction, at ε 1e-9 and again at
1e-6.

| | rule on | start not cut at its knot |
|---|---|---|
| a cut end past ε of its vertex | 0 | 0 |
| a sliver left though the knot would serve | 0 | 283 |
| both ends at one knot, the edge shorter than the sliver | falls back, the edge kept | the same |

So the piece certifies to its vertices wherever the end itself did, and it is short of
the print by ε/16 at most. An edge with both ends at one knot is shorter than about
ε/4 here. 450 of those refuse, since their vertices stand in the other order; the
count is the same with the rule off.

## Findings

1. **MINOR, but a P1 row closes on it. A cut whose corner is within 2 cm of the seam
   still refuses.** On the 1 m round wall, a pocket side at y = 0.002, 0.01 or 0.02
   refuses with "a built spline carrier whose end does not project onto it"; 0.03 reads.
   The same on the other side of the seam, and with no edge on the seam at all (a brick
   over y 0.01 to 0.02, or 0.005 to 0.1).
   - Cause, by reading: it is the same fault one line further on. `spline_end_param`
     falls to `n.project(p)`, whose seeds are at fixed places. At the seam the first and
     the last seed are one point, `project_seed` keeps the first
     (`crates/geom/src/curves/projection.rs`, "first minimum wins"), and the search
     stops at the low end, when the foot is just below the high one.
   - `ends_it` does not help there: an edge can end near the seam on either side.
     Trying the other end of a closed curve, when the search stopped at one, would.
   - The base refuses these too, so nothing is lost. Ours are bodies of ordinary size:
     2 cm in a wall 6.3 m round.
   - `work/importgate/a-wedge-of-a-closed-spline-wall-refuses-at-the-step-import.md`
     is open on this refusal. Its second reading (the low end taken) is what this PR
     cures, so that text is out of date. Its first is the cause above. Please write both
     there.
   Confidence: high on the refusals, good on the cause.
2. **MINOR. A face moved onto the seam refuses as "two branches of the section lie
   equally near the edge".** The round wall cut at y = 0.17, moved to y = 0. The two are
   one row, held at both ends of the closed chart. The base refused it too, and the same
   body cut directly at y = 0 builds and reads back. Two roots at the two ends of a
   closed wall are one: keep one, or say so. Confidence: high.
3. **MINOR. What the docs claim for a moved face is more than is so.** "A face that is
   moved onto such a plane ... has the cure too" holds while the move is short beside the
   wall's thickness. Past that it takes the other row and refuses, with words that send
   the reader nowhere ("There is no way through yet"). Say it in `level_row`'s doc, and
   open a row: the corners' travel already knows which row is right. Confidence: high.
4. **MINOR, tests.** No test moves a face. `m-round` and `m-slant` in `cases.tsv` would
   do, by volume against the direct cut. See also the mutants.
5. **NOTE. Rows that stand microns apart can tie.** `nearest_sample` reads 65 places, so
   on a row 1 m long the first distance is up to 8 mm, and two rows 4 µm apart then
   differ by less than 1e-9 m. They refuse as tied though the edge is on one. By reading:
   the kernel does not build me a wall that thin. It refuses, and never takes the wrong one.

## Mutants

`mutants.py`, one debug build with a switch. Unit rows are `build::` and `geometry::` of
step-import and the level-row rows of topo; round trips are the four new ones.

| arm | unit rows | round trips |
|---|---|---|
| 1. the first row taken | red | red, both upright cuts |
| 2. several rows refused, as before | red | not run |
| 3. no distance to start from | red | not run |
| 4. an end looked for at the low side first | survives | red, the level edge and the cut across the seam |
| 5. a start looked for at the high side first | survives | red, the same two |
| 6, 7. the start, or the end, not cut at its knot | red | not run |
| 8. the piece taken though both ends fall at one knot | **survives** | not run |
| 9, 14. a knot within ε, or only at no distance | red | not run |
| 10, 11, 12. the vertex not asked, in each of its three places | red | not run |
| 13. the row nearest the edge's start, not its middle | survives | survives; the same for an upright edge |

So 8 is the one new arm that nothing I ran holds. A row with an edge shorter than the
sliver would hold it. 4 and 5 rest on round trips of one to two minutes each in the slow
set; a unit row on `spline_end_param` would be quick.

## Style

- `knot_beside` is the right shape: one rule, one doc, two callers.
- `spline_end_param` takes `(p, ends_it): (Point3, bool)`. `(p_start, false)` says little
  at the call. An enum of start and end would say it.
- `level_row((wall, frame), near, ...)`: the tuple is there to keep the count of
  arguments down, and `plane_wall_level_row` takes the two in the other order.

## Run, and not run

Run: release builds of both heads on everything above; the mutants in a debug build,
with the four new round trips. Not run: the whole suites, clippy, `scripts/run-gates.sh`.
The PR's "65 of their 90" cut files is the author's own set; I did not repeat it.

# PR 12479 at 17d13fe7b70: the closed form a flat spline wall's section is read as

Base: main at 3aebeb8233d. u is the file's stated uncertainty, ε the run's.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No wrong body got in. The fixes are
one sentence that says too much, in the PR body and in the row, and one arm
that no test I ran holds.

## The sets, main against head

`files.txt` has every file.

| set | ε | files | main reads | head reads | lost |
|---|---|---|---|---|---|
| 62 drilled bodies | 1e-9 | 62 | 62 | 62 | 0 |
| the same cut to 7, 8 and 9 digits | 1e-9 | 186 | 119 | **124** | 0 |
| variants | 1e-9 | 248 | 215 | 215 | 0 |
| bodies, cut ones, variants | 1e-6 | 33, 99, 132 | 33, 97, 130 | the same | 0 |
| bodies, cut ones | 1.37e-12 | 12, 36 | 12, 28 | the same | 0 |
| cones | 1e-9 | 312 | 232 | 232 | 0 |

- The rounded set is all 62 bodies at three lengths, 186 files. It holds the 90.
- **Nothing else changed.** All 696 of the 808 files that both versions read
  are written back with the same bytes. The cones have the same counts, and the
  same volumes where I read them (124 of the 232).
- **The five gained** are bodies 57 at 8 digits, 66 at 7, 8 and 9, and 69 at 8.
  On main each refuses on an edge 1.01 to 1.25 u off its closed form, in the
  band. That is the cause the PR names. Each has its native counts. The
  volumes, over the native one:

| file | volume / native - 1 |
|---|---|
| 57, 8 digits | 7.4e-9 |
| 66, 7 digits | -4.9e-8 |
| 66, 8 digits | -1.2e-11 |
| 66, 9 digits | 2.3e-10 |
| 69, 8 digits | 5.6e-9 |

The first four are the four that the row names. 69 is one more.

## Can a wrong edge get in?

I wrote a rod cut by a plane that leans on its side at 0.02 to 0.8 rad, with the
two halves of the ellipse printed as splines bent a stated number of u off both
walls (`slant.py`). How far each print really is was read by sampling, outside
the kernel.

259 files, at ε 1e-9 with u 1e-9 and 1e-6, and at 1e-6:

- **Every file read has both prints within u of both walls and within 10 u of
  the ellipse.** The closest calls: 0.98 u off a wall is
  read and 1.04 u refused; 9.1 u off the ellipse is read and 10.1 u refused.
- **Every plain print that is so near is read**, and every volume is the rod's
  to 2e-11.
- Main reads 4, 8 and 8 of these files. Head reads 45, 74 and 74.
- At 1.37e-12, 39 of them: 21 read, all so near, and 18 refused, all off a wall.

| false print | answer |
|---|---|
| a bump of 3 u, 30 u or 1e-4 m off a wall, 1e-3 to 1e-7 of the edge wide | refused when it is past u (the narrowest too, so nothing slips between samples) |
| off a wall by 1.3 u or 3 u | refused |
| the other half of the ellipse between the same ends | refused, by the finished body's check and not by the cover check |
| round once more, or three times | refused |
| short of its vertex by 0.5 u or more | refused, as on main |
| long past its vertex | read, cut at the vertex: right |
| **back along itself in mid-edge, by 20 or 66 u, or by centimetres** | **read**, see finding 1 |

The 205 bump files of PR 11743: 11 more are read. Each is bent 0.6 or 0.9 u off
its wall. None at 1.3 u or more is read.

**Is it proved or sampled?** Proved over the whole trim, by reading: the nearness
to both walls is an enclosure of the whole span, the tube is certified from end
to end, and the distance from the built curve and the cover both ways are
certified bounds. The bumps above agree. For a closed form one tube is enough:
points of the built curve are points of the section, so within the printed
curve's tube they are on its one arc.

**Two branches within 10 u.** No tube certifies below about 8 u, so both are
refused, as the PR says. The unit row at 8 u holds it.

## Does the edge still get the closed form?

Yes. Six read files, written and read four times (`trip9.py`): the printed
splines come out as circles, ellipses and lines. Each conic keeps its kind, and
its numbers move by at most 1.1e-16 m at a trip, its ends by 8.9e-16.
Where the print is near enough for main, `own_piece` is not asked.

## Findings

1. **MINOR, text. "A print run back" is not stopped by the cover check.** The PR
   body's table says so, and the row says "stepped back ... it refuses" and
   "neither curve runs past the other or back". `cover_each_other` compares two
   sets of points, as its own doc says, so a print that runs forward, back and on
   again along its arc covers the same points, and is read. Input:
   `run-u6-l0.3-a0.5-s0-S1.5` (`slant5.py`) goes back by centimetres in mid-edge.
   **The body is right**, and main reads the same print where it is within u of
   the ellipse, so nothing in the code needs to change. Say what is stopped: a
   print that runs out past an end, misses a stretch, or takes the other arc.
   Confidence: high.
2. **MINOR, tests. One arm is held by no test I ran**: the band kept inside the
   printed curve's tube (`past.min(round_printed)`), though the PR says "red
   with each guard off". It tells only where the tube is between about 8 u and
   10 u, and I found no wrong body without it. A unit row with two lines 17 to
   19 u apart may reach it. Confidence: high that it survives the tests named
   below; I did not run the whole suite.
3. **NOTE, by reading.** Where the certificate has no distance bound at all
   (`NoOffsetBound`, `CarrierEnclosure`, `PastReach`), the new refusal says the
   print "is near" its walls, and the file's own miss with the u it offers is
   dropped. Nothing was proved near in those cases. I could not reach it: 24 bent
   edges on three cones past the apex, 120 through the other half or in
   either face order, and 71 on ten kinds of wall pair all keep main's words.
   Cheap to close by sending those kinds to `Ok(None)` as well.
4. **NOTE. "Within u of both walls" is read against the plane, not the spline
   wall.** A wall may stand u off its plane, so an edge may stand near 2 u off the
   wall that the file states. `q-u9-l0.3` (a wall 0.9 u out of flat) is read.
   Main reads it so too. The row could say it.
5. **NOTE, not this PR's.** A flat spline wall half the size of its face is read
   as the whole plane, so the edge lies far outside the wall's own patch. Main
   does the same for an exact print (`slant7.py`, `far-u6-l0.3-a0-x500000`).
   I found no row for it in `work/importgate`. It may deserve one.
6. **NOTE. "No ratified sentence changes"** holds against main, which reads two
   round walls and a spline wall the same way. Still, `[import]` step 2 says the
   file's curve lies "within ε_in of it", and an edge can now be built 10 ε_in
   from its print. The row admits that the words can be read more strictly. One
   clause there, put to Ev, would end the doubt.

## Mutants, each arm of `own_piece` and its call

`mutants.py`, one build with a switch. Unit tests: the three that read this
function. Integration: the round trip, and 53 tests of bent, displaced and
folded prints, for the arms marked. With the switch off all pass.

| arm turned off | result |
|---|---|
| 1. the call in `analytic_pair` | red: unit, and the round trip |
| 2. the cover read at the edge's own band | red: unit |
| 3. the 10 u limit for a closed form | red: unit |
| 5. the band kept inside the printed tube | **survives**, unit and integration |
| 6. a tube refusal told, not swallowed | red: unit (the two branches) |
| 7. a print off its walls keeps the file's own miss | red: 4 integration tests |
| 8. a print off its walls let through | red: unit |
| 9. a print with no tube let through | red: unit (the two branches) |
| 10. the closed form needs no second tube | red: unit |
| 13. the distance reported | red: unit |
| 14. an undecided distance from a wall keeps the file's miss | red: 1 integration test |
| 12. the distance read again, nearer | survives the unit tests; it only loosens the number reported |
| 4, 11. the limit and the second tube of a fitted section | survive these unit tests; main's own arms, not changed here, integration not run |

## Style

- `own_piece`'s doc carries the argument for one tube well. It is long, but each
  paragraph is a condition.
- `round_built: Option<f64>`, where `None` means a closed form, has to be looked
  up at each call. A two-armed enum would say it.
- The PR body's measurements are from before the last fixes. They hold at this
  head: see the first table.

## Run, and not run

Run: release builds of both heads on every set above; the mutants in a debug
build. Not run: the whole test suites, clippy, `a_screw_round_trips`, other
coarse pairs of walls than those listed.

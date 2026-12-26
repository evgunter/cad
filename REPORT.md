# Review of PR 10724 at `3d8265854`: a screw wall cut square to its axis

**Verdict: NOT-MERGEABLE-AS-IS.** I found no wrong body: every cut that completed had the right volume and the right points inside. But square cuts, the thing the unit serves, refuse at ordinary heights (half a turn, a whole turn) and for whole families of section. The unit's own tests are also red at one of the gate's three tolerances, and one runs out of memory at another.

## Findings

### MAJOR

**1. A square plane at a knot of the wall refuses. DEMONSTRATED.**
Raised at `crates/geom-brep/src/curve_face/composite/walk.rs:787` (`Unsettled::Floor`, sometimes `Tangency`), reached from the strut × plane reading in `crates/topo/src/boolean/reduce.rs` (`spline_face`'s sibling for a plane face).
The walls of an M6 x 1 thread have 24 knot spans a turn, so 1/4, 1/3, 1/2 and 1 turn are all knots. A strut crosses the plane cleanly there, and the Boolean answers `SplineCrossingUnsettled`: "it comes too near the face … it may touch the face, run along it, or cross it more than once". None of that is true.

Thread of 2 turns, start 0.1 P, less a block from height `h` up (upright; leaning = axis (2,-2,1)/3 off the origin):

| `h` | upright, either hand | leaning, either hand |
|---|---|---|
| at a knot | 5 of 16 refused | 16 of 16 |
| 1 ε past a knot | 16 of 16 | 16 of 16 |
| 10 ε past | 6 of 16 | 13 of 16 |
| 100 ε or 1000 ε past, or midway between knots | 0 of 48 | 0 of 48 |
| anywhere (random) | 0 of 24 | 0 of 24 |

On a scan of heights at 1/24 of a turn, cuts and collars together, 40 of 88 refused upright and **88 of 88** refused for a left-hand thread on the leaning axis. A square-wire spring on a leaning axis cut at exactly half its height refuses too, as does a twisted bar with a slab taken from its exact middle. The reader is shared code that the unit did not touch, but no screw wall could reach it before this unit. The unit's `a_plane_cuts_a_wall_at_any_height` includes "whole turns" and passes only because its pose is upright. The PR body lists "awkward heights" as unfinished; the README and `docs/KERNEL-VERBS.md` do not mention it.

**2. A section of two walls refuses, after 16 to 57 s, and nothing reports the slow read. DEMONSTRATED.**
`crates/topo/src/boolean/slit.rs:1811` (`riders`), `:2289` (`chart_crosses`).
With two walls, both ends of one wall's rim stand on the other wall, so `riders` asks whether the rim lies in it. That is read by the general spline-face walk (all 14 of 14 stack samples are in `chart_crosses` → `spline_face::isolate`), which does not settle, and the result refuses `EdgeInFace … There is no way through yet`.

- Round-wire spring (wire 1 mm, radius 5 mm, climb 2 mm), leaning axis, 0.6 and 3 turns, both hands: every cut at a height that is not a knot refused so, in 37 to 57 s.
- Buttress thread (two flanks): upright cuts in 16 s with the right volume; leaning refuses in 20 to 26 s.
- Threads of four walls (M6, square) cut in 0.2 s.

`slit.rs` never calls `screw_took_general_route`, so `general_routes_of` returns an empty list for a 26 s general read. The unit's tests rest on that list being complete.

**3. The unit's tests fail at two of the tolerances that CI runs. DEMONSTRATED.**
`crates/sweep/tests/screw_walls_cut_square.rs`.

- **ε = 1e-6**: all seven tests outside the twenty-turn set fail. Two causes are the tests' own: `:414` expects `CurvedPairUnsupported` for a bore at the crest and gets `Escalated` (margin -1.455e-6), and `:483` bounds a row window by `1e-3 * end`. The other five fail in `validate_pseudomanifold` (`:177`), which **also fails on the bare thread** at 1e-6 in all 36 poses tried: that cause is the base's.
  `a_block_just_past_the_end_takes_nothing`, `what_is_not_cut_square_is_refused` and `a_wall_stands_to_a_surface_as_its_section_says` are not in the slow list, and `scripts/ci-filter.py` runs a changed test file's rows at 1e-6 before merge, so the gate will be red. The rest reach the nightly.
- **ε = 1.37e-12** (`.config/least-eps`): `a_plane_cuts_a_wall_at_any_height` exhausts memory. Under a 9 GB limit it dies on one allocation of 2.7 GB in `mesh::trimmed::per_cell_candidates`; without the limit the kernel killed a process. I did not isolate which of its rows does it.

**4. No gate has run on this head. DEMONSTRATED (looked up).**
The only check run is "merge ref", which failed: the PR reads `dirty` (it conflicts with its base branch) and is a draft. No hosted suite has run on this commit.

### MINOR

**5. A body with a cut wall cannot be read back from STEP. DEMONSTRATED; cause not traced.**
A square-wire spring exports and reads back. The same spring cut at 0.31 of its height does not: "a built spline carrier whose end does not project onto it". A cut thread and a tapped plate fail with the same words. (The uncut M6 thread fails too, for another reason: see note 11.) The export itself is honest: four spline walls and the "approximated to" header. The likely place to look is the chord's carrier, which this unit now keeps whole (`crates/topo/src/chord_join.rs`, `carried_chord_spec`).

**6. The way through does not work for a screw partner. DEMONSTRATED.**
`crates/topo/src/boolean/mod.rs`, the `ScrewStand` message. Two threads end to end, a cut half joined back to its other half, and the same tap subtracted twice are told to "turn or trim the other part so that its flat faces at the thread are square to the axis". They already are; the face refused is another screw's wall. A cone gets the same advice about flat faces. Two threads 0.1 mm apart are told to keep clear, which they do; the row filed for a flat face beside a thread does not mention two threads.

**7. A plane near the *uncut* end of a cut wall refuses. DEMONSTRATED.**
`crates/geom-brep/src/screw_stand.rs` reads the whole wall, not the face. After a tap's end is cut off, a block 5 ε past where the wall used to end, 0.6 mm clear of the part, refuses `Escalated(ScrewStand)`. It is typed and rare, but its message names a wall that is no longer there.

**8. One arm that moves a statement is run by no test. DEMONSTRATED.**
`crates/topo/src/boolean/ops.rs`, `screw_statement`'s `SharedRow` "Moved" arm. Instrumented, the unit's seven quick tests take the chart arm 156 times and this one never; my follow-on operations and the STEP cuts did not reach it either. Three mutants of it survive. Either it is unreachable or its case is missing.

### NOTE

9. `mass_properties` refuses a plate 30 ε thick once a tap goes through it (area "in band"), and answers for the same plate plain or with a plain bore. The body and its mesh are right.
10. With two planes 30 ε apart, a tap that overruns by 30 ε at each end refuses `Crossing(OnEdge)`. Typed and true.
11. Base's: the bare thread fails the census at ε = 1e-6, and an uncut M6 thread does not read back from STEP ("the stored boundary does not match the face"). An uncut square-wire spring does.

## The claims

1. **The stand: held.** 8,040 planes and cylinders at ε = 1e-9, and the same at 1e-7, 1e-6 and 1.37e-12: threads, round wire and an off-centre twisted bar, both hands, 0.07 to 2.3 turns, axes up to 50 m off and at random angles, leans from 0 to 1.5, radii within a few ε of the crest and root. No false "clear", no row off its plane, compared with sampled points of both the fit and the described surface. The derivation also checks by hand; `rise` is positive for both hands.
2. **The one row: held.** Every other row was off the plane by its own height. The limbs are sound by reading, and two of the four certificate mutants I made fail a test outright, a third fails one (see claim 11).
3. **The chord's statement: held where it was reached.** The rewritten topo test is right: a line of the chart run back is `at0 - rate·t`, and a mutant that keeps the rate fails four tests. The shared-row arm was not reached (finding 8).
4. **Never given up or invented: held, but STEP is broken** (finding 5). A second cut, a flush cut, a rigid move, a mirror (the climb changes sign), a cut of the mirror image, mesh, mass and validation all keep four screws and the right volume.
5. **No wrong body: held; refusals are not** (findings 1 and 2). About 115 of 198 awkward taps came back whole, with volumes to 1e-7 and no point on the wrong side by a winding number of my own against the thread's formula. The others refused, or were the slivers of note 9. A tap 100 m from the origin and all 24 start angles at 20 turns also held.
6. **Typed: held. True reason and a way that works: broken** (findings 1, 2, 6). For a plain bar the advice works: 10 µm wider than the crest and 10 µm thinner than the root both cut and join.
7. **Dismissal: held by inspection.** A face that is `Clear` of the whole wall clears its edges. The gate already refuses nearly every pair whose edge could pierce a wall.
8. **Nothing changed elsewhere: by inspection only.** `window_arms`, `stretch_arms` and `bezier_cells` do the same arithmetic when the surface is no screw's. I did not run the older suites or compare with the base.
9. **The times are real**, for four walls. 20 turns, quiet machine: tap 0.85 s to cut and 0.29 s to validate; die 0.95 s and 0.47 to 0.61 s. (One noisier run gave 1.49 s for the tap.) 40 turns: tap 1.3 to 1.5 s, die 1.4 to 1.8 s. Cutting grows more slowly than the turns. The mesh grows with them: 0.7 to 1.0 s at 20 turns, 1.6 to 1.9 s at 40. Two walls: 16 to 57 s (finding 2).
10. **Structure: mostly held.** One function answers the stand at all four places in the Boolean. The split has a gate of its own, which is filed. `slit.rs` is a further reader that does not ask it (finding 2).
11. **The tests can fail: partly.** 25 mutants:
    - *Fail a unit test*: lean dropped, end not named, rows-near window, plane distance dropped, climb not asked, pad zeroed, nothing dismissed, statement left on the old slot, rate kept on running back, row shifted. *Hang past 110 s*: a crossing pair let through the gate; a point near the trim's edge read as off.
    - *Survive*: height slack dropped; **a leaning plane taken for square**; cylinder's cosine dropped; **cylinder's sine dropped**; **only one end of the axis read**; row's distance from the wall dropped; edges dismissed on a `Row` face; every edge dismissed; the three of finding 8; the end snap of a chord removed; the row's guessed foot skipped (only slower).
    - My fuzz kills the leaning plane (131 wrong rows), the sine (71 false clears), the one end (39) and the cosine (1). So the stand's cylinder arithmetic is right today and unpinned.

**Corrections to the dispatcher.** The section is not the weak point: edge × plane at a knot is. "Nothing general is read" is only as good as the places that report it. I did not check which of the 11 topo and 12 sweep failures are older; the ones at 1e-6 above are a separate set.

## Deviations

- **SILENT**: findings 1 and 2. The README's "Not yet" list says only non-square cutters are unserved.
- **Disclosed and filed**: a face in the corner of the thread's box, the split, a cylinder of the thread's own radius, a cone.

## Scores

- **Idiom and structure: 4.** One reading of the stand, typed, with every reader matching on it; `slit.rs` is the gap.
- **Test quality: 2.** Exact volumes and kept statements are pinned well, but heights are hand-picked in one pose, no section has two walls, seven tests fail at 1e-6, and the cylinder's terms are unpinned.
- **Honesty of docs and comments: 3.** Limits are filed carefully, but "a plane may cut a wall anywhere along it" is false.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. **The ones that matter most are A, B and C.**

- **A. A guard that depends on every reader confessing** (Q2, Q5; sure). `crates/geom/src/surfaces/screw.rs`, `screw_took_general_route`. A stage is seen only if its author remembered the call. `slit.rs` did not, and a 26 s read shows as nothing. Probably one of several: I would look at every caller of `spline_chart()` and `spline_chart_meetings`.
- **B. A test name that claims a range and tries nine points** (Q3; sure). `a_plane_cuts_a_wall_at_any_height`. The heights that break are the round ones, on a leaning axis.
- **C. ε literals in new tests** (Q3; sure). `screw_walls_cut_square.rs:414` and `:483`, as in finding 3.
- **D. A second golden section** (Q1; sure). `crates/topo/src/spline_region.rs`, `nearest_on_row`, spells the ratio `(5.0_f64.sqrt() - 1.0) / 2.0` where `geom_core::GOLDEN_SECTION` exists, with bare `SAMPLES` and `STEPS` beside it.
- **E. Another blossom** (Q1; likely). `crates/topo/src/spline_trim.rs`, `span_points`, cuts a Bézier piece by blossoming. `geom_core::spline::pieces::blossom` and a private one in `screw_fit.rs` already exist.
- **F. A stale field doc** (Q4; sure). `CurvedPairUnsupported::site` still says "the operand gate, or the crossings path's interior-loop guard", and `op`'s doc covers the same two sites.
- **G. The stand is asked again at each step** (Q7; unsure). C5 says that the pose is decided once and every reader reads that one. Here gate, section, chord and dismissal each recompute it. They agree because the inputs are the same, not because the answer is carried.
- **H. The chart arm of `run_back` takes any line of any chart** (Q2; unsure), while its comment speaks of a screw's row. The arithmetic is right for all; the comment is narrower than the code.

## What was run

Release builds on this branch: `crates/sweep/tests/cutprobe.rs` (the probes, with the unit's test file mounted beside them) and 25 mutants switched by `MUT` (`geom_core::mutant`).

- At ε = 1e-9: the unit's seven quick tests and four twenty-turn tests, all pass; my 20-odd probes; timings three times.
- At 1e-6, 1e-7 and 1.37e-12: the stand fuzz and four or more of the unit's tests. At 1.37e-12, some of the awkward taps and the refusals too.
- Mutants: the seven quick tests for each; `ssi::square_row`'s two unit tests for the certificate's four.

**Not run**: the older suites of `topo`, `sweep`, `geom-brep` and `geom`; topo's rewritten chord test itself (read, and its mutant killed from `sweep`); any run on the base commit; dual or interval scalars; the twenty-turn tests at other tolerances.

I saw nothing of the other reviewer's.

Started 2026-12-26 07:17 UTC, reported 08:45 UTC. No time lost to a queue. About 45 minutes went to four builds, one of which was killed for memory because I ran probes beside it.

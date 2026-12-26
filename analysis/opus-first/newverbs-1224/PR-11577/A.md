# Review of PR 11577 at `7ad1129745f` (unit: `3d8265854cb..7ad1129745f`)

## Verdict: APPROVE-WITH-FIXES

No body that the unit returned was wrong, in 525 random booleans, the sweeps over ISO thread sizes and about 1,600 point reads, all against closed forms. But an everyday thread size, M8 x 1, cannot be cut by any coaxial cylinder at the default ε. The refusal names no way out, and neither the PR nor a row mentions it.

Labels: DEMONSTRATED means a probe, a mutant or a measured value. BY-INSPECTION means read only.

## Findings

**MAJOR 1. Some ordinary threads refuse every coaxial cut, silently. DEMONSTRATED.**
- *What.* At ε 1e-9, `M8 x 1` with a cylinder run right through it refuses `T∩C` at every pose tried: both hands, radii at 0.25, 0.5 and 0.75 of the depth (6 of 6). The other 13 ISO sizes from M2 to M30 pass, and a square cut of M8 x 1 passes.
- *Message.* `Escalated: where the surfaces of a face of each solid meet is undecided: margin 1.02e-9 to 1.18e-9` (`SectionSiteRead::SiteFootAlong`, `crates/geom-brep/src/pair_section.rs:4530`, `:4543`). It names no way through, and changing the cylinder's radius over those three depths does not help.
- *Cause.* `crates/geom/src/surfaces/screw_fit/stand.rs:155` and `:231-291` place the column `u` from the middle of the interval for the turn spline's range. The wall's end row stands up to 0.081 ε farther off the radius than that. Along the row this is divided by the flank's sine to the cylinder (0.0735 on M8 x 1), so the rim's meeting stands 1.108 ε along from the column. The refusal's margin is 1.1077e-9. The same arithmetic gives 0.86, 0.85 and 0.79 for M8 x 1.25, M20 x 1.5 and M30, which pass, but only just.
- *Reach.* It is not one size. At one turn and ε 1e-9, through cuts also refuse at p 1.0 for d 8, 9, 20 and 30; p 0.75 for d 7, 8, 9, 16, 20 and 30; p 0.5 for eight of the d tried; and d 30 for p 1.5 and 2. It is not monotone, so nobody can guess it. At other ε different sizes fall out: M20 x 1.5 at 1e-8; M20 x 1.5, M24, M30 and two of M5 at 1e-10; two of M12 at 1.37e-12.
- *Why unseen.* Every sweep test uses M6 x 1 (`sections_swept_along_a_screw::{R, P, DEPTH}`). SILENT.
- A shank joined on the thread's end passed at every size tried.

**MINOR 2. The certificate's charges, and four other bounds, can be removed with every test green. DEMONSTRATED.** See the mutant table. `column_limbs` (`crates/geom-brep/src/ssi/square_row.rs:262`) has no test of its own: that file's tests import `limbs` only. With `off_round` zeroed, or `pad` zeroed, all of these pass: the short tests of both screw suites and 109 unit tests of geom-brep, plus three of the new tests at ε 1.37e-12. Those charges are what makes the column a proof.

**MINOR 3. A cylinder whose two ends are both inside a wall of a twisted bar is refused as unmeasurable. DEMONSTRATED.** Random pose s13 k0 and k5: an Across bar, climb -20 mm and -28 mm, radius 2.08 mm and 2.38 mm. `T−C` and `T∪C` give `ResultInvalid: a solid's volume could not be computed ... the kernel cannot yet measure a face of this kind`. `stepped_wall` is reached only for a face of one loop (`crates/topo/src/props/quad_lane.rs:1260`, `:1325`), and the cut leaves a window in the wall. The message names no way out, and no row holds it. SILENT.

**MINOR 4. `Along` is answered for walls that are clear of the cylinder. DEMONSTRATED.** For an Across bar, a radius up to about 3.4 µm inside a flat side's nearest reach has no crossing at all, yet `columns_at` answers `None`, and `screw_stand.rs:473` turns every `None` into `Along`. 28 sampled cases. `stand.rs:192` accepts a part once its rate has a sign at depth 3, without splitting its undecided distance further; the run then fails its end test. The user is told that the cylinder runs along the wall. The enum's doc (`screw_stand.rs:78-81`) says so too, and that is false for "not read".

**MINOR 5. Ordinary mid-flank poses refuse more often than the PR suggests. DEMONSTRATED.** In random thread poses at ε 1e-9 about a quarter are refused with the radius well between root and crest, nearly always for all six operand orders. Two are not finding 1's shape: s11 k21 (`ResultInvalid`, "a face's boundary could not be mapped onto its surface: the boundary is undecided", climb -1.33 mm, 0.087 of the way) and s12 k29 ("whether an edge leaves a curved face steeply enough against its bend", 0.954 of the way). The PR body lists only the crest, the root, the cone and coarse ε. SILENT.

**MINOR 6. Near the crest and the root, the finished body fails the pseudomanifold census. DEMONSTRATED.** 15 of 525 random booleans have the right volume, count and mesh, but `validate_pseudomanifold` answers `CensusUnsupported ... Exhausted` (radius within about 0.1 µm of crest or root, cylinder ending inside) or `CensusUndecidable` (a cylinder 0.05 to 2 µm clear of a wire; separate pieces of a twisted bar). The new near-crest and 20-turn tests use `holds_walls`, which runs neither the census nor a mesh, so they cannot see it. I did not compare the base on like poses.

**MINOR 7. The five new non-20-turn tests fail at ε 1e-6, where the nightly runs them. DEMONSTRATED.** The body says that an M6 thread refuses at 1e-6. It does not say that the suite is red there. The base's seven short `screw_walls_cut_square` tests also fail at 1e-6 (run on `3d8265854cb`), so the redness is inherited and this unit widens it. `ci-filter` also selects `screw_walls_cut_square::` at 1e-6 before a merge, so `a_wall_stands_to_a_surface_as_its_section_says` and `what_is_not_cut_square_is_refused` would be red at the gate; both are red on the base too. The tests hold no ε case for a disclosed refusal.

**MINOR 8. A test's wall count is its own output. BY-INSPECTION.** `crates/sweep/tests/screw_walls_turned_and_bored.rs:204`, `:211` and `:219` count the walls of the result with `turned_walls`, then pass that number as the count expected. `assert_eq!(walls, count)` cannot fail there. The volume is a real check.

**NOTE 9.** `a_cylinder_may_stop_anywhere_along_the_thread` always runs its tool out of the far end, so no sweep test measures a wall whose part is *given back*. With the sign forced to "taken", the sweep suite stays green. Topo's unit test does catch it, and my random probe covered those poses with right volumes. DEMONSTRATED.

**NOTE 10.** The refusals at ε 1e-7 are all 84 of 84 coaxial M-size cuts, not "most", while 28 of 28 square cuts pass there. The body's "the base's square cuts mostly refuse there too" does not hold at 1e-7 for these sizes. DEMONSTRATED.

**NOTE 11.** `C−T` where the two overlap by 11 to 100 ε returns a body whose `mass_properties` then refuses. It also happens where only the base's square cut is involved, so it is the base's. DEMONSTRATED.

**NOTE 12.** Speed off the 20-turn case: one `T−C` of a twisted bar took 134.5 s with my deep checks (s13 k2). DEMONSTRATED; the row covers long threads only.

**NOTE 13.** `ci-filter` prints that `screw_walls_turned_and_bored.rs` is a helper that no `#[path]` line includes, although `tests/all.rs` has its `mod`. I did not find out whether that notice costs a run. BY-INSPECTION.

## Mutants

Run at ε 1e-9 on the 11 short tests of both screw suites (all but `a_plane_cuts_a_wall_at_any_height` and the 20-turn quarters), then on unit tests: 109 of geom-brep, 288 of topo. "Survives" means green in both, except where the row says otherwise.

| Mutant | Result |
|---|---|
| `Heights` slack inverted | killed (2 tests) |
| `Shared` read as `Touch` | killed; one test also ran past 200 s |
| `Touch` read as `Shared` | killed, only by `a_wall_stands_to_a_surface_as_its_section_says` |
| `Crosses` with any height read as a touch | killed, only by `what_is_not_cut_square_is_refused` |
| last column dropped | killed (4) |
| column moved by 2e-8 of `u` | survives, but the move is under ε: no evidence |
| column's sine times 10 | **survives** |
| certificate: `off_round` zeroed | **survives**, at 1.37e-12 also (3 tests) |
| certificate: `pad` zeroed | **survives**, at 1.37e-12 also (3 tests) |
| strips' sum: every part taken | sweep suite green; killed by topo's unit test |
| strips' sum: way of the walk swapped | killed (both) |
| strips: boundary defect zeroed | **survives** (sweep and geom-brep; topo not run) |
| side at infinity: other faces ignored | killed (2) |
| side at infinity: never granted | survives at 1e-9, killed at 1.37e-12 |
| side at infinity: reach short by 3 µm | **survives**, at 1.37e-12 also. The test's nearest point is 2 µm past the crest, where both answers are `Out` |
| `parted_run` never taken | killed (`a_column_beside_a_knot...`) |
| end slivers kept | **survives** |
| last stretch of a column dropped | killed (4) |
| edge on a column not known as such | killed, only by the near-crest shank test |
| known row dropped, so read by the column | **survives**: a second road to the same answer |
| wall's bend for the arm, over 1000 | **survives** |
| bend along a column negated | killed (3) |

**The three ε.** 1e-9: every short test ran and passed, and the first and last 20-turn quarters passed; the second and third were still running at my 540 s limit. 1.37e-12: all five short tests of the new file pass; `a_shank_nearly...` takes 264 s. One of them partly stands down: `a_point_beside_a_long_thread...` accepts `RayExhausted` for points in the tapped block when ε < 1e-10 (`screw_walls_turned_and_bored.rs:266`), which the comment says. 1e-6: red (finding 7).

## The claims

1. **Wrong body: held.** 525 random booleans (3 stances, both hands, leaning, ends below, at, in and past), 14 ISO sizes, 5 ε. No wrong volume, solid count or mesh, and STEP always exported with the right face count. 70 volume enclosures were wider than 1e-4 relative, and all held the truth.
2. **Heights: held.** Gaps and overlaps of 0 to 100 ε, axis off by about ε, leaning faces: nothing wrong beyond ε. Many refusals.
3. **Columns are the section: held, with finding 4.** Against dense sampling no crossing was missed, miscounted or misplaced, and no sine bound was broken.
4. **A strip's measure: held** for volume and mesh. `MassProperties` has no moments to check, so that part of the claim has no subject. A wall with a window is not measured (finding 3).
5. **Side at infinity: held.** 319 points against each of 5 bodies, two threads on different axes and hollow bodies among them.
6. **General readings: held where reached.** 148,000 random rational and non-rational splines, spans ending 1e-16 to 1e-4 from a knot, against planes, cylinders and spheres: about 120,000 answered, none wrong, 28,000 refused. I read `spline_wall.rs` and `chord_join.rs`, but no spline wall other than a screw's was run through them.
7. **Refusals: broken.** Findings 1, 3 and 4. All are typed. The recourse named for the crest's radius works at 2 µm (run).
8. **Order, hand, position: held.** Over the ISO sizes the two hands agree to about 8 digits in the margins. In the random runs refusals nearly always covered both operand orders, and no two orders gave different bodies. Far poses were few.
9. **Rows: true as far as they go; incomplete.** The four rows read right against the code, and `work.py lint` passes. Findings 1, 3 and 5 are on no row.
10. **Tests can fail: partly.** The table above.
11. **Structure: held, BY-INSPECTION.** A cone's answer has its place in `Standing`, and `AgainstScrew` already carries both rows and columns. `KnownLine` holds iso-lines only, which the cone's row says. The crest's own radius needs a stand that `Along` cannot be until finding 4's two meanings are parted.

## Deviations

- Disclosed: crest and root radius, cone, coarse ε, long threads' time, `RayExhausted` at a tight ε, topo's slow set not run.
- SILENT: findings 1, 3, 5 and 7, and the two meanings of `Along`.

## Scores

- **Idiom and structure: 4.** One place decides how a wall stands to a surface, and sections, contacts and edges all ask it. Two readings of the radius sit side by side in `stand.rs`.
- **Test quality: 3.** Closed forms, both hands and leaning poses. But one thread size, a count compared with itself, and proof charges that nothing tests.
- **Honesty of docs and comments: 4.** Limits, costs and a withdrawn try are told plainly. The body's list of what refuses is presented as whole and is not.

## Style

Questions exercised: Q1 to Q8. For Q3 to Q8 I read only the changed code. The class is given in brackets. **The three that matter most are S1, S2 and S3.**

- **S1 (most). `ScrewStand::Along` is two answers.** `crates/geom-brep/src/screw_stand.rs:81`, `:473`. Its doc describes a decided fact, but it is also what "the net did not read" becomes. A reader who adds the crest's radius will build on it as a fact. *sure* [a name that covers two states]
- **S2 (most). The same radius is read twice.** `crates/geom/src/surfaces/screw_fit/stand.rs:66` and `:155`: `read_radii` and `columns_at` each bound the section's distance with the turn's root, the slack and the skew, and `off_radius` at `:296` does it a third time with its own slack. Three charges must stay equal for the certificate to agree with the search. *sure* [near-duplicate logic]
- **S3 (most). "Is this loop a simple polygon of rows and columns" is asked two ways.** `trim_rectangle` rejects a repeated corner, while `stepped_parts` (`crates/topo/src/props/quad_lane.rs:1543`) has its own pairwise test. A rectangle is the four-sided case of the second. Which faces take which lane depends on both. *likely* [parallel roles]
- **S4.** `same` (`stand.rs:204`) and `equal` (`stand.rs:240`) are one closure written twice, forty lines apart. *sure* [duplicate]
- **S5.** `T::from_f64` with the same "owed" marker stands at `screw_stand.rs:146`, `:332` and `:382`, and again in `chord_join.rs`. `bound` at `:382` is the helper for it, and is private to `Standing`. *likely* [a helper beside its copies]
- **S6.** `ssi/square_row.rs`, `SquareRowRead` and their errors now speak of columns and of a cylinder. The file's name and its decision's name are still the square row's, so a log line about a column says `SquareRow`. *sure* [a name that the code outgrew]
- **S7.** `limbs` and `column_limbs` in that file end in the same certificate literal, and differ in what they charge. The two will drift, the more so because only the first has tests. *likely* [near-duplicate logic]
- **S8.** `crates/geom-brep/src/within_band.rs:656-658`: the closure in the macro is indented against its surroundings, where rustfmt does not reach. *sure* [formatting]
- **S9.** `without_end_slivers` answers an `Option` that is `None` only for an empty list, and `composite/walk.rs:283` hides that with `unwrap_or(shadow)`, though the lines above have just refused an empty list. *sure* [a branch that cannot happen, handled quietly]
- **S10.** `near_end`, `past_the_end` and others now take a slice, and each opens with a refusal for "holds no piece" (`composite/walk.rs`). `whole` indexes the same slice bare. One non-empty type would say it once. *likely* [an invariant held by repeated checks]
- **S11.** `parted_run` runs before the walk and `near_end` is also called from inside it, so an end's meeting is made at two places. The module docs still tell it as "read once, here". *likely* [comment and code part ways]
- **S12.** `carried_chord_spec` in `crates/topo/src/chord_join.rs` learns which side holds the wall by asking whether `mine` has a screw. The component that states the line knew this when it was made. It works because no two screws' walls yield a line today. *unsure* [a fact re-derived downstream]
- **S13.** `depth >= 3` in `columns_at` has no name and no reason beside it, while `HALVINGS` has both. It is the number behind finding 4. *sure* [a bare constant]
- **S14.** `past_a_screws_faces` (`crates/topo/src/solid_contain.rs:1405`) stands beside `past_every_reach`: two grants of the side at infinity, one general and one for screws. A reader has to work out why the second is not a case of the first. *unsure* [parallel roles]
- **S15.** The same "cover-reader: refuses" comment is written twice within four lines, at `solid_contain.rs:1438` and `:1441`. A gate probably wants it so. *unsure* [a comment for a tool]
- **S16.** `a-long-threads-column-is-certified-chord-by-chord` is an issue about time that opens at P1 and holds a second problem, `rehome_rings` at a tight ε, with a different cure. *unsure* [two problems in one row]
- **S17.** `Pose`, `made`, `holds_walls`, `m6_climb` and the M6 constants are shared by one suite reaching into two others with `super::`. The fixtures have no home of their own, and fixing them on one size is how finding 1 went unseen. *likely* [shared code living in one of its users]

## What ran, and what did not

- Ran: random booleans at seeds 11, 12 and 13 (stances 1 and 2 stopped at 240 s; 525 counted); ISO sizes at ε 1e-7, 1e-8, 1e-9, 1e-10 and 1.37e-12 (the last cut off at 200 s); R/p ratios; near-touching heights; points; columns against sampling; the stray of a column; 180,000 walk draws, of which 148,000 were usable spans.
- Ran: the unit's 12 short tests at 1e-9, 5 at 1.37e-12 and 12 at 1e-6; the base's 7 short tests at 1e-6; geom's 10 `screw_fit` tests; 109 geom-brep and 288 topo unit tests, with the mutants compiled in and switched off; `work.py lint`.
- Did not run: the second and third 20-turn quarters to their end; `a_plane_cuts_a_wall_at_any_height` and the 20-turn quarters under mutants; a release build, so I give no timings of my own as release timings; the workspace's full or slow suites; the lints; spline walls that are not a screw's through the booleans; a loft or offset body.
- `newverbs/review-coaxial-qkvzhd-probes` holds the probes, and `review-probes/mutants.py` plants the mutants (`MUT=n`). Nothing in the unit was changed.
- I saw nothing of the other reviewer's.

Started 2026-12-26 16:26 UTC; reported 18:30 UTC. About 10 minutes went to the build queue, held by an orphan of a build that I had stopped myself.

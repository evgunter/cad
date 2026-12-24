# Review A of PR 10486 at `f704d6d0c1`

**Verdict: APPROVE-WITH-FIXES** (into the integration branch). The rule is right, and the stored class agreed with tier 3's on every body I built. The fixes are to the account and the tracker (M1, M2), plus a missing row (m1).

Probes ran at ε 1e-9 unless said, on three trees: base `f6b5e79ea0`, base+meter `a899e87c35`, head. Rows are on `lever/line-hinge-review-a` (`ba4b8068f4`).

## Findings

**M1 MAJOR. The union by operand order reaches ordinary bodies, and the row's record of what was tried is void.** `crates/topo/src/boolean/combine.rs` `graft_solids_impl`; `work/lever/two-doors-read-a-bound-from-below-…md`. DEMONSTRATED (the void trial BY-INSPECTION: I read the edit the row describes, not the author's scratch tree).
- Reach: a tangent line and arc, turned by 0.1 to 1.3 rad, corners typed to 9 decimals, extruded 0.5; lines 0.02 to 0.2, radii 0.05 to 5, sweeps 0.3 and 1.2. 118 of 120 build. A block under them: `profile ∪ block` builds in all 118, `block ∪ profile` refuses `GraftRecertify`/`TangentParallel` in 78. Refusals by radius: 9 of 29 at 0.05, 15 of 29 at 0.2, 25 of 30 at 1, 29 of 30 at 5.
- 15 of the 78 build in both orders on the base alone (line 0.02 or 0.05, radius 1 or 5), so for those it is a regression and not only a newly reachable body. In my drawn-angle sweep (line 0.02 to 1, radius 0.05 to 10, turned 0 to 40ε, depths 0.05, 1, 40) 204 of 420 such unions refuse, and 52 of those build on the base.
- The row says that `.written(SpecEdge::Stored(..))` on the graft's reach was tried and "all 18 refuse still". That edit cannot do anything: the graft's reader is `wedge_reach_unfinished`, and `EdgeReach::bounds` returns `below_only` before it looks at `across`. With a *finished* reader (`edge_wedge_reach_over(src, src_edge_key, …)`, one expression) **all 204 of 204 build and are valid at rest**, and nothing else in the sweep moved.
- With the same edit the 91 refusing unions of the typed set (78 at 9 decimals, 13 at 8) move on to `Euler(RebasedCarrier)`, the row's third door, also `unfinished`. So the next unit is two doors, not one, and the row points it away from the first. I did not run the suites with that edit.

**M2 MAJOR, for the integration and the body, not this diff. Near-tangent joints at ordinary sizes no longer extrude, and "What refuses with this change, against both" does not list them.** DEMONSTRATED.
- The same sketches at lines 0.05, 0.2 and 1, typed to 7, 6 or 5 decimals: the base alone builds 95, 119 and 100 of 120 (all valid at rest). Head builds 0, 0 and 3; the rest refuse `ExtrudeError::SliverJoin` or their profile. The meter refuses the same bodies, so it is PR 10099's to answer.
- By angle: a 1-long line into an arc of radius 1 sweeping 1.5 builds on the base from 11ε to 1e4ε (1e-5 rad), and refuses here throughout; it builds again at 1e-3 rad. The straddle at 40ε (sweep 0.5) is `[8.0e-16, 1.98e-8]`. The lower end is `θ²/2κ`, what the two part by before the arc crosses back. A tangency typed in decimals lands there.
- The body names the full turn at 19ε under "against both", with a base column, so a reader takes the table as complete. One sentence gives the rest to PR 10099 without a size.

**m1 MINOR. The parallelism's bound from above has no row.** `certify.rs` `NORMAL_PARALLEL_ROWS`, `reach.rs` `ReachBounds::narrower_at`. DEMONSTRATED: with `narrower_at` answering from the bound from below alone (a Zero served without the upper bound), all 8,776 fast rows of topo's lib, topo's tests and sweep stay green. No test names `tangent_normal_parallel_straddle`. This is the half of claim 2 that keeps a too-short run from passing as a tangency.

**m2 MINOR. A piece's own station has no row.** `wedge_reach.rs` `Across::PieceOf`. DEMONSTRATED: reading a split's child at its middle instead of the station asked, the same 8,776 rows stay green. The body's mutant 4 (the piece's own span) is caught; this nearer one is not. I have no body whose class it changes, so it may be a missing row and not a live hazard.

**m3 MINOR. The lune row's tier-3 arm is dead.** `crates/sweep/tests/a_lune_on_a_cap_reads_at_its_width.rs` `one_cap`. DEMONSTRATED by a print in each arm, at 1e-9, 1e-6 and 1e-12: every lune-keeping cell leaves by the new `SeamWedge` `continue`, and none reaches `ResultInvalid`. The `Width` each pose is given (`Zero`, `InBand`) is therefore compared with nothing, though the doc says "refuse with `width`". The refusals do tell the two apart (`dihedral_wedge_straddle` against `dihedral_wedge` at `d²/2`). `TieRefused::Narrow` keeps its unit rows in `tied_vertex.rs`.

**m4 MINOR. The closed row overstates.** `work/lever/a-dihedral-along-a-line-edge-…md` closes with "at every door that writes an edge … Three readings stay at the plain reach". The graft (`combine.rs:934`), the rebased run (`euler.rs:4444`) and `set_face_surfaces_certifying` (`attach.rs:374`) write edges and stay too. The body says so of the first two; the row does not. BY-INSPECTION, and M1.

**m5 MINOR. `describe_as_intersections` now skips any error.** `crates/topo/src/test_support_fixtures.rs`: `if !matches!(wedge, Ok(Corner(_))) { continue }` takes every refusal, not the in-band one its doc names, so a fixture that goes wrong keeps chords in silence where it panicked. BY-INSPECTION.

**n1 NOTE. A hand-written rounding allowance now stands under every writing door.** `crates/topo/src/section_run.rs` `ROUNDING = 2⁻⁴⁰` pads the range test in `run_over` and shortens the conic's run in `conic_again`, at `f64`. "No site holds a rounding bound" (geom-core README) is against it, and the gate scans only `f64::EPSILON`. It came with the meter; this PR moves it and widens its callers. Its doc says "nothing at a certified scalar", but `conic_again` applies it there: at `Interval` a unit disc's run reads `[1.9999999999981537, 1.9999999999982088]`, both ends short of 2. The lower end is still a true bound. DEMONSTRATED.

**n2 NOTE. Refused late.** A strip 0.5 wide parting by 11ε, split across its neighbour 0.3 from the crease, parts by 6.6ε there and refuses as `Finish.ResultNotAtRest`. The base builds it, the meter refuses it too. Right by the rule; the user is told of a kernel result and not of the cut. 6 of 6 poses, at three depths. DEMONSTRATED.

**n3 NOTE.** `a_boxed_filleted_rectangle_keeps_its_fillet_axes` (slow set) is red on head and with the meter: `SliverRim`, margin `Invalid`, at ±0.1. It is in the class the body discloses, but the body names none of its 83, so nobody can check a red against it.

## Claims

1. **Held where I built, with known exceptions.** Doors by reading: those named, and `copy_out.rs` `edge_earned` (reads at rest, right), `transform.rs` (carries by isometry, no re-read), `revert.rs`. The unfinished doors are m4's. Stored class against `topo::edge_wedge` on every edge of about 4,200 results at 1e-9 (prisms, line–arc profiles, revolutions; unions, differences, intersections, splits): **no disagreement, no body invalid at rest**. Strips and turns again at 1e-6 and 1e-12: none.
2. **Held** for lines, circles, ellipses, a closed spline, a ring, a hole, a non-convex kite, faces narrow at one end. Run ≤ a dense oracle's·(1+1e-3), and ≥ 0.7 of it at a cut vertex, at three ε. Seams, cones and tori only by the PR's own rows. The Zero side is read right by reading (`section_above`, derived for a line and a circle), and untested (m1).
3. **Held** (by reading and the body's mutants 3, 4 and 9). `kev_describing` gives `Merged { gone }` for members whose faces `gone` does not bound: harmless, since `own` only filters, but not what the variant's doc says.
4. **Held** by reading; no disagreement in any probe.
5. **Held.** Closed edges and one-vertex edges take `t0` on both sides (`Piece::of`, `station_at`, `he_plus == he`). Reading one of the two edges at a join turns 4 sweep rows red and none in topo's lib; my two rows there now do.
6. **Held** by reading, not by a body of mine: a `Corner` implies a definite side at the same run; the turned-back wall takes its bend's side, which is where its material goes. New refusals are possible where the parting is in band.
7. **Held, derived.** At offset `x`, `sin θ ≈ κ_rel·x`. A Zero means `κ_rel·x·min(R, 1/κ_rel) ≤ ε`, so `x ≤ ε·max(1, 1/(κ_rel·R))`; the test's tube is `K` times it. The loosening is what the geometry gives: over `R` such faces part by no more than ε.
8. **Broken as an account** (M2), and the order gap measured (M1). The body's own rows reproduce where I tried them.
9. **Held as far as tested.** No panic in any probe. By reading: the wedge and `sliver_of` now read one narrower run. That no body reaches it is not shown.
10. **Broken in letter by inherited code** (n1). Otherwise held: no new `f64` rounding bound in this diff. `Interval` run lower ends hold; the reading is a bound from below, not an enclosure of the run.
11. **Held by geometry**, except the two weakenings m3 and m5. A chord pillow has no width, so a class over it is empty. The four strip poses part by 1.1ε to 1.2ε, in band. The short-arc unions should build: the rows pin a refusal and say so.
12. **Mostly held.** My nine faults: farther face for narrower (9 red); one of two edges at a join (4); piece at its middle (0 red); no bound from above (0 red); `EndOf` at an end (1); a conic's second crossing missed (7); a join leaving out one edge (5); a gap never clear (5); the stations' run dropped (3). Faults 2 to 4 ran over the fast sets of topo and sweep, the rest over the rows nearest, none over the slow set.
13. **Broken in part**: m4, and the trial in M1. The *Not yet* in geom-core's README is true.
14. **Held as far as checkable.** The commits named are ancestors of the head. `1306eef33f..f704d6d0c1` holds no kernel source beyond one test module. CI ran only its merge-ref and filter jobs on the draft. Suite counts not rerun.

## Deviations

- Reported: the jet tube, the three plain readings, the graft and the rebased run, `describe_edges`.
- Not reported: `max_residual` for a tangency now records the parallelism over the run from below, a smaller number than before. The one consumer I found (`cell_region.rs:658`) reads crossings, so nothing moves.

## Using it

- Scope is right: one enum at the writing doors, and the call sites got shorter. What is left is one kind of thing, the `unfinished` readers.
- `EdgeReach::written` on an unfinished reader is accepted and does nothing. That would explain the author's trial, and it can catch the next caller.
- `SliverJoin` tells the user of a sliver on a joint a thousand times ε off tangent.

## Rubric

- **Idiom and structure: 4.** `SpecEdge` replaces an `Option` and says what each door writes; `Across` keeps the reading in one place. The silent no-op costs the point.
- **Test quality: 3.** Strong rows with named mutants, written where none held; but two surviving faults on the new reading, and a dead arm.
- **Doc and comment honesty: 3.** The body is unusually frank about what did not run. Against it: a void trial recorded as evidence, an overstated closing line, four stale lever statements.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6.

- **[matters most] Q5, `crates/topo/src/wedge_reach.rs:673` (`written`), `:760` (`bounds`).** `written`, `through`, `at_an_end` and `across` promise that the run across is read, and on an `unfinished` reader all four are dropped without a word. The type is the same for both readers, so the call reads as if it worked. Class: builder methods whose effect depends on a flag set elsewhere. *Sure.*
- **[matters most] Q4, the lever `1/κ_rel` stated alone.** `crates/geom-brep/README.md:513` (the tangency clause), `crates/geom-brep/src/certify.rs:228` (`CertCheck::TangentParallel`, with "ε·κ_rel" beside it), and `crates/topo/src/boolean/contact_verify.rs:885` ("verbatim what the edge certifier uses", which this PR made false). The audit doc was updated and these were not. *Sure.*
- **Q4, `crates/topo/src/boolean/slit.rs:2747`.** `walls_inside` is still said to be "levered at the edge's chord", above the code this PR moved to the narrower run. It also does not say that a side can now be the bend's. *Sure.*
- **Q4, `crates/geom-brep/src/certify.rs:690`.** A refusal's doc sends the reader to `classify_dihedral_across`, which has only test callers left. *Sure.*
- **Q1, `classify_dihedral`, `_across`, `_at`, `_reported`.** Four public doors that differ in how the station is named, one of them kept for tests alone. A new caller cannot tell from the names which the kernel uses. *Likely.*
- **Q1, `wedge_reach(…).written(Stored(e))` against `edge_wedge_reach_over`.** The same reading spelled both ways: `splitting/finish.rs:2690`, `boolean/ops.rs:3958` against `replace_face.rs` and `offset_*.rs`. *Likely.*
- **Q3, `a_lune_on_a_cap_reads_at_its_width.rs:87`.** On its refusing cells the new branch goes red only if the predicate's name changes, whatever width was read. Class: a pose's expectation dropped as its refusal moves to an earlier layer; the short-arc rows do this right, by variant. *Sure.*
- **Q2, `crates/topo/src/section_run.rs:239`.** `ROUNDING`'s comment asserts a size "well over the rounding" and an absence "at a certified scalar"; the first is argued nowhere and the second is false in `conic_again`. *Sure.*
- **Q6, plain reach for "one face on both sides".** The reason given ("the edge ends that face nowhere") says why no run exists, not why the farther reach is the safe stand-in. *Unsure.*

## Rows I would keep (`lever/line-hinge-review-a`)

- `section_run::rows::a_cut_edges_run_at_its_vertex_is_the_whole_edges_run_there` and `…_is_from_below_at_interval`: red if a join reads one edge alone.
- `a_profile_typed_to_nine_decimals_stands_at_rest`: `every_edge_is_stored_as_tier_3_reads_it` (green); `a_block_joins_it_in_either_order` (ignored, red: M1); `a_sketch_typed_to_six_decimals_sweeps` (ignored, red: M2). Clippy and the gates were not run on them.

Isolation kept: I did not see the other review or any comment on the PR.

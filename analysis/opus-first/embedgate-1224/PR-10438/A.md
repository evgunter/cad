

**Verdict: NOT-MERGEABLE-AS-IS.** One slow-set row is red on this head because of the PR, and it falsifies a sentence of the body. No crossing pair was certified and no region dropped a face point in anything I ran.

Line numbers are the frozen head's. "Run" means run on this head with my hooks inert unless a mutant is named.

## Findings

**MAJOR 1. A slow-set row is red, and a corner that no cell reads is no longer refused at once.** Sure, run.
- `injective::lens_reading_rows::two_arc_horn_rows::a_two_arc_horns_reflex_twin_or_untied_horn_is_refused_as_untied` fails: pose θ 4.1, radii (0.5, 0.25), outer shared, face all round reads `Local(None)` where it asserts `Structural`.
- It is green with the fallback in `present_corner` off, and green with only `(Structural, Declined::Here) → Local` off (`crates/topo/src/injective.rs:17047`). I built no base topo binary; the comparison is by those two switches.
- Cause, by inspection: step 1 (`injective.rs:17336`) reads the sign of the tangents' cross product off its enclosure with no band. For two arcs tangent to rounding the sign is noise.
- Probe: 4 of the 16 untied horns in that pose read `Local` at all 12 cell sizes, down to 1e-12 of the row's cell; main refuses each at once. None was ever read, so no wrong region.
- Plane corners 1e-6 to 1e-12 rad off 0 or off π likewise answer `Declined::Here` at every size to 1e-8.
- So the body's "A corner no smaller cell reads is still refused at once" is false, and "does it end?" is answered only by the depth floor.
- That mapping is needed: with it off, sweep's `a_drum_with_a_ring_about_its_axis_across_its_rim` goes red.

**MINOR 2. Lines no row guards.** Sure, run.
- `from = start.lo().min(0.0)` → `0.0` (`injective.rs:17456`, "the lesser of the two columns"): survives the 28 new rows, the changed rows and my oracles. The body discloses only the graze mutant (`:17411`), which also survives.
- `on = of.surface` → `by.surface` (`crates/topo/src/validate.rs:10001`): survives 283 tier-3, validate and rest_facts tests. `an_edge_is_kept_on_a_surface_by_the_sum_of_two_distances` (`tier3_tests.rs:2304`) uses two planes with no row, so its sum is symmetric. The body's "pinned on planes only" is, at tier 3, pinned nowhere.
- `across_the_line` returning `None`: all 1,111 `injective::` tests pass but the horn row. 12 of my 2,464 fixture cells lose their certificate, so it still does work.

**MINOR 3. Text that is not true.** Sure, inspection.
- `work/embedchart/two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator.md:67-69` says the P0 row "closed" and that `along_the_next_edge` stands "in `across_the_line`'s place". The row is `status: open`; `across_the_line` is live and asked first (`injective.rs:27282`).
- The fold-back row, line 28, says "the reading that `along_the_next_edge` replaced".
- Correction to the dispatch: claim 7's "it replaces `across_the_line`" is wrong in the same way.
- Stale comments: `injective.rs:6153-6155` (the carrier arm signs a row "only for" `wall_row`), `:28130`, and `:65667` ("none kept" on `notch_facts`, which now keeps the fact).
- `crates/topo/README.md:1019` has no *Not yet* for edges that keep no fact, though the row exists.

**NOTE 4.** The body's claim 1, "no f64 rounding is in them", is not literally so. The carrier's bound is limb 2's at the body's scalar, on a twin frame formed there. Measured on a tilted cylinder 1 to 9,000 m off the origin: the f64 and `Interval` bounds differ by at most 1.2e-16 m. Immaterial at 1.37e-12. Sure, run.

**NOTE 5.** Claim 2f and the body's claim 3 guard numbers no reader takes. A spline `of` is skipped and a spline's row is not `Projected`, so `each_within` (`crates/geom-brep/src/certify.rs:7263`) and a chart proof's `off()` feed no fact. `hull_sup` is the wider over the operands (`ssi/certify.rs:4522`), so it bounds each. Likely, inspection.

**NOTE 6.** Claim 5: against the exemption switched off, 14 coarse cells go refuse → split, and all certify smaller. Where the fact holds and the arm never signs, the cost is the floor: the PR's own tracker row records 2,016 splits against main's 127 at 1.37e-12. The body's "Limits" names only the no-fact case.

**Not falsified.**
- *Claim 1*, my oracles. Plane: random cubics, a line at any angle, 1,396 corners read, 80,847 face points, none dropped. Cylinder with a curved next edge: 396 read, 34,652 points, none dropped. Near 0, π and 2π: never read at or past a straight angle. The oracles go red with step 1 off (2,716 bad) and with the shared edge's advance off (13 bad).
- *Claim 2a to 2e*: all seven geom-brep mutants are caught (pass as zero, no sum, image zero, other key, wrong projection, closed form as bound, limb 2 zero).
- *Claim 3*: letting the fact cover a run is caught.
- *Claim 4*, inspection only: the arm proves that the presented face meets the other *surface* only in the strip, so the other face's shape cannot matter.
- *Claim 6*: 282 cell pairs holding a second crossing (four vertex positions, seven slopes, cells 1.2× to 60×, either order): all split.
- *Claim 7*, 2,464 fixture cells against fallback and second reading both off: 548 split → certified, none certified → other, none split → refuse.
- *Claim 8*, ε 1e-9, depth 40, 65,536 pairs. Head: 16 of 16 `Embedded`. Base `d07c30b`: 15 of 15 run refuse `Departure`, so main frees none of them; two donuts did not finish on base before I stopped it. Counts differ from the body's table on both sides:

| body | base | head |
|---|---|---|
| ring less drum | R 6,721 | E 1,738 |
| drum ∪ ring | R 1,844 | E 1,446 |
| drum less ball 0.2 | R 1,671 | E 637 |
| drum less rod | R 361 | E 367 |
| two donuts | not finished | E 4,553 |

- *Claim 9*: caught are step 1, either edge's advance, reach, vertex gap, other copies, and the three exemption variants.

## Ratings
- **Idiom and structure: 3.** One sound argument in one place, but a third reading of the same region and three bare-`f64` wrappers into `Bound`.
- **Test quality: 4.** Randomised region search and both-order rows; three lines unguarded and one row symmetric.
- **Honesty of docs and comments: 3.** Limits are mostly disclosed; one body sentence and two tracker sentences are false, three comments stale.

## Style
Exercised Q1 to Q8. The first three matter most.

- **Q1** (sure): three readings stop a curve at its vertex: `graph_read`'s fold-back, `across_the_line`, `up_to_the_vertex`. Only the fold-back has a row. `lean_read` (`injective.rs:63979`) was re-pointed, which is why nothing pins `across_the_line` now. Look also at `quadrant` beside `in_columns`.
- **Q2/Q7** (likely): `SpanBound` says "built of an enclosure alone" (`off_by.rs:19`), yet `certify.rs:7200`, `locus_certificate.rs:138` and `within_band.rs:245` each wrap a bare `f64` as `[0, x]`. The plane-and-spline lane's `hull_sup` folds in a row's envelope taken at the body's scalar (`edge_nurbs.rs:2223`). No fact reads it today; the type does not stop one.
- **Q7** (sure): `image_within(on, None, …)` means "a plane's projection" and takes the pair's other key. Only the caller's `owed` test (`validate.rs:9998`) makes that true.
- **Q3** (sure): `missed_along_the_next_edge` allows 1e-4 on the rectangle, so no row sees a column lost at the vertex.
- **Q4** (sure): `unsigned_by_row`'s locus rests on "no smaller cell is signed by the partner's carrier along a row" (`:28130`), which this PR ends. The code is right; the sentence is stale.
- **Q5** (likely): `LocusCertificate::same` now compares `off()`, for proofs whose `off()` nothing reads.
- **Q6** (sure): no tracker row for the 16 `PLACES_ALONG`, the graze mutant, or the tier-3 pin. The measurements "0.214 ε" and "128 of 200" have no register.
- **Q7** (unsure): `Declined::Here` becomes `Local(None)`, so the walk gets no axis to halve.
- **Q8** (unsure): `in_columns` takes nine arguments under a clippy allow, in an 89,000-line file.

## Not checked
- ε 1e-6 and 1.37e-12; the gates, clippy, the doc gate; any suite beyond the filters named.
- Sphere, cone and torus carriers in my own oracles: mine are a plane and cylinders.
- A periodic seam and a turn on, beyond the PR's helix row under its mutant.
- The "without the fact" column and the donut-and-bar bodies.
- Graft, gathering, turn, mirror and edge split beyond the PR's own row.
- The base's topo tests.


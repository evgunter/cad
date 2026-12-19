# Review of PR 9597: the Boolean's gathered cones take the direction picture

Frozen head `c09532049ebe1bce0290902dbc3e879a1d3b424f` (the checkout was that sha), merge base `ce93c607bac7fc6022a15c1761b044fe1c77ea7a`.

## VERDICT: APPROVE-WITH-FIXES

The four sites are converted as the row asks, and on topo's suite at the default ε every gathered-cone verdict equals the base's (I re-took that). Two things stand between the head and a merge:

- a class of bodies outside the suites moves, part of it to a new refusal, and the body reports none (MAJOR 1);
- the unit's change at its one consumer, `Dir::of_bound`, and at the corner divider can be undone or made unsound without any of topo's 5,358 gate tests going red (MAJOR 2).

Neither is a wrong reading in the code as built.

## Findings

### MAJOR

**MAJOR 1. A class of verdicts moves outside the suites, part of it to a new refusal, and the body says none moves.** `crates/topo/src/link/dir.rs`, `Dir::of_bound` (the `Conic` arm); `crates/topo/src/boolean/vtxfac.rs`, `cone_classes`. DEMONSTRATED. Confidence: sure of the move on the fixture, likely that a real body reaches it.

A curved edge whose extent from below is longer than its reach from the vertex was a point at the extent on the base and is a direction over the reach on the head. The PR's own departure row holds such an edge: the oblique rim reads extent 20, reach √101 from below and under 11.5 from above. Over that edge, a tilt whose reading is past the band at 20 and inside it at 10 to 11 is `Out` on the base and a refusal on the head; a tilt inside the band at 20 and under its zero at 11 is a refusal on the base and `On` on the head. The suites cannot show either: every hand fixture and every fuzzer in the diff sets `reach: Exact(extent)`, and the first half's own figure was 706 of 706 suite departures with the old lever equal to the reach. The row's acceptance sends a newly refusing class to Ev before the unit lands, and the first half did exactly that for the census link.

The probe is the two-cubes fixture with unit edges made 40 long and the vertex's own edge a `Conic` (`extent` 20, flat bend), leaving along `(t, −1, t)`, at ε 1e-9 (`Band { zero: 1e-9, escalate: 1e-8 }`). Same test on both trees, `cargo nextest run -p topo --profile ci -E 'test(review_probe_two_cubes_and_a_curved_bound)' --no-capture`:

| tilt `t` | base (point at 20) | head, reach [10.05, 11] | head, reach [10.05, 30] | head, reach exactly 20 |
|---|---|---|---|---|
| 6e-11 | refuses (`link_plane`) | `On` | refuses (`link_plane`) | refuses (`link_plane`) |
| 8.5e-11 | refuses (`link_plane`) | `On` | refuses (`link_plane`) | refuses (`link_plane`) |
| 1.2e-10 to 3e-10 | refuses (`link_plane`) | refuses (`link_plane`) | refuses (`link_plane`) | refuses (`link_plane`) |
| 6e-10 | `Out` | refuses (no predicate) | refuses (no predicate) | `Out` |
| 8e-10 | `Out` | refuses (no predicate) | refuses (no predicate) | `Out` |
| 1.2e-9 | `Out` | `Out` | `Out` | `Out` |

The window is narrow (a factor of at most 2 in tilt, since an edge's diameter is at most twice its far distance from any of its points), and the base's `Out` there was read past the edge. That is an argument for the head, to be made to Ev with the class named, not a reason to report no move.

**MAJOR 2. The reach the cone reads can be undone or read from one side at its consumer, at three of the four sites and at the corner divider, with the whole topo gate suite green.** `crates/topo/src/link/dir.rs`, `Dir::of_bound`; `crates/topo/src/boolean/vtxfac.rs`, `cone_classes`; `crates/topo/src/boolean/recl.rs`, `resolve_edge_edge`; `crates/topo/src/boolean/sectors.rs`, `line_fans`; `crates/topo/src/star/walk.rs`, `Orbit::corner` (`turned`). DEMONSTRATED. Confidence: sure.

Each mutant was run against `cargo nextest run -p topo --profile ci` (5,358 tests, 5,361 once my own rows were in the tree; the only red is `the_link_decides_only_through_its_doors`, which scans my instrument's source and is red with no mutant too). Ten of my sixteen survive the PR's tests here and an eleventh, N, is under MINOR 2:

| mutant | site | result |
|---|---|---|
| F2 | `of_bound`: a `Conic` read at `Exact(extent)`, the base's lever | survives |
| F | `of_bound`: a `Conic` read at `Exact(reach.above())`, from above alone | survives |
| B | `walk`: a corner's divider at `next`'s reach, not the lesser | survives |
| C | `walk`: a corner's divider at `Exact(min.below())` | survives |
| C2 | `walk`: a corner's divider at `Exact(min.above())` | survives |
| J | `cone_classes`: the queried edge at `Exact(reach.lever())`, the base's lever, with no far vertex | survives (red only on my added row) |
| K | `resolve_edge_edge`: the flanker's representative at `Exact(reach.lever())`, with no far vertex | survives |
| L | `resolve_edge_edge`: the line at `Exact(arm.above())` | survives |
| I | `line_fans`, `Start`: the opposite ray carried to the sector's other bound's extent | survives |
| I2 | `line_fans`, `Across`: the line's opposite ray carried to the start bound's extent | survives |

Killed by the PR's rows: A (`own`'s reach alone, by the reflex row), D (the cut's weights swapped) and E (a cut at the greater of its bounds), both by the cut row, G (`Dir::opposite` from above alone, by the opposite row), and H (`fans` reading a corner's start ray off its end's support, by more than forty tests).

F2 removes the unit's whole effect on a curved bound and F and L are the unsound direction (a definite sign claimed at the bound from above). J and K put two of the four sites back on the base's lever. I and I2 show that "the opposite ray over the extent of the ray it mirrors" is pinned on `Dir::opposite` and not on which ray `line_fans` mirrors. The body's M1 is killed only at the mint (`Departure::support`), by a row that never builds a cone; nothing reads a `Conic` whose reach differs from its extent through `of_bound`. B survives because `a_reflex_corners_bisector_reads_its_shorter_edges_reach` walks one corner in one orbit order: its `next` edge is the short one (my mutant A, `own`'s reach alone, is killed by it, reading 3). C and C2 survive because every divider the suite reads stands between two chords, whose reach is exact.

Two rows that kill F, F2, J, A and B are under "Rows the fix pass can lift"; both pass on the head and were run red under those mutants. I did not build a reflex corner between two curved edges, a line cone with a curved line, or a line cone whose two bounds differ in length against a probe in band, so C, C2, K, L, I and I2 have no row here.

### MINOR

**MINOR 1. The hosted gate is red on the frozen head, on a row that is red on the base, and the body does not say so.** `crates/topo/src/boolean/offer_rows.rs`, `every_withdrawn_tolerance_stays_withdrawn`. Confidence: sure.

Run 50440653741's job `slow set (the tests this diff adds or edits)` ran 19 tests and failed one (`transverse_frame_reach_past_tangency: at 4.95e-10 the withdrawn offer meets MarchRefuses(...): Pass`), so `gate ok` concluded `failure`. The row was selected because the diff adds one line to `offer_rows.rs`. I ran it on both trees: red on the head, red on the base with the same message, and it is open on main as `work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`. The body's local slow selection, `test(/^(boolean::(cone_fuzz|offer_rows|…)/)`, cannot match it: the test's path is `boolean::refusal_routes::offer_rows::…`, so its "328/328" holds neither of that file's two slow rows.

**MINOR 2. "It refuses loudly, and only there" is pinned by no row, and the `None` has a second source.** `crates/topo/src/star/walk.rs`, `Orbit::corner` (`reach = n.map(|_| turned)`) and `Star::cut_reach`. The first half DEMONSTRATED (mutant N survives), the second BY-INSPECTION. Confidence: sure of the mutant, unsure the second source is reachable.

Mutant N hands an apex divider the corner's lesser reach instead of `None`; the whole suite stays green, so the four `ClassificationInvariant`s are untested either way. Separately, `cut_reach` returns `None` for a cut in a tangent plane where `Spread::weighted` meets a weight of no single sign or `Spread::far_side` a sum that is not positive, and `Divider::reach`'s doc says so ("and for a cut whose far side has no extent"). That divider reaches `fans` as "a partner's divider has no extent", in the kernel-defect family, for what at `Interval` would be a conditioning refusal. The weights are the two readings `tangent_extrema_inside` already decided inside against the band, so I could not make a body that gets there.

**MINOR 3. A corner's divider is not always turned at or past half a turn, and the filed open point does not name this site.** `crates/topo/src/star/walk.rs`, `Divider::reach` doc and the comment above `turned`; `crates/geom-brep/src/sector_shape.rs`, `sector_shape`. BY-INSPECTION. Confidence: likely.

`sector_shape` takes the straight rung whenever `sin θ` levered at the arm reads Zero or is unsettled, on either side of half a turn, and divides at `n × b̂`. For a corner just under half a turn that divider lies inside the wedge, where the README's sub-bullet reads the segment joining the two far points (which there passes within the band of the vertex), not the lesser. The body's "always at or past half a turn" and the doc's "turned past half a turn" overstate it. The open point `a-reflex-corners-turned-rays-read-at-the-lesser-bound` names `link::corner_fan` alone; this unit adds a second site reading the same lesser and the row was not extended.

**MINOR 4. `line_fans`' line inside a sector is read at the line's own reach, where the row's sentence on cuts has the wedge mint it.** `crates/topo/src/boolean/sectors.rs`, `line_fans` (`LineSheet::Across`). BY-INSPECTION. Confidence: unsure.

In an `Across` sheet the line parts sector `i`'s plane, so within that sector it is a direction drawn between `start` and `end`. The row says a cut drawn in a wedge "reads the wedge's far side along it, minted by the wedge". The built ray is `Dir::of_bound(axis, axis_reach)`: the reach of whichever solid's edge the common line is, which need not be an edge of this sector's solid. The base did the same with a point, so no verdict moves; the body describes the site and lists no deviation. Mutants I and I2 (MAJOR 2) carry the opposite ray to another bound's extent and nothing goes red, so no row holds this site to either reading.

### NOTE

**NOTE 1. One edge is read at two levers inside `cone_classes`.** `crates/topo/src/boolean/vtxfac.rs`, `cone_classes` (`given_side(dir, reach, …)` beside `Dir::of_bound(dir, reach)`). Confidence: likely. The given sides come from the bound-side reading at `BoundSupport::lever`, a curved edge's extent from below; the cone then reads the same edge over its reach. In the probe at `t = 6e-10` the side is given as decided at 20 while the cone's own reading over 10 to 11 is in band, and the refusal carries no predicate. The row leaves the bound-side reading to part B, so this is expected, but its bullet "`reads_given`'s given sides are the bound-side reading's at the bound's own reach" now names two different lengths.

**NOTE 2. The two-cubes row's fixture arm is always 1e-6.** `crates/topo/src/boolean/vtxfac.rs`, `two_cubes_an_edge_off_a_long_edge_is_read_beside_a_short_one` (`arm: fixture_lever(1e-6_f64.min(start.norm().min(end.norm())))`). Confidence: sure. Every edge is at least 1e-6 long, so the face between the two unit edges also gets an arm of 1e-6. With each face's arm the lesser of its own two edges the row reads the same (`Out` built, a refusal under the least-of-cone mutant), so the expression only misleads.

**NOTE 3. The tie's soundness without its two acts was argued, not tested.** Confidence: unsure. The row asks this review to test that twice the tie over-charges. I read it (two apices each within the tie of `p`, and a reach re-read at `p` moving a reading by at most the tie times a sine) and built no body.

## Per claim

- **C1, no verdict moves.** Stands on what was measured (executed): 14,752 verdicts over 206 topo tests at ε 1e-9 equal the base's, test by test (`Material` or the refusing predicate, at both sites, f64 and `Interval`). Falsified as a statement about bodies: the meter could not see a curved bound whose reach differs from its extent, and one moves (MAJOR 1). Equality is the expected outcome for chords (the point picture already drew the farther point in to the nearer's distance); for curved bounds and cuts it is the suite's blindness. I did not re-take 1e-12 and 1e-6 or sweep, verbs and pncad, and I logged verdicts, not decisions by reader.
- **C2, each reach is the extent the rule names.** Stands (read only, with the record rows run): a chord exact with its far vertex; a curved bound's `EdgeReach` at both bounds; a turned divider at the lesser at both bounds (`LeverBounds::min`); a cut at `1/(a/lₑ + b/lₛ)`, which I re-derived from `cut_reach`'s weights; the opposite at the same bounds. Two reservations: MINOR 3 (a straight corner under half a turn) and the filed open point that the far points' segment is the face's far side only where the face is convex there, which a cut now reads up to twice as far as the base's lesser.
- **C3, the lever.** Stands (executed). The sub-bullet "Two directions" is a verdict between two directions at their lesser; a third ray's extent is not the extent that verdict is used over. I planted the least of the whole cone in `cone_classes` (every ray and the query carried to it): the two-cubes row goes red with `EdgeInBand` on the face `x = 0`, no predicate, as the body says, with the fixture's arm or each face's own.
- **C4, the apex divider.** Stands as unreachable (read only): `cone_classes` takes the nappe path before `fans` where any partner sector is at an apex, `resolve_edge_edge` refuses every sheet's sector through `BoolSector::plane` before `line_fans`, and a queried edge is an `end_edge`. Not pinned, and not the only `None` (MINOR 2). I found no body.
- **C5, what stays on the point picture.** Stands (read only): `BoundSupport::point`'s production readers are `fan::face_side_code` and the nappe path of `cone_classes`; `Conic` is minted in `Departure::support` alone and `Bisector` in `Bound::support` alone; `Extent`, `bisector` and `straight_bisector` are `cfg(test)`. The nappe path and the cone are taken for disjoint partners, so I see no one question they can answer two ways.
- **C6, mutants.** Partly falsified (executed). The five rows do pin their records (the cut row computes the chord's crossing independently; the departure row's added assertion repeats the door's own reading but sits under an absolute one). They do not pin the cone's use of them: MAJOR 2.
- **C7, standing rules.** Stands (read only): the diff adds no rounding constant and no charge; its only additions outside topo are two `without_tangent` maps in `geom-brep`; every reach is a departure's `EdgeReach` or built from two of them.
- **C8, the run.** See "The run" below. The gate is red on a main red (MINOR 1).

## Spec deviations

Reported in the body: no `LeverBounds::far_side` (it is `Spread::far_side`); what a divider is read at; `Reading.own` not this unit's; the nappe readings left on `BoundSupport::point` and filed.

SILENT:
- the moved class of MAJOR 1 against "both kinds reported" and "a class of valid bodies that newly refuses goes to Ev";
- `line_fans`' `Across` line read at the line's own reach, not minted by the wedge (MINOR 4);
- the cut is minted in `star::walk::Star::cut_reach`, a second spelling of `Dir::drawn`'s arithmetic, where the row names `Dir::drawn` (the body says which `geom_brep` door it uses, not that the walk re-derives the weights).

## Style

Questions exercised: Q1 (prose sweep and a by-hand read for the undisclosed copies), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read `star/walk.rs`, `link/dir.rs`, `link/picture.rs` and `star/departure.rs` end to end; `link.rs` (7,979 lines, the largest file touched) I read at its module docs, `Fan`, `Cone::gathered` and the changed rows only.

- **Q1. Three levers for one corner.** `crates/topo/src/star/walk.rs`, `Orbit::corner`: `arm = CornerArm::of(own.reach(), next.reach())`, `seam = own.support().lever().min(next.support().lever())` and now `turned = own.reach()…min(next.reach()…)`, three lesser-of-two computations in eight lines, two of them over the same two reaches. `Divider` holds `seam` and `reach`; `BoundSupport::Bisector` holds `arm` and `reach`; `BoundSupport::Conic` holds `extent` and `reach`. Transitional until part B, and said so, but each pair is two spellings of how far one bound runs. sure.
- **Q1. `Dir::of_bound` beside `Dir::of_departure`.** `crates/topo/src/link/dir.rs`. Both make a bound's direction from a departure; `of_bound` goes round through `Departure::support`. For a chord they spell the reach differently (`EdgeReach` from `cover::departure_reach` against `ExtentBall::point(far).lever_from(base)`), and `EdgeReach`'s doc says its chord keeps a length whose squares underflow. I did not check the two agree at that end. unsure.
- **Q1. `Star::cut_reach` re-derives `Picture::cut`.** `crates/topo/src/star/walk.rs` against `crates/topo/src/link/picture.rs` (`impl Picture for Dir`, `cut`): the same two cross products as weights, one divided by `(â × b̂)·m` and one carrying it in the norm. Two homes for "the wedge's far side along a ray inside it", one in each consumer. likely.
- **Q1. `Bound::reach` beside `Bound::support`.** `crates/topo/src/star/walk.rs`: `reach()` returns for an edge what `support()`'s `Conic.reach` carries and for a divider what `Bisector.reach` carries; it exists for `cut_reach` alone. likely.
- **Q1. `point_ray` is `Dir::row_line` under a second name.** `crates/topo/src/link.rs`, `point_ray`, `point_rays`. sure.
- **Q2 / Q4. Prose left on the point picture.** `crates/topo/src/boolean/cone_fuzz.rs:708` ("as its cone reads the edge's point at its reach ([`BoundSupport::point`])"), `:1476` ("its departure tangent at its extent is its ray ([`BoundSupport::point`])"), `:1507`; `crates/topo/src/link.rs:7142`, the doors row's doc, still lists `bound_side::BoundSupport::point` among what builds a cone's rays. The doc rotted, the code is right. sure. The same sweep is worth running over `boolean/fan.rs` and `boolean/insert.rs`, which I did not open.
- **Q2. Comments that cite "the base".** `crates/topo/src/link/picture.rs:274`, `:280`, `:334`, `:378`, `:405` (the first half's text, now the Boolean's too): "as the base drew its points", "as the base's". The base is a commit, not something in the tree; the sentences will not mean anything to a reader in a month. likely.
- **Q2. `of_bound` ignores `dir` for a chord.** `crates/topo/src/link/dir.rs`, `Dir::of_bound`: the `Chord` arm takes its unit from `far − base` and drops the argument, the others take `UnitVec3::squared(dir)`. Nothing holds the two to agree for a chord. unsure.
- **Q3. The fuzzers cannot see the new reading.** `crates/topo/src/boolean/cone_fuzz.rs`, `reach_of` and the `Conic` at `:3460`: every curved bound is drawn with `reach: Exact(extent)`, so the oracle rows exercise no reach known between two bounds and none shorter than its extent. sure. Same class as MAJOR 2; the fixtures in `bound_side.rs`, `sectors.rs`, `recl.rs`, `vtxfac.rs` and `offer_rows.rs` do the same (15 `Conic` sites in the diff, and 4 `Bisector` sites at `Some(Exact(arm))`).
- **Q3. `a_reflex_corners_bisector_reads_its_shorter_edges_reach` has one orbit order.** `crates/topo/src/star/walk.rs`. It cannot go red for a divider read at `next`'s reach (mutant B). sure.
- **Q3. `a_curved_bound_is_levered_at_its_reach_from_the_vertex`'s new assertion compares the door with itself.** `crates/topo/src/star/departure.rs`: `reach.below() == d.reach().outside_the_arm().below()`. It is saved by the absolute assertion above it, and kills M1; alone it would pass for any reach. likely.
- **Q5. `Fan`'s doc.** `crates/topo/src/link.rs`, `Fan`: "each a direction with the extent it is read over at both bounds" is true of what `fans` builds; `line_fans` also puts in it a ray that is no bound and whose extent is another ray's. unsure.
- **Q6. The apex refusal is a deviation with no row and no issue.** The body says an apex ruling "refuses loudly … rather than reading at an arm it has not got". Nothing is filed for what such a divider should read if a lane ever hands one over, and nothing pins the refusal. likely.
- **Q6. Claims resting on a measurement.** "Apex rulings do not reach the gathered cone today" and "no verdict moves" are measurements of the suite with no guard that goes red when they stop being true. The first has a structural reason (the two guards named under C4) that could be stated at `Divider::reach`; the second cannot be guarded and should say what it was blind to. likely.
- **Q7. `fans` and `line_fans` return `Option` for a case their callers call an invariant.** `crates/topo/src/boolean/sectors.rs`. Three production callers turn `None` into three differently worded `ClassificationInvariant`s and a dozen test callers `expect` it. A divider that cannot be without a reach where a cone can hold it (a type for a tangent-plane divider) would remove all of them; as built the `Option` in `BoundSupport::Bisector` is carried through every reader for a case argued unreachable. unsure.
- **Q7. `Dir::opposite` rebuilds through `Dir::one`.** `crates/topo/src/link/dir.rs`: it drops `far` and remakes the spread from the extent, which is right for a ray and would silently flatten a drawn direction; nothing says it is for rays only. unsure.

## Rubric

- **Idiom and structure: 3.** One constructor for all four sites is the right shape; the walk grows a third lesser-of-two and a second spelling of the cut's far side beside the ones the first half built.
- **Test quality: 2.** The five record rows are real and the two-cubes row is a real kill, but eleven of my sixteen mutants on the reach's path survive the gate suite, two of them at the unit's one constructor and three more at its sites.
- **Doc and comment honesty: 3.** The new docs say what each reach is; "always at or past half a turn", "none moves" and four leftover `BoundSupport::point` sentences do not hold.

## The run

Run 50440653741 on the frozen head, from its job records and logs:
- `change filter`: success. Gate scope `-p geom-brep -p topo -p test-utils -p gate-features`.
- `test (kernel)`: success. Default ε, 8,205 of 8,205 (1,540 skipped); ε 1e-6 and 1e-12 over geom-brep and topo, 8,085 of 8,085 each; doc-tests.
- `slow set (the tests this diff adds or edits)`: failure, 18 of 19 (MINOR 1).
- `lint (fmt, clippy, gates)`, `corrupt input`, `mesh budget meter`: success.
- `gate ok`: failure.
- skipped by the filter: `interval` (the interval backend's own job), both demos jobs, the python suite, tools, the viewer app, step export, the sym instrument.

Run 50440653698, `closure tests (outside the gate)`: success, at the default ε only, over editor-core, mesh, pncad, pncad-py, step-export, step-import, stl, sweep, verbs and viewer.

Not run by either: topo's slow rows outside the five edited files; every slow row of sweep, verbs and pncad; the closure at 1e-6 and 1e-12.

## Rows the fix pass can lift

Both pass on the head. The first needs the helper `review_cubes`, which is the two-cubes row's body with the unit length, the short length, the direction and the vertex's own bound as parameters and each face's arm the lesser of its two edges.

```rust
/// The gathered cone reads a curved bound over its reach from the
/// vertex at both bounds, not its extent from below.
#[test]
fn a_curved_edge_is_read_by_the_cone_over_its_reach_at_both_bounds() {
    use super::super::sectors::BoundSupport;
    let lever = geom_core::test_support::fixture_lever;
    let flat = geom_brep::ConicBend {
        curvature: Vec3::new(0.0, 0.0, 0.0),
        bounds: geom_brep::BendBounds::Unbounded,
    };
    let conic = |below: f64, above: f64| BoundSupport::Conic {
        extent: lever(20.0),
        reach: geom_brep::LeverBounds::Between {
            below: lever(below),
            above: lever(above),
        },
        bend: flat,
        arc: None,
    };
    let read = |t: f64, c| review_cubes(true, 40.0, 40.0, Vec3::new(t, -1.0, t), Some(c));
    // 6e-10 rad off both faces: 1.2e-8 at the extent, past the band;
    // 6e-9 to 6.6e-9 over the reach, inside it.
    assert!(matches!(read(6e-10, conic(10.05, 11.0)), Ok(Err(_))));
    // 8.5e-11 rad: under the band's zero over the reach at both bounds.
    assert!(matches!(read(8.5e-11, conic(10.05, 11.0)).unwrap(), Ok(v) if v[0].1 == On));
    // Known only between 10.05 and 30: in band from below, past it from above.
    assert!(matches!(read(6e-10, conic(10.05, 30.0)), Ok(Err(_))));
    assert!(matches!(read(1.2e-9, conic(10.05, 11.0)).unwrap(), Ok(v) if v[0].1 == Out));
}
```

Red under F (the third assertion), and under F2 and J (the first).

```rust
/// A reflex corner's bisector reads the shorter edge's reach whichever
/// of its two edges comes first in the orbit: the L prism's reflex
/// corner on its top face and on its bottom face, whose orbit runs the
/// other way.
#[test]
fn a_reflex_corners_bisector_reads_the_shorter_edge_in_either_order() {
    let profile = [(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)];
    let prism = crate::test_support_fixtures::prism::<f64>(&profile, 0.5, Tol::witness());
    for (name, vertex) in [("top", prism.top[3]), ("bottom", prism.bottom[3])] {
        let orbit = Orbit::of(&prism.body, vertex).unwrap();
        let mut seen = 0;
        for i in 0..orbit.edges.len() {
            let corner = orbit
                .corner(&prism.body, i, &SlitTips::of(&prism.body), band())
                .unwrap();
            for b in corner.bounds.iter().filter(|b| !b.real()) {
                let crate::bound_side::BoundSupport::Bisector {
                    reach: Some(geom_brep::LeverBounds::Exact(l)),
                    ..
                } = b.support()
                else {
                    panic!("{name}: a bisector of two chords: {:?}", b.support())
                };
                assert!((l.length() - 2.0).abs() < 1e-12, "{name}: {l:?}");
                seen += 1;
            }
        }
        assert_eq!(seen, 1, "{name}: one reflex corner");
    }
}
```

Red under A and under B.

## What I executed and what I only read

Executed, in my own target directories, on the frozen head and on a second worktree of the merge base:
- the six new rows on the head: 6 of 6;
- topo's gate suite (`--profile ci`, ε 1e-9) on both trees with a verdict logger at `cone_classes` and `resolve_edge_edge`: head 5,357 of 5,358, base 5,352 of 5,353, the one red on each the doors row reading my instrument; 14,752 verdicts compared over 206 tests, none different;
- sixteen mutants of my own (A, B, C, C2, D, E, F, F2, G, H, I, I2, J, K, L, N), each against the whole topo gate suite: five killed by the PR's rows, eleven survive them; and a seventeenth, the least extent of the whole cone, against the two-cubes row alone (killed);
- two print probes on both trees (the table of MAJOR 1, 27 readings a tree) and two candidate rows, each run under no mutant and under the mutants it is for;
- the red slow row on both trees, and `the_square_wall_arm_agrees_with_the_traced_section` on both (a seeded search, red on each at its own seed, open on main as `work/green/main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed.md`);
- topo's slow rows on the head (`--ignore-default-filter -E 'not default()'`): I stopped the run at 199 of 428 after about 80 minutes. All 51 `boolean::` rows and the 12 under `link`, `star` and `bound_side` ran; 197 passed and the two reds are the two named above, both red on the base. None of the 221 slow rows of the integration binary (`topo::all`) ran.

The mutants were planted behind an environment switch in one build, so the head's own runs above are of the instrumented tree with no mutant set.

Read only: the README's rule against each constructor; the apex guards (C4); the production mints (C5, C7); the hosted runs' records and logs; the tie.

Not done: sweep's, verbs' and pncad's suites or slow rows (no build of them); ε 1e-12 and 1e-6 locally; decision counts by reader; a public-API body for MAJOR 1 (the probe states its sectors by hand, with the lengths the PR's own departure row measures on the oblique rim).

I glimpsed no other review of this PR. While grepping a job log I saw a list of branch names, some under `analysis/`; I read none of them.

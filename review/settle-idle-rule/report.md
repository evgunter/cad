# Review of PR 11815, the settle's idle rule and the arc reader

Head `f3dfe2f97d` against its merge base `fc1762c769` ("main" below). Everything
marked executed ran on a clone of each, release with debug assertions, or on the
lib and integration tests of the head.

## VERDICT: NOT-MERGEABLE-AS-IS

The count of 256 and the arc reader do what the PR says, and the change as a whole
answers many more grazing poses than main. The **step in metres** is what stops it.
On a wall whose chart is stretched about 10 to 60 times it makes the section answer
with a loop that is not there, refuse poses that main answers rightly, and march for
minutes where main refuses in a fraction of a second. With that one part switched off
(`settle-steps-in-chart-units`) every such pose that I re-ran answers as main does,
and the 21 rods of the PR's own table still all build as on the head.

## Findings

### MAJOR

**M1. The section answers with a loop that is not there, where main answers rightly.**
`crates/geom-brep/src/ssi/march.rs`, `shortest_correction`, through `march` and
`Banked::closed_loops`. DEMONSTRATED at the section's door
(`ImplicitSection::of(..)?.all()`), confidence sure. A rod grazes a bulge on a strip
2 m long and 1/15 m wide with unit knots, 0.01 m deep, ε 1e-6. The section is one
closed curve. Main gives it. The head gives it and a second closed branch of 0.19 m
that runs along one end of it and closes early across the thin loop. That branch
stands up to 15.6 ε from the true curve and passes the certificate, being within
0.78 ε of both surfaces.

```
main  strip k30 h0.4 v r 0.2 depth 10000e ax y | 1 branches [loop1.2675367] off 0.78eps
head  strip k30 h0.4 v r 0.2 depth 10000e ax y | 2 branches [loop0.1895283 loop1.2656896] off 0.78eps
head, settle-steps-in-chart-units             | 1 branches [loop1.2675367] off 0.78eps
```

A second pose, a 2 m square wall with its `v` knots over `[0, 30]`, a rod of radius
0.02 along `y`, 1000 ε deep, at 1e-6: main 1 branch (0.4027 m), head 2 (0.4026 and
0.1076 m, the second 41 ε off the true curve). Main has the same defect on other
poses of my grid, about as often (36 of 384 on each side at 1e-6, 3 against 4 of 432
at 1e-9), so the class is not new. These two poses are. I did not carry one into a
body.

Row, for `crates/geom-brep` (the strip). I ran it at 1e-6 on the head: red as it is,
2 against 1, and green with `settle-steps-in-chart-units`. Its pose was read at 1e-6
only.

```rust
/// A rod grazing a bulge on a long thin strip meets it in one closed curve.
/// ε 1e-6; the strip is 2 m by 1/15 m, its chart 30 times longer one way.
#[test]
fn a_rod_grazing_a_long_strip_meets_it_in_one_loop() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.zero();
    let control = (0..3u32)
        .flat_map(|i| (0..3u32).map(move |j| (i, j)))
        .map(|(i, j)| {
            let z = if (i, j) == (1, 1) { 0.6 } else { 0.2 };
            Point3::new((1.0 - f64::from(j)) / 30.0, f64::from(i) - 1.0, z)
        })
        .collect();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let wall = NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
    let top = wall.eval(0.5, 0.5);
    let (r, depth) = (0.2, 1e4 * e);
    let rod = Surface::Cylinder {
        frame: Frame::new(
            Point3::new(top.x, top.y, top.z + r - depth),
            Vec3::unit_y(),
            Vec3::unit_z(),
        ),
        radius: Radius::fixture(r, Tol::witness()),
    };
    let domain = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.3),
        half_extent: 4.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let found = ImplicitSection::of(&rod, &wall, domain, band)
        .and_then(|s| s.all())
        .unwrap();
    assert_eq!(found.branches.len(), 1);
}
```

**M2. An operation that main builds is refused.** Same item, seen through
`topo::intersect`. DEMONSTRATED on two bodies, confidence sure. A square plate, 2 m
across and 20 mm thick, is lofted through half-widths 1, 1.06, 1 at `z` 0, 0.01,
0.02. An upright rod of radius 0.05 grazes its crowned edge, 1e-3 m deep, at ε 1e-6,
its axis at `y = 0.03`.

```
main  slab k50 h0.06 r 0.05 depth 1e-3 | I | builds 0.0000000+-1.1e-8              | 1.05s
head  slab k50 h0.06 r 0.05 depth 1e-3 | I | refuses ResultInvalid[VolumeSignUnresolved] | 3.51s
head, settle-steps-in-chart-units     | I | builds 0.0000000+-1.1e-8              | 0.99s
```

The union and the difference build on both. A second run of the head gives the same.
The body says "No operation that main builds is refused". It is one of 198 operations
on such plates, where the head also builds four that main refuses, and the refusal is
the known one for thin lenses. At the section's door it is more common: of poses that
main answers with one closed loop the head refuses 9 of 227 at 1e-9 (strips) and 8 of
195 at 1e-6 (strips), 3 of 39 at 1e-6 (stretched knots). Over the same 432 strips at
1e-9 the head answers 318 with one loop and main 227, so the change gains far more
than it loses. With the metres step off and the count kept, it is 286, and none of
main's is lost.

**M3. A march bounces between two points until its budget is spent, seed after seed.**
`march.rs`, `march` (the orientation by `dot(&d1, &prev)`, in chart units), reached
through the metres step. DEMONSTRATED at the section's door, confidence sure. The
march comes to the sharp end of a thin loop and steps from one side of it to the other
and back, one correction a settle, for the 20,000 steps of `SSI_MAX_STEPS`.
`closed_loops` keeps the refusal and marches the next seed.

```
v1e3 cyl x r 0.02 depth 30 ε, ε 1e-6     (wall 2 m square, v knots over [0, 1000])
main  refuses Escalated   | 4.096s     settles 42758    corr 122934
head  refuses StepBudget  | 1255.595s  settles 38593808 corr 38652482  caps 0
scan u1 v30 r 0.02 depth 30e ax 1        (v knots over [0, 30])
main  refuses Escalated   | 0.428s     settles 1286
head  refuses Escalated   | 20.109s    settles 841042   caps 0
```

Of 96 poses over stretches 1 to 1000, 13 pass 25 s on the head and 4 on main, all of
main's at a stretch of 1000 and the head's from 30 up. Both sides refuse, so no answer
is lost. No settle spends its count here, so the body's cost of a spent count does not
see it. On the strips and the bodies I ran, the time is about the same on both sides.

### MINOR

**m1. The step is the shortest in metres only on an orthogonal chart.**
`march.rs`, `shortest_correction`, with `SettleStop`'s neighbours and the closed row.
The weights are the lengths `|du|` and `|dv|`, one a coordinate, and the angle between
the two directions is not read. On a wall sheared by `k` the correction is up to
`√(1+k²)` times the shortest: 1.41, 3.16 and 10.05 for 1, 3 and 10 (computed). So "of
the steps … the one shortest in metres" is not true of a twisted or sheared wall, and
the unit row stretches its chart along the axes only. I found no harm: 66 poses on
sheared walls at 1e-6 answer as on main or better. Sure.

**m2. "It refuses only one part in two million under ε" does not hold at a corner of
the arc.** `crates/topo/src/pieced_arc.rs`, `FINEST` and the body. The argument needs
the nearest stretch to run past the point both ways. At a C⁰ knot turned away from the
point the head refuses up to 1 − 8e-5 (turn of 10°), 3.6e-4 (45°), 6.0e-4 (90°) and
9.1e-4 (170°) of ε: about 1 in 1000. On straight runs it holds (8.1e-8), and on bends
of radius 10 ε and up (4.1e-7). Refusal only. Sure, executed.

**m3. The reader's cost, and "the worst arc runs straight at ε".** Same doc. Counted
at a point at ε from a straight run: 409 pieces in all at 1e-9 against main's 133, so
about 280 past the band. This agrees with the author's later count of up to about 440.
An arc of radius `ε(1+1e-12 … 1e-3)` that turns 300° about the point spends the whole
budget (4104 reads, main 44 to 136) and refuses, so the straight run is not the worst.
The doc's "about 150" and "a small part of the walk's budget" are both to go. Sure.

**m4. Over a box at the least ε the reader spends its budget on ordinary arcs, and
loses four `On`s.** Same item. At 1.37e-12 with `Interval`, the enclosure's own width
at coordinates of a metre is past ε/1024, so no piece reaches `FINEST` and the walk
goes on to depth 60 or the budget. Spent budgets of 720 readings, main then head: 0
and 1 at 1 m from the origin, 0 and 9 at 10 m, 6 and 42 at 100 m, 576 and 601 at
1000 m. Three points at 100 m and one at 1000 m read `On` on main (75 reads) and in
band on the head (4098), since the walk is depth first and an earlier piece takes the
budget. So a cap does turn an answer into a refusal there. Reader level only: I showed
no operation that moves by it. None at `f64`, and none at 1e-6 or 1e-9. Sure.

**m5. A row's "Red under" is false.** `crates/geom-brep/src/ssi/ends.rs:2216`,
`what_passes_the_filter_is_refused_by_the_certificate`, says that it is red under
`SSI_MARCH_MUTANT=settle-ends-at-a-rise`. It is green under that mutant, built in at
compile time, at 1e-6 and 1e-9 (and at 1.37e-12 with the site switched at run time),
where `a_settle_that_zigzags_beside_a_touch_reaches_it` in the same binary goes red.
It is green under `settle-spends-64` and `settle-steps-in-chart-units` too (1e-9). So
no listed mutant holds what the row changed to say. Sure.

**m6. The reader's rows hold neither its fraction nor its budget.**
`crates/topo/src/spline_arc.rs`. All 21 rows of the `arc::tests` filter stay green
with `FINEST` at 1/16, 1/64 and 2⁻²⁰, at 1e-6 and 1e-9.
`a_point_at_the_threshold_refuses_in_band` says "and not past the budget", but a walk
that spends its budget with a reading in band gives the same `Escalated` (m3's arc
does), so the row cannot see it. Sure.

**m7. What the settles cost before is not measured.** The closed row
(`work/oneround/a-settle-still-converging-…`) asks for the cost "before and after, with
the settles that end on `Stall` today and should". The row and the body give the cost
after, and neither the cost before nor any count of settles that ended on a stall. The
closing does not say so. Sure of the text.

**m8. "Two causes, and both are mended" credits the metres step with the rods.** The
closed row. With the metres step off, the 21 rods build the same 50 of 63 operations
at 1e-9 as the head, where main builds 24. The count alone cures them. What the metres
step buys is elsewhere: 46 of my 432 strips at 1e-9 answer only with it, and 14 only
without it. Sure, executed.

### NOTE

- **n1.** `march.rs`, `push_boundary`: a mutant that asks whether the *outside* bracket
  end lies past the domain, in place of the point that failed, leaves all 31 rows of
  `ssi::march` green. The rule asks the right point by reading. No row says so.
- **n2.** `march.rs`: near a pole the scale is small and not zero, so the correction
  along that coordinate is multiplied by a very large `1/s`; at exactly zero it is
  frozen. 80 poses about a pole at 1e-9 move nothing but one refusal's name. Likely fine.
- **n3.** `crates/geom-brep/src/ssi/pair.rs:928`, `settle_crossing`, keeps a correction
  of its own, the least in chart units. It matters only where that system loses rank. Read.
- **n4.** `pieces_contact`: over a box a clear reading that is undecided leaves
  `may_be_on` false, so the piece stops at the old length. "Its ball stands past the
  coincidence threshold, which leaves no point in it to be On" is not what was shown
  there. It can only refuse.
- **n5.** DESIGN `[failure]` has a search that cannot tell its cap from a stop in the
  narrowing say the second. A settle at a near miss now says that it spent its
  corrections. Unsure that the clause means this.

## Per claim

- **C1: falsified** (M1), by the metres step and not by the count. Otherwise held by
  reading: a predicted step has to lie on the locus to ε before it settles, the
  certificate holds each span, and the accounting covers seeds that settle elsewhere.
  M1's branch passes all three. No other pose of about 1,300 sections or about 1,250
  body operations gave a branch or a volume that main contradicts.
- **C2: falsified** for charts that are not orthogonal (m1). At a pole and at stretches
  of 1e3 the arithmetic is right (executed), and what follows is M1 to M3.
- **C3: stands** (read; the unit row executed, and red under three mutants).
  `push_boundary` asks the bisection point that failed. A seed or a cut that fails is
  left to the accounting or passed over, and the certificate refuses the wrong end. At
  the reader the budget decides refusal or `On` over a box (m4), never `Off`.
- **C4: falsified** (M3). The 0.1% and 2.6 ms were not re-measured. No settle spent its
  count on any body I built.
- **C5: stands** (executed). 0 wrong `On`, `Off` or `End` against an oracle in double-
  double: 400 arcs, 30 points each, at `f64`, at `Interval` points and over `Interval`
  boxes, at three ε.
- **C6: falsified** (m2, m3, m4).
- **C7: falsified** (M2). The rods' table is right: 24 and 50 operations at 1e-9. No
  volume moved.
- **C8: stands for the halving** (read). The readers in `on_carrier.rs`,
  `curve_pair/walk.rs`, `curve_pair/span.rs`, `containment.rs` and `part_distance.rs`
  are one-sided or polish to a foot. **Loops that end on "did not improve" are many**:
  `geom_core::descent` (`PATIENCE` 2) and its users, `spline_face.rs:897` (`idle == 3`),
  `STALL_CUTS`. They stop on certified bounds and not on a Newton residual, so I found
  none that needs this mend. The body claims only the halving.
- **C9: stands, but for m5 and m6** (executed). Mutants below.
- **C10: falsified** (Style, S1 to S4).

## Deviations from the row that the unit closes

- The cost before, and the settles that stall today and should: **SILENT** (m7).
- "Those rods build at 1e-9": 20 of 21, reported.
- The metres step and the arc reader are beyond the row, reported in the body.

## Mutants

Of my own, at ε 1e-9 and 1e-6 for topo, and at the default ε for `ssi::march`:

| Mutant | Rows red |
|---|---|
| old reader back in `pieces_contact` | `a_point_just_within_the_band_…`; and both brick tests of sweep (1e-9) |
| `On` from a piece's ball | that row and `a_point_at_the_threshold_…` |
| `FINEST` at 1/16, 1/64, 2⁻²⁰ | **none** |
| count at 128, count at 200 | 2 each |
| slab: always refuse; an undecided residual read as outside | 1 each |
| slab: ask the bracket's outside end | **none** (n1) |
| a pole's coordinate divided | 1 |
| corrections damped by 0.7 | 6 |
| the place read in chart units | 2 |

The six of `SSI_MARCH_MUTANT` in the body's table red the counts it gives (5, 2, 2, 1,
4, 4). `a_thin_rod_grazing_the_bulge_builds` is red under `settle-ends-at-a-rise` at
1e-9, as it says.

## Style

Questions exercised: Q1 to Q8. **S1, S5 and S6 matter most.**

- **S1 (Q4). The `leaf` row still says that the halving stops at ε.** `crates/topo/src/rows.rs:156`
  ("within the band's coincidence threshold the piece is a point, and is not halved
  again"), `crates/topo/src/containment.rs:87-94` twice ("own radius, which ends the
  halving"), and `docs/predicate-dimension-audit.md:765-766` ("the ball's own radius").
  The margin read is now 1024 times the radius on a piece that may hold a point. This is
  a class: every place that lists the `_leaf` rows. Sure.
- **S2 (Q4). `crates/geom-brep/src/ssi/ends.rs:842`**, "between two branches near a touch
  it often does not" settle, was written of the old rule. This change's own row now shows
  such a cut settling. Likely stale.
- **S3 (Q4, Q6). `crates/geom-core/src/bisect.rs:51`** gives 271 as the most pieces that
  `spiric_arc`'s point readings take, to argue the budget. My counts are past it (up to
  409), and the unit moved it without taking it again. Measured figures of this kind with
  no register are a class. Likely.
- **S4 (Q2). The same estimate is written three times**: "a part in two million", "about
  150" and `√(2·1024)` in `FINEST`'s doc and in the body, with nothing that would go red.
  All were wrong when first counted. Sure.
- **S5 (Q1). Two units in one stepper.** The settle now measures in metres, and the
  tangent's orientation, the null direction and the state rungs beside it in `march`
  still measure in chart units (`march.rs`, `dot(&d1, &prev)`, `h_curve`). M3 is what the
  two do together. I would look at every `dot` and `norm` over a state. Likely.
- **S6 (Q1). A third way to correct.** `pair.rs:928` has a Newton step of its own beside
  `shortest_correction` and the bracketed settle, and it did not follow the change. Likely.
- **S7 (Q5). `SettleStop::Stall`** is now built only by the bracketed settle and by a
  mutant, while its name and its place in the shared enum speak for both settles. The
  doc says so in prose, which a type would. Unsure.
- **S8 (Q3). `a_thin_rod_grazing_the_bulge_builds`** leaves out the intersection, with
  "too thin to hold here". Seven of the twelve new poses refuse it, so the row is silent
  where the change does least. Likely.
- **S9 (Q2). `SSI_NEWTON_ITERS`** has about twice as much argument as rule: ratio,
  zigzag, near miss, twice the digits. The one number that a reader needs, that some
  settles past a ratio of 60 spend the count, is on the tracker and not there. Unsure.
- **S10 (Q7). A mutant list in release code.** `MUTANT_SITES` grew from 7 to 11, four of
  them inside the hot loop. They compile away. I would not have the kernel's stepper read
  as its own test harness. Unsure.
- **S11 (Q8). `march.rs` is 3,976 lines**, and holds the settle, the stepper, four exits
  and their mutants. No one diff shows it. Sure of the count, unsure that it matters.

## Executed, and only read

**Executed.** Arc reader: the oracle above on both sides; a cost and a refused-width
sweep; 720 readings a lane at five distances from the origin, three ε. Sections on both
sides: 276 graze poses on straight and stretched charts at three ε (the runs were cut by
time, and the common part compared), 66 sheared, 96 stretch by radius by depth, 816
strips at two ε, 80 pole and 143 saddle poses at 1e-9. Body operations on both sides: 286
at 1e-9 (rods grazing, beside a waist, through and along lofts) and 462 at 1e-6 (these,
with balls, bricks, slots, revolved rings and lofted cylinders), where nothing but the
grazing rods of the body's table changed; 198 on
crowned plates at 1e-6; 162 on crowned discs at 1e-6 and 142 at 1e-9, nearly all of which
refuse before any march (`SplineCrossingUnsettled`) and say nothing here. Test rows on
the head: 80 of `ssi::{ends,march,handle,pair,system}` at 1e-9 and 1e-6, all green; 21
arc rows at 1e-9 and 1e-6, all green; the two brick tests and the thin rod at 1e-9, all
green (the body lists these three as not run). The tracker's corrections by ratio, from
600 starts of my own: consistent with the row.

**Not finished.** At 1e-9 the brick, ball, revolved-ring and lofted-cylinder families of
my body probe never ran on the head, at 1e-6 loft against loft was not reached, and I
built no fillet and no body at 1.37e-12. The `ssi` rows at 1.37e-12 ran out of time. The two stale pins that the
author has since found I did not look for.

**Only read.** The certificate, the accounting, `match_exit` and the callers of a settle;
the pair of two splines' own marches; the sibling readers; the body's sweep, geom-brep and
cost figures.

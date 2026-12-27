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

## The change

Head `f4e57f3546`, read as `f3dfe2f97d..f4e57f3546` in the unit's own files, and the
PR's body again. "Main" here is the same build with the settle's two-idle rule, its 64,
the old `push_boundary` reading and the old arc reader switched back on at run time.
That build gives my old logs of the true main back pose for pose: 384 strips at 1e-6
and 63 grazing operations at 1e-9. Release, debug assertions on.

### VERDICT: APPROVE-WITH-FIXES

The three MAJORs are cured. Over 1,658 poses run on both sides, one answer of main's is
lost, and the body states it. What is left is a cost at the least ε that no text
names, one row that cannot go red for what it says, and numbers to put right, one of
them my own mistake.

### 1. My findings

| Finding | State |
|---|---|
| M1, a second loop | **Cured.** Both poses give main's one loop, to the digit (1.2675367 and 0.4027366 m). No strip at any of the three ε goes from one branch to more. |
| M2, the crowned plate | **Cured.** ∪, ∩ and ∖ of `k50 h0.06 r 0.05 depth 1e-3` build with main's volumes. All 198 plate operations at 1e-6: main builds 126, the head these and 3 more. |
| M3, the march that bounced | **Cured.** The 20-minute pose takes 7.0 s, main 6.6 s; the other 0.57 s, main 0.47 s. |
| m1, a skew chart | Gone with the step. On the SSI row. |
| m2, one in two million | Cured. The new sentence holds: 7e-8 to 1.5e-7 on straight runs, 4.1e-7 on a bend of 10 ε, at most 1 in 880 at a corner (turn of 170°). |
| m3, the cost | Cured. At most 369, 345 and 381 pieces at ε from a straight run (1e-9, 1e-6, least), as "some 400" says. |
| m4, `On`s lost over a box | Cured. 3,600 points a lane at each of three ε: no `On` of main's is lost, 1,469 more are found. Budgets spent over boxes are main's own. |
| m5, "Red under" | Cured, executed: red with the two-idle rule, green under the listed mutants, which it no longer names. |
| m6, the reader's rows | **Two of three cured.** See N2. |
| m7, cost before | Argued down: the closed row now says that it was not measured. N1 bears on the figure it gives for after. |
| m8, two causes | Cured. |
| n1, the slab's mutant | Cured, executed: `slab-asks-inside` is red. |
| n2, n3 | On the SSI row. n4: accepted, reworded. n5: withdrawn, a taste. |
| S1, S2, S3, S8, S9 | Cured. S4: one place now. S5, S6: on the SSI row. S7, S10, S11: open, and taste. |

### 2. Main's answers

| Set | ε | poses | main answers | head | lost |
|---|---|---|---|---|---|
| strips, one loop | 1e-6 | 384 | 195 | 195 | 0 |
| | 1e-9 | 432 | 227 | 286 | 0 |
| | least | 432 | 134 | 251 | 0 |
| grazing rods, built | 1e-9 | 63 | 24 | 50 | 0 |
| | 1e-6 | 63 | 50 | 49 | **1** |
| crowned plates, built | 1e-6 | 198 | 126 | 129 | 0 |
| rods at a waist, built | least | 6 | 6 | 6 | 0 |

For the grazing rods and the plates at 1e-6, main's column is my old log of the true main.
The 80 poses about a pole at 1e-9 answer as main's log does, every one. The strips at 1e-9 answer pose for pose as the old
head did with its metres step switched off.

**The one lost** is the ∩ at 1e-6 of the rod of radius 0.002, 1000 ε deep. The settle
does it: with the old arc reader the head refuses it too, and with the two-idle rule it
builds. Main's body there is 1e-7 m³ known to ±4.6e-8. I count it as a pose at the edge
of what the volume can sign, and accept the body's account of it.

**The arc oracle again**, 400 arcs by 30 points at `f64` and over boxes, three ε, on this
head: no wrong `On` and no wrong `Off`.

### 3. What the change brought in, and what it left

**N1 (MINOR, executed). At the least ε a graze spends the count on two settles in five,
and keeps the state.** This is the coordinator's question about settles that hold their
residual within ε and never meet the target:

| ε | set | settles | spend the 256 | of these, kept |
|---|---|---|---|---|
| 1e-6 | 384 strips, 63 grazing operations | 358,621 | 0 | 0 |
| 1e-6 | 198 plates | 37,278 | 690 | 54 |
| 1e-6 | the pose of M3 | 42,754 | 998 | 998 |
| 1e-9 | 432 strips | 186,381 | 58 | 16 |
| 1e-9 | 63 grazing operations | 11,814 | 102 | 6 |
| 1.37e-12 | 432 strips | 152,671 | **65,780** | **65,280** |
| 1.37e-12 | 6 rods at a waist | 32,661 | 0 | 0 |

So it does happen at an admitted ε, and at the least one it is the common case of a
graze. The target there is 1.4e-14 m, near the rounding of the wall's point. On the 134
strips that both sides answer with one loop the settles are the same 47,417, and the
corrections go from 128 thousand to 6.99 million, 55 times. The time went from 86 s to
349 s; the machine was shared, so read that as several times and no closer. No answer is
lost by it, and the ordinary rods do not see it. Two texts do not cover it:

- The body's and the closed row's "about 0.1% of the time" is of sweep tests that hold
  no such graze. Neither names its ε.
- `SSI_NEWTON_ITERS`'s doc says that settles spend the count "from about 60", by the
  ratio of the curvatures. At the least ε it is the rounding that does it.

It is also why the count row at 8.2e-15 moved. My own runs of that loop agree with the
author's: 481 settles spent and kept, 514 stalled on main, inserts of 360 against 421.
With the two-idle rule alone put back, the row gives main's two rounds.

**N2 (MINOR, executed). `a_box_far_out_is_not_halved_past_its_own_width` cannot go red
for what it names.** With the old stop put back (halve until the piece is shown *shorter*
than `FINEST`, which is what m4 found) the row's three poses read 79, 137 and 111 pieces
at the least ε, the same as with the new stop. At 1e-9 and 1e-6 the old stop reads 905
and 675, under the row's 1024. It is red only with `FINEST` a thousand times finer, and
then not at the least ε. A straight run does not show the defect at any fraction of ε
that I tried from 0.5 to 1.5. A curved arc does: of 720 points on random arcs 100 m out
at the least ε, the old stop spends the budget on 42 and the new one on 6, and some that
read `On` in 83 to 92 pieces read in band after 4,098. The doc gives no "Red with".

**N3 (NOTE, executed). `a_point_at_the_threshold_refuses_in_band`** says "Red with
`FINEST` at a quarter of what it is". It is at 1e-9 (515 pieces) and at the least ε (635),
and is green at 1e-6 (491, under 512). `a_straight_run_a_hair_within_the_threshold_reads_on`
is red as it says: 47, 47 and 45 of its 50 runs at 1/64.

I ran the poses of these three rows through the library with their own assertions, and
not the test functions: topo's test build was killed on the shared machine.

**N4 (MINOR, my mistake). The SSI row on the second closed branch carries a wrong count
of mine.** My M1 says that main does it on 36 of 384 strips at 1e-6. That figure counted
every strip that does not give exactly one branch: 26 of them give two open arcs, one for
each side of a rod that crosses the whole strip, and 6 give none. **The right figures for
main are 4 of 384 at 1e-6 and 3 of 432 at 1e-9**; the 4 of 432 in the row was the old
head's. At the least ε it is 2 of 432, and 2 of 96 walls at 1e-6. This head gives the
same ones on the strips. The row asks for main's poses; these are they, in the grid's
names (chart stretch `k`, bulge `h`, long axis, rod radius, depth in ε, rod axis):

```
1e-6  k30  h0.4  v r 0.02 depth 10000 y   0.112, 1.265 m
1e-6  k30  h0.1  v r 0.2  depth 1000  y   5 loops, 0.170 to 0.800 m
1e-6  k30  h0.1  v r 0.2  depth 10000 y   0.326, 2.535 m
1e-6  k100 h0.02 v r 0.2  depth 1000  y   8 loops, 0.209 to 1.789 m
1e-9  k30  h0.02 v r 0.02 depth 10000 y   0.005, 0.179 m
1e-9  k100 h0.02 v r 0.02 depth 1000  y   0.004, 0.057 m
1e-9  k100 h0.02 v r 0.2  depth 10000 y   4 loops, 0.013 to 0.179 m
1e-6  wall 2 m square, v knots [0, 100], r 0.005 depth 1000 along x   5 loops
1e-6  the same wall, r 0.02 depth 30 along x                          3 loops
```

I did not trace each extra loop against the true curve, as I did for M1's two.

**N5 (NOTE, my mistake too).** My report says strips stretched "about 10 to 60 times", and
`a-marchs-state-has-two-units-for-its-step-and-its-turn.md` repeats it. The 432 strips
are stretched 3, 10, 30 and 100 times.

### Mutants, on this head

The lib rows of `ssi::march`, with the certificate's row of `ssi::ends`, at 1e-9, each
site switched at run time. Unswitched: 30 of 30.

| Site | Red rows |
|---|---|
| `settle-ends-at-a-rise` | 5 |
| `settle-spends-64` | 2 |
| `settle-targets-its-residual` | 4 |
| `settle-keeps-last` | 4 |
| `slab-miss-is-outside` | 1 |
| `slab-asks-inside` | 1 |
| the two-idle rule put back | 5, the certificate's row among them |

### Still open

- The count row at 8.2e-15, whose new form is not on this head.
- N1's texts, N2's row, N4's figures.
- Not run by me on this head: the sweep tests, clippy, the topo test functions, bricks
  and balls and slots, and any body at the least ε but the six rods at a waist.

## The mend outside the settle: a cylinder's origin is no lever along its axis

`27107e16a33..f29865b1ea9` on `oneround/settle-idle-rule-mends`, that change alone. One
build held both readings, the mend and the old lever switched back on at run time.

### VERDICT: APPROVE

I found no body whose volume leaves the new bracket and not the old one.

**1. The part along the axis.** By reading: the lane's face is the region its pcurves bound
on the wall. A wall ruled along `a` has its normal square to `a` everywhere, so `a·A⃗` of
that region is 0, however many loops it has and however they wind, and dropping any
multiple of `a` is exact. The carriers' `A⃗` does have a part along `a`, up to the ribbon;
that is what the old pad paid for, and it goes with the term it belonged to. What is left
is padded across the axis as before. `closed` and `lever` are made of one vector, so the
closed edges and the rational ones lose the same part.

Executed, each volume against an integral of mine over the rod's section, at the finest
resolution asked:

| Bodies, at 1e-6 | measured both ways | outside the new bracket | outside the old |
|---|---|---|---|
| a rod out of a barrel or a round loft, 3 to 1000 m long, r 0.002 to 0.1, straight and tilted, origin at either end, ∖ ∩ ∪ | 165 | 0 | 0 |
| the same rods out of a post and a ball, r 0.01 to 0.3 | 234 | 0 | 0 |
| a rod through both walls of the barrel (two spline rims, wound) | 18 | 0 | 0 |
| a grazing rod with its foot 1, 100 and 1000 m down (∩, and the rod less the loft, a wound face with a hole) | 24 | 0 | 0 |

No two readings are disjoint. The nearest a volume came to the new bracket's edge is half
its width (a round loft), where the old reading had 0.50 too. At 1e-9, 186 more bodies are
all inside. At the least ε 37 of 39 read inside at once, and the other two missed by
4.8e-10, which is the error of my own reference (Simpson's rule on the barrel's volume).
The new reading no longer moves with the end at which the origin is stored; the old one
did. Three brackets are up to 3.4 times wider: they stopped at an earlier round because
they already met the resolution asked.

**A rim that stands off the wall by up to ε.** Two coaxial rods whose radii part by 0.5
and 0.9 ε, joined and then cut by a post or a ball: 128 bodies, all outside the bracket by
the same 1e-7 to 4e-5 m³ under both readings. The miss is there before any cut. The joined
rods alone (r 0.1, 6 m) read 0.1884952765 ± 0, where a radius of r throughout gives
0.1884955592, and the two rods as they were drawn 0.1884938628. So it is not the mend's.
It is the closed form's, and `work/nearpoint/a-cylinder-face-off-its-surface-reads-no-strip.md`
is its row; that row names no body that reaches it, and this is one.

**2. `slides`.** Right, by reading. `chart_of` admits a cylinder, a sphere and a torus, and
refuses every other kind. A sphere's and a torus's centre is part of the surface. An
elliptic cylinder's origin would slide, and it does not enter. A cone and a plane go to
`rim_face`: a cone's apex is part of it, and a plane is read by its offset along its normal.

**3. The lost ∩, and main's volumes.** At 1e-6 the rod of radius 0.002, 1000 ε deep, builds
with 8.478e-8 ± 2.4e-9 m³, where my integral gives 8.4778e-8; with the old lever it is
refused. Three rods, three operations, at 1e-6 and at 1e-9: every volume that main builds
is the same to the digits printed and inside main's bracket (12 of 12). At 1e-9 the ∩ of
that rod is still refused, as the new row on QUAD says. I ran none at the least ε, where
all 63 refuse before any march.

**4. The new row is red without the mend**, by its own pose and bar, run through the library:

| ε | with the mend, of the bar | without |
|---|---|---|
| 1e-6 | 0.28 | 905 |
| 1e-9 | 0.28 | 879 |
| 1.37e-12 | 0.10 | 5.4 |

`a_cylinders_origin_is_no_lever_along_its_axis` is red without it by reading: its origins
stand 1e4 m apart on the axis, and it asks for 1e-11.

**NOTE.** `ChartArea::about` says that the part along `a` "adds nothing to the face's flux".
That is so of the lane's face. DESIGN's page has a face reach to its boundary by a strip
(`[geom-brep.face-anchored.strip]`), whose part along `a` is not 0, and marks the cylinder
*Not yet*. The old pad could cover some of the missing strip, when the origin happened to
lie far off, and no longer does. The row on NEARPOINT names `cylinder_face` and not this
lane. No body of mine shows a difference by it.

**Not run**: topo's own rows, the test functions themselves, an `Interval` body, a dual.

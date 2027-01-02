# Review of PR 12425, "A dual carries a spheroid face's rates"

Head `1364ca2c734f`, against the base `7be8f2974deb`. Probes are on this branch, in
`review/` and `crates/{geom-brep,sweep}/tests/review_t6/`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 5 MINOR, 8 NOTE.

The rates are right. On every face that I drew and that the kernel measured, `Dual64` and
`DualInterval` agree with an oracle that reads no kernel code, in every parameter, the spheroid's
own place and axis included. Main is wrong on about half of the same faces. What needs fixing is
beside that: the area's value at `DualInterval` leaves out an allowance that the other lanes hold,
the values at `f64` and `Interval` moved and the body does not say so, the tests leave out three
things that the code gets right, and `EdgeRule`'s first method is a door that the tree already has.

## Findings

### MINOR

**1. At `DualInterval`, the area of a face with an edge aslant is an enclosure that the truth can
stand outside of.** DEMONSTRATED, sure. `rule.rs:231-245` (`by_the_rule`), against `aslant.rs:280`
and `spheroid.rs:766,778`.
An edge may stand off its spheroid within the band, and every other reading of the area adds
`slack.area` for that. `by_the_rule` does not, and for an edge aslant its value is the area. The
flux of the same face does add its slack (`spheroid.rs:561`), so the two halves of one
`FaceContribution` disagree. A cap on the plane that leans 1.3 at 0.5, its section 5e-10 along the
axis off the spheroid (`review/off_band.py`, which takes the feet by Newton at 40 digits):

| `c/a` | area inside the feet | `DualInterval`'s area | outside by | certified quadrature |
|---|---|---|---|---|
| 0.1 | 1.350316669262 | [1.3503166670820812, 1.3503166670822770] | 2.2e-9 | holds it |
| 1.5 | 4.379540410249 | [4.3795404102861735, 4.3795404102866113] | 3.7e-11 | holds it |
| 10 | 20.169305122939 | [20.1693051229404965, 20.1693051229665876] | 1.4e-12 | holds it |

Not a MAJOR, since no caller reads a `DualInterval` area as certain and the miss is of the order of
the band. But the body says only that the rule's *own* error is in no enclosure. This is another
term, 10,000 times the enclosure's width at 0.1. No row compares a dual's value with the certified
one for an edge off its spheroid.

**2. Values at `f64` and `Interval` moved, and the body does not say so.** DEMONSTRATED, sure.
`spheroid.rs:222-227`.
A meridian is now read first about its image's axis and second about its own plane's. Before, both
were its own plane's. The same 380 faces at the base and at the head (`review/moved.py`): at `f64`,
68 of the 180 that it reads moved, each one a face with a meridian, by up to 2.1e-11 of the area (a
sliver at 100 to 1); at `Interval`, 143 of 174, some by the sum's new order alone. Both readings
are sound, and of the 67 that I held to the oracle 26 came nearer the truth and 41 did not. The
body says that the value "stays the closed form's, bit for bit" and that certifying scalars "keep
the closed form". Both are true of this head's closed form, and a reader takes them to mean that
nothing moved.

**3. Three parts of the rule can be broken with every spheroid row green.** DEMONSTRATED, sure.
`a_spheroid_face_carries_its_rates.rs:78-81,165`.
The rows' `numbers` are the two radii and the planes. The centre is a constant, the axis is the
world's `z`, every edge runs forward and every face is `FaceSense::ALONG`. These mutants
(`review/mutants.patch`) pass the new suite, and the first two pass both older spheroid suites of
`geom-brep` and the four rows of the cut body as well:

- `sense`: `by_the_rule` adds `sum` and not `sense.signed(sum)`. A reversed face's area rate has the
  wrong sign of its edge sum, and the value of a reversed face aslant is wrong too. Seven of my 38
  first faces go red.
- `axis-still`: the axis's tangent is dropped in `along`. 27 of 38 go red.
- `centre-still`: the centre's tangent is dropped for a face aslant. The `geom-brep` rows pass, and
  `a_dual_measures_a_spheroid_cut_aslant` catches it. 17 of 38 go red.

The title sentence of the body is "in every parameter". The code earns it, and the tests do not
hold it. The reversed face is the likeliest to be broken by a later edit: it is a bore.

**4. `EdgeRule::with_the_rate_of` is `SpanLocate::read_exactly`, and the gate's exception is not
needed.** DEMONSTRATED, sure. `rule.rs:44,58,81-89`, `geom-core/src/spline/locate.rs:309-320`,
`geom-core/src/dual.rs:1549-1558`, `scripts/gates/dual-doors-only-through-the-record.sh`.
`read_exactly` is "values that are `exact`, moving as `read` moves": a dual takes the one's value
and the other's tangent, and a scalar with no tangent never runs `read`. It is a method of a
supertrait of `Decide`, so `measure` can call it with no new bound. I replaced the call with
`[read.area] = T::read_exactly([area], || [self.on.by_the_rule(..)])`, and every row passes, the
bit-for-bit one included. With it, `rule.rs` builds no dual as `Self`. What is left of `EdgeRule`
is `with_no_lane`, see NOTE 1.

**5. The reason given for leaving the rule's error out is not what the design says.**
BY-INSPECTION, likely. `rule.rs:17-20`.
"A dual certifies nothing (DUAL-DESIGN DL1)". DL1 names two uses of a dual, and the second is
"enclosures of derivatives (`Dual<Interval>`, E5's bounds and E7's pruning)". DESIGN `[scalars]`
says that at an `Interval` the tangent encloses, and `dual.rs:10-12` calls it a *certified*
enclosure. DL1 closes the certification doors to a dual; it does not license an enclosure that
leaves a term out. The other half of the sentence is the true reason, and is enough: the error is
far under the rounding (claim 2). Nothing enforces that half for a box, whose panels are chosen at
its middle alone.

### NOTE

1. **`with_no_lane` is a question that the tree says not to ask.** BY-INSPECTION, likely.
   `rule.rs:46-48`, `curved.rs:2785-2792`. It answers whether a scalar carries a tangent, and a
   construction is selected by it. `geom-core/src/sym.rs:6536-6540` declines to offer that
   ("one that a construction could select by, which DL5.3 rules out"). Here both sides read one
   real and a dual owes no certificate, so I see no wrong answer from it. It is for the author to
   say why DL5.3 does not reach it.
2. **`Sym<Dual64>` is shut out of `curved_face*`.** DEMONSTRATED, sure. It is `Decide`, which was
   the bound, and is not `EdgeRule` (`t6_scalars` holds both; the
   line that does not compile is a comment there). Nobody in the tree measures a face at it. `read_exactly` has an arm for it.
3. **`HALVINGS`' comment is false from 1e8 to one.** DEMONSTRATED by a port, sure.
   `rule.rs:107-112`. The branch's place is `acosh` of `1 + κ²/2`, which rounds to 1 at 1e8, so the
   branch reads as on the real line and the walk goes to its full depth there, and not "only past
   1e14". A great circle takes 426 panels at 3e7 to one and 720 from 1e8 on. The answer stands.
4. **No row holds `CLEAR`.** DEMONSTRATED, sure. At 4 and at 2 the whole new suite passes, as do my
   faces. The claim at the constant ("under the rounding") has nothing that goes red if it stops
   being true.
5. **"A face of one loop that crosses itself is found by that question alone, at every ε" is not
   so far past.** DEMONSTRATED, sure. `a-spheroid-face-with-a-hole-has-no-measure.md:57-58`, and the
   test's header, lines 11 to 14. At 3000 ε at each ratio, and at 90 ε at ratio 0.1, tier 3 refuses
   with `ChartSingularityNotAVertex` at both poles, and does not reach the measure. At 12 ε the
   sentence is true.
6. **The rows at tier 3 accept any refusal.** DEMONSTRATED, sure.
   `a_spheroid_face_whose_hole_leaves_it_is_refused.rs:131`. `got.is_err()` holds for
   `ChartSingularityNotAVertex` above, which names two poles that the face does not reach. With two
   loops, at the default ε and at 1.37e-12 every refusal is `CycleOffFaceSide`, so that row holds
   the question at 1e-6 alone. Its comment says so.
7. **The rule's work is charged to no budget.** BY-INSPECTION, likely. Up to 720 panels of eight
   nodes an edge, where the certified lane charges each panel. The walk is finite wherever the
   span is. A span that is no number would never read as clear and would halve to 2^48 panels
   (`rule.rs:168`, `h <= LONGEST`); the decisions before it refuse such a face, so I could not
   reach that.
8. **The enclosure row allows a miss.** BY-INSPECTION, sure.
   `a_spheroid_face_carries_its_rates.rs:332-333` asks that `Dual64`'s rate be within 1e-13 of the
   enclosure, and not in it. That suits two roundings, but no row holds the truth in the enclosure.

## The claims

1. **Every rate is right: held.** `review/oracle.py` re-makes the whole face at the moved
   parameters and differences at 1e-12 with 45 digits. The area is by Gauss-Bonnet and an adaptive
   24-point rule. I held its area to a brute sum over the sphere on seven faces. `review/draw.py`
   draws 19 kinds: rectangles, slivers to 1e-5, sectors from a pole, an L, zones, holes of
   parallels and meridians and of planes aslant, sections through and 1e-6 beside a pole, faces
   round both poles (three holes), rims in two arcs, ratios 0.01 to 100 and within 1e-12 of round,
   places to 1e5 off the origin, both senses, edges either way.
   Of 1,180 faces (780 with every parameter moving at once, 400 with one each), `Dual64` read 1,099,
   and 1,083 at `DualInterval`. The worst area rate of `Dual64` is off by 9.5e-14 of the face's size
   within a unit of the origin, 3.0e-11 at 1e3 and 8.3e-9 at 1e5, where the positions' own rounding
   over the ratio is as large. A dual reads a face with an edge aslant exactly where the certified
   quadrature does.
   The base, on 204 of the same faces: 101 area rates and 86 flux rates off by more than 1e-8.
   A face of one loop aslant that holds both poles refuses `SenseContradicted`, as the certified
   quadrature does, so I have no rate there.
2. **`DualInterval`: the rate held, the value broken (MINOR 1).** At points the truth is in every
   rate's enclosure. Over boxes the test
   is narrow. 169 of 300 faces were read at widths from 1e-13 to 3e-10, and every rate's enclosure
   held the truth at five places in the box. Of 400 faces at wider boxes, to 2, one was read (one
   parameter, 1.7e-4 wide), and it held too. The others were refused, mostly as undecided against
   the band, so I say nothing of a wide box that is read. The rule's own error (`review/rule_error.py`, the walk
   ported and summed at 45 digits over 270 circles, 1e-3 to 1e3): at most 5e-22 of the value's
   scale and 1.2e-20 of a rate's. The derivation: on the ellipse of `ρ = 8 + √63` the error is
   `64/15·M·ρ⁻¹⁶/(1 − ρ⁻²)`, 2.5e-19·M. A rate has `w` in a denominator, so `M` is unbounded on
   that ellipse itself and is taken a little inside, which costs a small factor. The worst measured
   is a circle near the branch at 351 to one. Callers: none takes such a rate as certain
   (ERROR-DESIGN E4, "*Not built:* any derivative over a box"). What the design says: MINOR 5.
3. **The walk: held**, but for NOTE 3. The branch points are right by the error above, which would
   show a wrong one. Round, level and polar circles fall through as "no number" and end. Most
   panels: 346 at 1e6 to one, 720 at any ratio. The port says this, and I did not count inside the
   kernel.
4. **The value is the closed form's bit for bit: held** at both duals on every face read, against
   `f64` and `Interval` of this head. Against the base, see MINOR 2.
5. **`EdgeRule`: held for every scalar in use.** `f64`, `Interval`, `Sym` of each, `Sym<Sym>`, both
   duals and eight slots take it. A dual over a `Sym` or a dual does not exist. `Sym<Dual64>` is
   NOTE 2. `Probe` I only read. Only the spheroid's arm of `curved_face_read` changed, by reading.
6. **The tangent by hand: broken.** The gate's reason is true of the code as it stands, and there
   is a way that needs no exception (MINOR 4).
7. **What moved: broken as silence** (MINOR 2). Every other kind I only read: its arms are
   untouched. At a dual each edge of a spheroid's face is now classified once more, by
   `reads_by_quadrature` in `face`, so a dual's record of decisions is longer. I did not measure a
   K row.
8. **The bodies at tier 3: held.** With the question off, the one-loop row is red at 1e-9, 1e-6 and
   1.37e-12, and the hole's row at 1e-6 alone, as its comment says. With it off for pairs of loops
   only, or inside one loop only, the matching row is red. `certified_again` returns an error for
   an edge that does not certify and every caller panics on it, and each sound twin passes, so it
   hides no failure that I found. NOTES 5 and 6.
9. **The older rows: held, by reading.** Each change is the bound, `a_cut_spheroids_body` apart,
   which gains a row, and `carried.rs`'s own test, which follows the meridian's new frame.
10. **The tests can go red: mostly.** Red: the closed form's rate kept, the rule's value kept, the
    meridian's own axis, the ratio, the ends or the height held still, the joins left out, panels
    as long as the edge. An edge's direction ignored is caught by the older rows alone. Green:
    MINOR 3 and NOTE 4.
11. **The closed rows: held**, but for NOTE 5. KERNEL-VERBS' "Spheroids" is true of this head, and
    the rows that it names exist and are open. `work.py lint` passes.

## Spec deviations

- Reported: the rule reads every edge, where the row asked for the tilt's term alone; `∫G dt` is
  elementary along a meridian; the volume was wrong on main too. Each is an improvement.
- Not reported: MINOR 1, MINOR 2, and the parameters that the tests leave out (MINOR 3).

## Rubric

- **Idiom and structure: 3.** The rule is short and reads every edge alike, but it brings a trait
  for what `read_exactly` does, and a second copy of the aslant face's measure.
- **Test quality: 3.** Difference quotients held to the certified measure, over real faces, catch
  most mutants. They leave out the frame, the sense and the edge's direction.
- **Honesty of docs and comments: 4.** What is left open is said. The moved values, the one-loop
  sentence and the appeal to DL1 are the exceptions.

## Style

I exercised Q1, Q2, Q3, Q4, Q5, Q6 and Q7, and Q8 over `spheroid.rs`, its children, and the dual's
docs. The first three matter most.

- **S1 (Q1), sure. Two spellings of "this value, that tangent".** `rule.rs:81-89` and
  `geom-core/src/dual.rs:1549-1558` have one body. See MINOR 4. The gate's other entries may hold
  more of the class: `curve_face/store.rs`, `one_foot.rs` and `editor-core/src/eval/mod.rs` each
  build a dual as `Self`, and the last is described in the gate's own comment as just this.
- **S2 (Q1), sure. `rule.rs:253-297` (`face`) is a second copy of `aslant.rs`'s
  `spheroid_face_rounds`.** Both close each loop, state its vertices, decide each section's place,
  read a `Round::of`, build the `OnSphere`, take its region, ask `edges_apart`, add the joins, and
  write `whole·region − a²·sum`. They have drifted already: one adds `slack.area` (MINOR 1).
- **S3 (Q7), sure. The bound speaks of spheroid edges on doors that take every surface.**
  `curved_face<T: EdgeRule>` asks it of a cylinder's caller, and it runs up to topo's
  `face_flux_read`, `QuadLane::certified` and `CertifiedLanes::held`, and through some forty
  signatures of tests about cones and tori. Most of those say `Decide + EdgeRule`, and the second
  contains the first.
- **S4 (Q7), likely.** `T::with_no_lane(ruled).flatten()` (`curved.rs:2786`) folds "this scalar
  does not" and "this face does not" into one `None`. The reader has to open two files to see which.
- **S5 (Q2), likely.** The comment at `EdgeRule` says that a certifying scalar "never calls either
  closure", and the underscored parameters are all that holds it.
- **S6 (Q1), sure.** `HALVINGS` is two constants, 10 in `spheroid.rs:833` and 48 in `rule.rs:112`,
  a parent and a child module, for two different halvings.
- **S7 (Q3), likely. The mutants in the doc comments are prose.** Nothing runs them, and the list
  at `rates` does not say which were not tried. Every suite of this family has such lists.
- **S8 (Q5), sure.** The new suite's header says "in every parameter of the planes that cut it",
  which is right, and the body says "in every parameter", which its rows do not hold.
- **S9 (Q2), unsure.** `carried.rs`'s note on `Round::great` ("its rate is right on the image's own
  axis alone") is what keeps the second reading, whose rate is wrong, from being used. That holds
  because a dual never meets tangents (`dual.rs:1217-1230`), and neither place names the other.
- **S10 (Q1), unsure.** `certified_again` is ninety lines that read a conic's parameter off a point
  for a circle and for an ellipse. I expect another inverse of a conic in the tree, and did not
  look for it.

## What I ran, and what I did not

Ran, in the `test` profile with debug info off: the new suite and the two older spheroid suites of
`geom-brep` at the head (46 tests with my own, no failures); the cut-body and hole suites of
`sweep` (the second at three ε); 16 mutants on the first and 5 or 6 on the others; my faces at the
head and at the base (its `geom-brep/src` checked out in place for one build, then restored); the
dual-doors gate; `work.py lint`.

Did not run: the whole suites of any crate, topo's own rows, the other gates, clippy, `fmt`, the
demos, the `probe` build, or the new suite at another ε. The mutants ran on a patched source that
is not committed as source. I did not read the PR's other reviews. The PR's body was read again
before this was written, and has no comments.

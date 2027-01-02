# Review of PR 12453, head 651cfbf8bd8

## Verdict

**APPROVE-WITH-FIXES.** 0 MAJOR, 6 MINOR, 5 NOTE.

The bound is right as far as I could break it. On 1,400 faces of my own, against my own 113-bit reference, no miss
comes from what this PR charges. What is wrong is in what is said about it: a mutant that the body and the row's own
doc say turns a row red does not, two terms said to decide on no drawn face do decide on drawn faces, and two design
pages drop a mark whose gap the PR itself records as open.

"Head" is the frozen head and "base" is 34abbac72398. Probes are in `review/probes/`, with
`crates/geom-brep/examples/s6.rs` as the reader. `mutants.patch` puts every mutant behind `S6_MUT=n`. With none set,
the patched build read one population to the same bytes as the clean head.

## MAJOR

None.

## MINOR

**1. Leaving out the offset's rate along the axis turns no row red, and the body and the row say that it does.**
DEMONSTRATED. `crates/geom-brep/tests/a_spheroid_face_carries_its_rates.rs:680-684` ("its rate along the axis, by the
steep section") and the body ("the offset's rate across or along the axis ... turns a row red"). I made the slope of
every number of `offset.1` zero in both measures (`spheroid/carried.rs:438`, mutant 7).
`an_enclosure_holds_the_rate_of_an_edge_that_stands_off` passes, and so do the 54 others matched by
`a_spheroid_face`. The term is needed: without it 281 of 1,938 rates miss on faces of ratio 10 to 200 with sections
near the poles (`p12`), by up to 8.2e2; 11 more on `p3` and 12 on `p4`. The smallest case I have is a cap with
`a = 1`, `c/a = 10`, rim at `sin v = 0.9`, raised alone along the axis: the area's rate is -2.68220045 and the mutant
says [-2.68019, 1.61751]. The same mutant across the axis does turn three rows red.

**2. "Nor does any drawn face show it" is false for the circle's and the span's terms.** DEMONSTRATED. Each was
left out alone on my drawn faces.

| Term left out | Rates it then misses | Where |
|---|---|---|
| circle's (mutant 1) | 6 of 4,930 on `p3` | one number of an edge's own `u` direction moves; `off103-41-poly-1.0-l0.3-f0` seed 7: truth -3.45e-10, read [-6.98e-11, -2.10e-11] |
| span's (mutant 4) | 19 on `p3`, 9 on `p4`, 2 on `p11` | one end of an edge's span moves; `off103-91-poly-11.4-l0.1-f0` seed 7: truth -7.1566e-9, read [-9.86e-9, -7.49e-9] |
| axis's, ratio's, anchor's | none | |

Head holds every one of these. So both can have a red row at the cost of one more moving number: an edge's own
`u_ref`, and an edge's own `t1`. The row moves only the face's numbers and the first edge's offset, so neither term
is ever asked there. Its doc says "the other bounds are over it here", which is so of its faces. The body's sentence
says it of every drawn face.

**3. A spheroid face's rate still misses where its loop's corners part, and the body says that none misses.**
DEMONSTRATED, pre-existing, and not made worse. Two sections exactly on their spheroid, the second turned 5e-10 about
the axis so that each corner parts by part of the band (`corner.py ... slide`, 60 faces of ratio 0.2 to 5):

| What moves alone | Head misses (area, flux) | Base misses | By |
|---|---|---|---|
| a vertex's stored point, first | 1, 57 of 60 | 60, 59 | up to 3.3e-10 |
| a vertex's stored point, second | 0, 56 of 60 | 60, 59 | up to 2.9e-10 |
| one end of an edge | 59, 59 of 60 | the same | up to 2.0e-9 |
| a whole edge about the axis | 59, 59 of 60 | the same | up to 1.6e-9 |
| a section or the ratio, loop kept closed | 0 | 0 here | |

The cause is the sphere face's own reading, which has no charge for a corner that parts: at ratio 1 the same loops
read as `Surface::Sphere` give the same rates to 4e-15. A sphere face's own value is out of scope, so the cause is
not a finding here. What is one is that the spheroid inherits the miss, and that the body's "no enclosure of a value
or a rate misses", `rule.rs:27-29` and the two design pages name the edge rule as all that is left. The truth here
closes the loop by chords through the stored vertices, which is the boundary that `SphereLoop::gaps` states. My
populations show the same once in `p3` (5.3e-12) and 23 times in `p8`.

**4. DESIGN and DL1 lose a mark whose gap is still open.** BY-INSPECTION of the pages, with the gap itself as the PR
measured it. `docs/DESIGN.md:487-489` and `docs/DUAL-DESIGN.md:27-29` used to mark "an edge that stands off its
surface" as not yet enclosed. They now name the spheroid's edge rule alone. But this PR writes into
`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md` that a sphere face's rates
miss, by 2.8e-10 in the radius and 1.9e-9 in the plane's distance, "with no bound charged". So "at an `Interval` the
tangent encloses the subdifferential" is now stated with one exception where the tree has two. CLAUDE.md asks that
what a rule asks for and the code does not do is marked beside the rule.

**5. A row's premise is now false.** BY-INSPECTION.
`work/ovoid/a-dual-enclosure-leaves-out-what-the-spheroids-edge-rule-misses.md:43-45` still says that no door puts a
bound in a tangent, that `Real::left_out` at a dual is the bound's value beside a zero tangent, and that every rule
in the tree whose remainder moves has the same gap. This PR is that door. It is the row that both design pages now
send a reader to, and whoever takes it starts from a premise that is gone.

**6. More is unpinned than "What the rows do not pin" says.** DEMONSTRATED. The body lists five terms. Each of these
also leaves the 17 rows that I ran green: the joins' slopes (all of them), the mean stretch's tail, the strip ends'
`around`, the offset's `2·field·off`, the radius's own scale, the pieces' half-step reach and the division by
`small`. So does leaving out the five terms, both of the first two and the ends' all at once. Two of these are
not idle. Without the joins' slopes two more drawn rates on `p3` miss, by up to 4.8e-11, 8.8 times the width. Without
the radius's scale (`carried.rs:302`, mutant 9) 240 drawn rates miss where a face off its spheroid grows whole, by up
to 5.7e-8 (`off103-26-parallel-14.9-l0.3-f30` seed 10, 7 times the width). The body says that the
joins and the tail "are bounded too" and nowhere that no row would see it if they were not.

## NOTE

**a. The axis's term for a strip is not needed.** Derived, and DEMONSTRATED not to decide. In the frame that turns
with the axis, the rate of each across part and of each along part already carries the axis's turn, since `each`
projects on `k` as a dual. `turned` (`carried.rs:435`) charges it again. Without it nothing missed on `p3`, `p4`,
`p11`, `p12` or the two-section faces, and the width of a rate as the whole face turns falls to 0.54 (area) and 0.60
(flux) of what it is, in the median. That is the one cheap tightening I found. The anchor's own turn is the part I
would check before taking it out.

**b. What the change costs where an edge moves alone is not said.** DEMONSTRATED. The table is of faces whose edges
stay sections. Where one number lifts an edge off, the rate is now known to about its own size: a hemisphere-like cap
with `c/a = 1`, rim at `sin v = 0.3` raised alone, has area rate [-9.69, -1.75] where the truth is -5.72. On an exact
face base read such a rate to 1e-13, and for `c/a` other than 1 that was wrong (0.1: read -17.999, truth -1.816). The
width is honest. A reader of the table would not expect it.

**c. The derivation does not name two small pieces.** The corner triangles between a strip's end and its neighbour's,
and the cross term of one side's rate with the other side's offset. Both are second order and under the charges by my
count, and no probe found them.

**d. The cost in time is nothing that I could measure**, though `slack` bounds 128 pieces an edge at every reading
and a dual then drops two of the three. 60 faces at `DualInterval`: 1.24 and 1.29 s on head, 1.55 and 1.58 s on base,
with other work on the machine. `Interval` and `f64` were within noise.

**e. Ratios under about 0.001 give the whole line.** 241 of mine, on 13 faces, all with `c/a` under 0.0009. The body
says so, and its figure of 0.0016 fits.

## The claims

1. **The derivation: held.** I derived the variation, the two parts of each rate, the ends, the ratio's field, the
   flux's divergence and the joins by hand and agree. `field.py` (600 samples, 50 digits): the field's slope over
   `2c` is at most 1.0 once the `16·share` division is in, and the ratio's over `2/w + 2c` is at most 0.96, so both
   are bounds and nearly tight. The window of `3·G·σ` is needed: without it they fail on flat spheroids. Every
   quantity that the strip reads is on the list. *Which of the five can decide alone*: the circle's and the span's
   do (MINOR 2). The axis's cannot (NOTE a). The ratio's and the anchor's did not on any face I drew, and I have
   neither a face nor a proof that none exists. The body's 4 rates for the anchor I did not reproduce.
2. **No rate misses: held for what this PR charges, broken as the body words it** (MINOR 3). Twelve populations, 1,400
   faces, 33,898 enclosures of values and rates: rectangles, caps, annuli, lunes, many-sided faces, holes, ratios
   1.1e-4 to 9.7e3, sections near the poles, faces small beside their spheroid, moved up to 1,000 radii, 16 seeds each
   (single numbers, shift, scale, turn, ratio, a plane's own, all at random), three populations over boxes read at 6
   corners. 24 missed, all of MINOR 3's kind. Of the same 33,898 base missed 18,241.
3. **Joins and the tail: held.** `join_form.py`: `|G|/|κ − 1|` at most 0.39, its slope 0.5, its rate in the ratio
   0.17, against 1, 2 and 1. The tail's slope by hand. `read_by`'s `unread` (`spheroid.rs:892`): a dual takes the
   value from the closed form and the derivative from the rule, *read only*.
4. **No other caller: held, by search.** On main as it was on 2027-01-02, `Real::left_out` is called in
   `cone_shape.rs`, `spheroid.rs` and `spheroid/carried.rs` and nowhere else outside geom-core, and no file changed
   since the base adds one. The cone's list is whole by reading. I found no `unbounded` that should not be there.
5. **Values did not move: held.** 7 populations read at both commits: `f64`, `Interval`, the certified quadrature,
   `Sym<f64>`, `Sym<Interval>`, `Dual64` with its rates, and `DualInterval`'s values. 12,740 lines, byte for byte the
   same, refusals included. `Probe` was read only.
6. **The widening is what the body says: held**, with NOTE b. For seeds that keep each edge a section, medians on my
   exact faces, over the face's size:

   | `c/a` | area before, after | flux before, after |
   |---|---|---|
   | 0.01 to 0.1 | 3.7e-11, 1.6e-10 | 2.6e-12, 1.1e-10 |
   | 0.1 to 1 | 3.3e-12, 1.1e-11 | 1.2e-12, 1.3e-11 |
   | 1 to 10 | 5.0e-12, 1.2e-11 | 1.6e-12, 8.5e-12 |
   | 10 to 100 | 1.3e-11, 1.8e-10 | 2.4e-12, 7.2e-11 |

   The same factors as the body's. The loosened limit is for 0.01 and 100 alone and is about twice the widest that
   the body states. I did not measure that widest. NOTE a is the tighter bound.
7. **The cone: held.** A band up to an oblique section, 5 half angles by 4 leans. With the half angle or the section
   moving alone base missed 38 of 40 (half angle 0.01, lean 0.3: read -2.5587, truth 0.98786). On head all 40 are the
   whole line, and where nothing moves the rate is exactly nothing.
8. **DESIGN and DUAL-DESIGN: broken in part** (MINOR 4). They decide nothing new.
9. **The tests can go red: broken in part** (MINOR 1 and 6). On the clean head all 19 rows of
   `a_spheroid_face_carries_its_rates` pass.

## Spec deviations

- *Reported*: a loosened limit, the cone left unbounded, five terms unpinned.
- *Unreported*: the further unpinned terms (MINOR 6); the sphere's mark taken out of two design pages with the
  spheroid's (MINOR 4).

## Rubric

- **Idiom and structure: 4.** A door that cannot be called without its list is the right shape. `OnSphere` keeping a
  sum and its parts side by side costs it the point.
- **Test quality: 3.** An independent truth and a box row, but the row names a mutant that it does not catch, and ten
  mutants at once leave every row green.
- **Honesty of docs and comments: 3.** The costs and the loosened limit are volunteered. Two statements about
  evidence do not hold.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The ones that matter most are marked **(!)**.

1. **(!) `spheroid/carried.rs:283-372`, sure (Q2).** About seventy lines of proof stand over one function, and the
   code is shorter. The constants (`3`, `16`, `1.5`, `4`, `6`) are justified there in prose, in another order than
   they are used, so checking one means holding both at once. I needed a separate derivation to follow it.
2. **(!) `spheroid/carried.rs:370`, `cone_shape.rs:431`, `spheroid.rs:888`, `rests.rs:11-14`, sure (Q2, Q5).** "The
   list is whole" is the one thing that soundness rests on, and it is a sentence at each place. The type refuses an
   empty list and cannot see a short one. A class: every future caller adds another such sentence. MINOR 1 shows that
   a term can go without anything noticing.
3. **`spheroid.rs:436-440`, sure (Q1).** `OnSphere` holds `strips`, the sum, beside `sides`, the parts of that sum, in
   step by construction only. `slack` takes both (`carried.rs:292`), so a caller may pass parts that are not the
   sum's.
4. **`spheroid/carried.rs:598`, sure (Q1, Q3).** The unit row does exactly that: a strip that is not nothing beside an
   empty `&[]`. It reads values alone, so it passes, and it shows the signature allowing what its doc rules out.
5. **`spheroid/carried.rs:65-71` beside `:50-60`, likely (Q1).** `Strip` holds `round` and the span again, where
   `Carried` has `round` and its edge's `t0` and `t1`. Three records now describe one edge's reading.
6. **`spheroid.rs:888-901`, likely (Q5, Q7).** `unread` builds a list of every number so as to say that nobody reads
   it. Its safety is a fact about another function (`measure` takes the rates from the rule). If that changes, the
   answer is a silent whole line and not a failure.
7. **`dual.rs:1352` and `:666-670`, likely (Q1).** `ENCLOSES = false` and a `swing` that answers nothing for `f64` say
   one thing twice. With the early return in `left_out`, `f64`'s `swing` is never reached.
8. **`spheroid/carried.rs:373-470`, sure (Q7).** One function of about a hundred lines with two closures, one of five
   parameters that are all `T` or `[T; 2]`. Swapping across and along at the call compiles. The names `of`, `at`,
   `each`, `over`, `own` and `wide` do not help. Inside `each`, `[a, b, c]` shadows the radius `a`.
9. **`spheroid/carried.rs:65`, `:59`, likely (Q1).** The type is `Strip`, its field in `Carried` is `edges`, the
   collection is `sides`, and the parameter is `edges` again, where `edges` elsewhere in the module is the loop's.
   `strip`, `strips`, `Strip` and the test's `strip` are four different things.
10. **`a_spheroid_face_carries_its_rates.rs:642` beside `:604-620`, likely (Q1).** The new `strip` and the closure
    `strip` of `an_enclosure_holds_the_area_inside_the_feet` both integrate what a raised rim moves the area by. One
    could be the other's case.
11. **`a_spheroid_face_carries_its_rates.rs:721`, `:787`, `:395`, unsure (Q3).** Three slacks and two limits
    (`1e-12 * size * 20`, `2e-11`, `2e-5`) each chosen for its row, with "the truth is an `f64`'s" as the reason. I
    could not tell how near any of them is to the error it covers.
12. **`a_spheroid_face_carries_its_rates.rs:755`, likely (Q3).** The box row's doc says that how a slope counts over
    the box is geom-core's row. So at this level only the strip's whole rate is caught, and a slope read at the box's
    middle inside `strip_rests` would pass here.
13. **`cone_shape.rs:431-434`, likely (Q5).** The cone's area and flux are the whole line in any slot where its arc
    moves, and neither DESIGN nor DL1 says so. It is sound, and a reader who is sent there for what an enclosure of a
    rate is good for is not told of a class of face with none.
14. **`.config/nextest.toml`, unsure (Q8).** One more edit to a filter of several thousand characters on a line. A
    class, and not this PR's.
15. **`work/scalar/a-bound-left-out-has-no-rate-in-a-duals-enclosure.md`, sure (Q4).** Closed for the spheroid and the
    cone, with the cone's row opened in its place and the sphere's rates left to a P-row that no design page links.
    See MINOR 4.

## What I executed, and what not

Executed: the twelve populations at both commits; the two-section faces; the values' comparison; `cone` at both
commits; my reference's own check by finite differences; `field.py` and `join_form.py`; 17 mutants over four
populations and two sets of two-section faces; all 19 rows of `a_spheroid_face_carries_its_rates` on the head, and 17
of them under each of fifteen mutants or sets; the 55 rows matching `a_spheroid_face` under mutant 7.

Not executed: the workspace's suites, clippy, the gates, the demos, geom-core's tests and geom-brep's unit tests
(the cone's new row among them), topo and sweep, other ε, and the mutant that multiplies the offset's slope by the
strip. `Probe` and `read_by`'s `unread` were read only. The populations draw single numbers at random, so not every
number of every face moved alone.

**To run one again.** `gen.py SEED COUNT MODE LO HI > p.txt` with `LO HI` the powers of ten of `c/a`: p1 101 150 exact
-4 4; p2 102 260 off -4 4; p3 103 200 off -1.5 1.5; p4 104 80 small -2 2; p5 105 90 box -1.5 1.5; p6 106 40 box -3.5
3.5; p7 107 60 box0 -1.5 1.5; p8 108 80 v -2.5 2.5; p9 109 160 off -3.2 -1.2; p10 110 80 off 1 3; p11 111 120 sharp
-2.3 -1; p12 112 80 sharp 1 2.3. Then `g++ -O2 -std=gnu++17 truth.cpp -lquadmath`, `./a.out 6 < p.txt > p.truth`,
`s6 p.txt rates > p.rates` and `compare.py p.truth p.rates`. `roles.py` says which number moved in each miss.

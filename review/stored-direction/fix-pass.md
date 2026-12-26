# Second read: a stored direction, frozen head `e4064688920`

Read against `3b4d395872c` ("base"), main with PR 11642 in it, which is what the
head has merged. The first read is `report.md`, beside this file. `u = 2^-53`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Every first finding is cured, or was ruled and is disclosed. The figures of
the disclosed cost are right on this head, all of them, and at 1e-9 and 1e-6 no body
was lost, up to 10,000 repeats of one motion. The three new MINORs are two sentences
that are not true of the head and one class of readers that the second of them names
falsely. None moves a verdict.

## 1. The first findings

| | what became of it | how I know |
|---|---|---|
| M1 | **Ruled, and disclosed rightly** | measured again on both trees, below |
| m1 | cured | the two exact counts are ceilings of one in five. Green here; red when a leg's foot is taken from the chart |
| m2 | cured | the row asks for the rule's own answer, bit for bit. Green, and red under a plain quotient |
| m3 | cured | `swing` takes a `SwingPlane` and a `UnitVec2`. My probe's `swing(2, 0)` no longer compiles |
| m4 | cured | on a composed frame the chart point less origin, radial and axis is zero by form at 128, 512 and 4,096 terms. `plane_normal` takes the axis as it stands (read) |
| m5 | cured | the row goes red when a moved direction, or a swung one, is divided at `Sym` (two plants) |
| m6 | cured in the words | the README and the module doc now say what moves and what does not. My counts agree: a frame's axis 1.07%, a permuted direction 2.5%, a made, turned or negated one 0 |
| m7 | argued down, and right | the row's two readings are equally wide, since a direction at `Interval` is now each component's own range, which the second reading must hold too. The row could not fail, and is gone and filed |
| m8, S1 | cured | the named places were read again; a search for the old wording finds none |
| S2 | cured | the open rows named are reworded. What still names a retired door is closed rows |
| S3, S5, S6, S7, S8, S9, S10 | cured | read |
| S4 | cured in part | the module doc of `unit_vec.rs` is right now, and is 69 lines |
| n1, n4 | nothing was owed | for n4: the recognizer refuses a vector with no direction before either `along`, so no poisoned curve comes of it (read) |
| n2 | cured | `stated` takes `(1e160, 0, 0)` and `(1e-170, 0, 0)` (run) |
| n3 | cured | the README says that the comparison only picks a form |
| n5 | cured | the lever limits are taken from 21 poses (read, not run) |

**M1, the disclosure.** `k-probe <ε> flip 30` and `k-probe 1.37e-12 door 20`, against
each tree. Both columns of the table in the PR body, the tracker row and the closed row
come out the same to the digit:

| ε | brick | moves | worst end, base / head | valid of 30, base / head |
|---|---|---|---|---|
| 1.37e-12 | 200 m | 300 | 7.55e-13 / 3.23e-12 | 30 / 16 |
| 1.37e-12 | 600 m | 100 | 1.15e-12 / 6.29e-12 | 29 / 7 |
| 1.37e-12 | 1000 m | 30 | 1.03e-12 / 1.93e-12 | 30 / 20 |
| 1.37e-12 | 1000 m | 100 | 1.89e-12 / 6.29e-12 | 19 / 2 |
| 1.37e-12 | cube, 1132 m | 30 | 1.42e-12 / 2.71e-12 | 28 / 19 |
| 1e-11 | 600 m | 300 | 2.04e-12 / 1.82e-11 | 30 / 25 |
| 1e-11 | 1000 m | 300 | 2.91e-12 / 1.94e-11 | 30 / 18 |
| 1e-11 | cube, 1132 m | 300 | 4.98e-12 / 3.18e-11 | 30 / 21 |

The notched beam finishes in 13 of 20 after 30 moves and in 0 after 100 (base 20 and 11).
So PR 11642 moved none of it.

**A natural use at 1e-9 or 1e-6 that loses a body: none found.** Six bricks, five
rotations each, 1,000, 3,000 and 10,000 repeats: all valid at both ε. The worst end is
5.2e-10 m, at 1 km after 10,000 (base 1.7e-11). The notched 1 km beam still cuts, 5 of
5, after 10,000. Sixteen shapes (turned, lofted, swept bodies among them), up to 300
repeats: all valid. At about 6.5e-14 m a move, a 1 km line needs some 15,000 repeats to
reach 1e-9. A pattern poses each copy by its index times the step, and not by the copy
before it (read), so no authoring door found here repeats a baked motion.

## 2. New findings

### MAJOR

None.

### MINOR

**f1. "No read divides" is true of `UnitVec3::get` and not of what reads it**
(`crates/geom-core/README.md`, "A stored direction"; the PR body, twice). By search and
reading. These divide by the length of a stored direction or of a frame's axis, or
multiply by it, in production code:
`crates/geom/src/curves.rs:844` (`closest_params`), `:886` (`Line::coefficient`, so
`param`, `foot` and `offset`), `:991` (`height`, `distance`);
`crates/geom/src/cover.rs:343`, `:384`, `:1570`, `:2016`, `:2161`, `:2441`;
`crates/geom/src/carrier_speed.rs:397`; `crates/geom-brep/src/shared_run.rs:186`;
`crates/geom-brep/src/extent.rs:684`, `:2356`; `crates/geom-brep/src/tangent.rs:473`,
`:477`; `crates/geom-brep/src/props/curved.rs:1231`;
`crates/topo/src/boolean/insert.rs:2790`; `crates/topo/src/offset_axial.rs:3153`;
`crates/topo/src/injective.rs:23673`; `crates/topo/src/props/quad_lane.rs:802`, `:1910`;
`crates/sweep/src/blend/battery.rs:3463`, `:3966`.
All stood on the base. No parameter factor is among them. At `f64` each is a factor of
one to rounding. At `Interval` it costs width: `Line::param` of a moved line's moved end
is about one and a half times as wide as the plain dot (5.6e-2 against 3.7e-2 on a
composed frame over a box of 1e-3; DEMONSTRATED). Its form still folds to zero wherever
the dot's does. The open row `rate-reads-an-axis-length-the-unit-axis-type-retired`
holds the one in `injective.rs`; no row holds the rest. No verdict was seen to turn on
one. Confidence: sure.

**f2. The PR body misstates what `UnitVec3::stated` refused.** It says that it "refused
lengths whose square leaves the format". That was an earlier commit of this branch. On
main it refuses every vector that is not unit within its rounding (`(3, 0, 4)` is a
pinned refusal there, `step-import/src/build.rs`), and here such a vector is the unit
vector along it. So what the import accepts widened by more than the body tells: a
direction of any length that `build.rs` or a promoted spline hands over, where main
refused the record or left the curve unpromoted. I found nothing wrong with the new
answer. By reading both. Confidence: sure.

**f3. Axes are made again from the column in seven places, against the module doc's own
rule** (`unit_vec.rs:28`, "a frame's axis is taken as a direction by `RigidMotion::w`
... and not made again from the column"): `crates/geom/src/cover.rs:381`, `:1197`;
`crates/topo/src/boolean/section_cert.rs:1051`; `crates/topo/src/ring_path.rs:627`,
`:1413`; `crates/geom-brep/src/curve_pair/on_surface.rs:1014`;
`crates/geom-brep/src/pair_section/cylinders.rs:460`. In about 1% of frames the result
is an ulp from `axis_unit()` (DEMONSTRATED for the two spellings, 2,135 of 200,000; not
for these seven). None of the seven compares bits, as far as I read. Confidence: sure
that they are there, likely that nothing turns on them.

### NOTE

**g1.** The PR body's "Measured before PR 11642 was merged in, and not repeated since"
is out of date with this report: the figures hold on this head.

**g2. Why the flush union's enclosure narrowed.** The body says that it was not traced.
For an edge a metre long whose ends stand 700 m out (each coordinate of `b − a` a box of
±3.6e-13), the direction's own component was 1.44e-12 wide on the base and is 3.3e-16
here: the plain quotient counted the length's width a second time. The pin fell by
1.36e-12. DEMONSTRATED on that edge; that it is the pin's whole cause is likely, and not
shown.

**g3. The ceilings of one in five are loose.** The rows read about 45 and 28 of 480, and
96 passes. A change that doubled the count would pass in silence. They do catch the
defect named: 300 and 390 under my plant, which is coarser than the one that the doc
counts ("three in ten", not repeated).

**g4. The placed wireframe's row moves by a translation alone**
(`a_placed_curve_keeps_the_part_of_its_carrier_that_it_is`). Run here under two turned
placements through holders in inches and in centimetres, the quarter circle and the
segment both end where the closed form puts them. So the code is right, and the row does
not hold it under a turn.

**g5.** Two directions made by hand, both a bare `Vec3` that is read at once and not
stored in a carrier: `topo::lean::direction` (`crates/topo/src/lean.rs:205`, `v` times
the reciprocal of its length, new from main) and `Leaned::of_line`
(`crates/topo/src/star/cut.rs:117`). They are a few `u` off unit. Read.

**g6.** On a composed frame, `Frame::radial` against the chart point is undecided at 32
terms where the base decides it. At 128 and above both decide. No shipped session that I
found holds so few terms.

## 3. The questions asked

**No read divides (2).** f1 for readers. For makers: `UnitVec3` is constructed only by
`along` (which `new`, `levered`, `new_scaled`, `chord` and `stated` go through), by a
move's image, by a frame's axis as it stands, by a negation or a permutation, and by the
scalar's own walk. No other maker, and no `stretch` or factor, was found by shape
(`normalize`, `norm`, `norm_squared`, a tuple returned beside a curve).

**`corrected_unit` (3).** It ends for every input. The loop goes on only while
`1 + |v·v − 1|`, a float of at least 1 or an infinity, strictly falls, so it cannot
repeat a value; a NaN leaves at once as poison. At most three divisions over 3,000,000
draws, the subnormal and the largest numbers among them. A made or turned direction made
again keeps every bit: 0 moved of 3,000,000 made and 200,000 turned (on the base 664,636
of the first). Its negation too, since squares and quotients do not see a sign: 0 of
200,000. By two makers the same three numbers give the same bits, because there is one
maker. Two different multiples of one direction can differ by an ulp, as can a permuted
one. The readers that compare stored numbers (`same_content` under `one_stated_conic`,
and the screw's) compare records carried by one motion, or a record with itself, and do
not take two multiples to be equal (read).

**`carrier_at` and the wireframe (4).** A span is never wrong there, as far as I could
make one. A stated `LINE` or `CIRCLE` has no span, nor has a spline that stays one: its
knots are kept, and its control points move. A span exists only where a spline was
promoted to part of a circle or a line, and then in kernel metres or radians, so the
file's unit is out of it before the placement. A mirrored or scaled placement is refused
before it gets here (read). The other merges resolve as they should. The recognizer's two
unguarded `along` calls each stand after a refusal of a vector with no direction.

**What main brought in (5).** The spheroid, the screw, the release, the draft, the star
and the walk make their stored directions by `along` or an exact axis, and none rescales
by one. g5 is what is left.

**The pins (6).** All right, by dumps of both trees:
- the oblique washer: every vertex the same bits; one face of 25 triangles lists the
  same 25 in another order;
- the hemisphere's cap: all 61 vertices the same bits; in the flat disc 8 triangles are
  others on the same corners, which stand on one circle. The cone's cap is unmoved;
- the flush union: refuses at the least ε on both trees by the same decision at the same
  sample, each with its own `hi`; at 1e-9 it holds on both, at `f64` with the same
  counts. A smaller `hi` about a gap that is truly zero is a better reading (g2);
- the `session_box` fixture: its held edge is now as long as the arc's span, which is
  what the rows after it read. All 21 rows of the module pass at the least ε, 1e-9 and
  1e-6.

**The PR body (7).** True of this head but for f1 and f2, with g1 and g2 to be brought up
to date. Checked by running: the cost table, 32% and 0.8% (32.3% and 0.86%), 1% and
2.5%, both mesh pins, the flush pin. By reading: the doors that went, the three deleted
files, the one caller, the four poses, the three filed rows and their bands. Not checked:
that main's own median pose failed five of the lever limits, and that main's tour tests
do not compile without the `klein.rs` word.

STEP, written and read back three times (19 shapes, four poses, 1e-9 and the least ε):
the head settles no later than the base in sum, and one body that the base refuses to
read at the least ε (the 1132 m cube) reads here.

## Style

**T1. One table in two tracker rows** (Q4; sure). The eight-line cost table stands in the
open row `a-long-chain-of-baked-moves-…` and again in the closed row's "Built", which also
links to the first.

**T2. History in a test's comment** (Q4; sure).
`self_intersection_proves_injectivity.rs`, `a_flush_union_at_the_session_boxs_wall_holds`:
"At 1e-12 it was the crossing edge's insertion, `hi` 1.364e-12" tells of an ε that is no
longer admitted. It stood before; the unit edits the sentence beside it.

**T3. "Kept for bits"** at `Line::coefficient` (Q1; unsure). The comment keeps a division
by one for the sake of a rounding that another module reads. It is the one place that says
why a division of f1 stays.

`SwingPlane`, `Frame::radial` as a direction, `ConeSlope::heading` and the README's
section read well, and the section is short enough.

## Planted defects

Over `geom-core`'s `linalg` and `sym` rows and `topo`'s transform and leg rows, all green
unplanted.

| plant | red |
|---|---|
| plain quotient for `corrected_unit` | `a_direction_stored_again_keeps_every_bit`, `a_vector_with_no_direction_reads_as_poison`, `a_squared_frames_v_is_a_cross_product_over_its_length` |
| a moved direction divided at `Sym` | `a_moved_lines_end_is_its_moved_vertex_as_a_form`, and three rows of `sym` |
| a swung direction divided | the same row |
| a direction's image stored undivided at `f64` | seven rows of `linalg`, one of `sym`, two of `chain_rows` |
| a leg's foot taken from the chart | both rows under a ceiling |

## Ran, and only read

Ran, one build at a time on the shared machine: probe crates against both trees (`flip`,
`door`, `same`, `step`, the direction probe at `f64`, `Interval`, a dual and `Sym`);
`mesh`'s two pinned rows, `sweep`'s flush row and `step-import`'s wireframe on built test
binaries; `sweep`'s `a_motion_changes_no_parameter` at the least ε and 1e-6; the five
plants. Only read: the merges, the production diff of the import, the lever rows, the
filed rows, and everything marked so above. Not run: a full fast set, the slow rows, the
viewer, Python. `same` was cut off by its time limit at the sixteenth shape of nineteen.

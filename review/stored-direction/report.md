# Review: a stored direction, frozen head `f2fadaea96`

Read against `699af135`. Also read, beside it, `git diff f2fadaea96 a79d580692`
(the README's wording and the tests-only restatement); the head reviewed stays
`f2fadaea96`. No proposal of a fix is made here.

## VERDICT: NOT-MERGEABLE-AS-IS

One MAJOR, demonstrated: a long body turned many times by one motion is refused
on the head where the base validates and cuts it. The row predicted it and its
"Built" section does not say that it is still there. The rule itself is built
well: nothing else that was tried moves a verdict.

Units: `u = 2^-53`. "Base" is `699af135`.

## Findings

### MAJOR

**M1. A line's end leaves its vertex when one motion is repeated**
(`crates/topo/src/transform.rs`, `map_isometry`; `crates/geom-core/src/linalg/rigid_motion.rs`,
`image_of`). DEMONSTRATED. Confidence: sure.

A motion's matrix is a few `u` off a rotation, and the same few `u` at every use.
The vertices take that stretch at each move; the direction is now made unit and the
parameters stay, so a line's end parts from its vertex linearly in the count. The
base took the same stretch into the parameter. A drawn chain of different motions
averages it out, so chains show nothing; one motion applied over and over does not.
Bricks 3 m by 2 m by the length given, 30 random single rotations each, counted by
`topo::validate_geometric`:

| ε | brick | moves | worst end off its vertex, base / head | valid of 30, base / head |
|---|---|---|---|---|
| 1.37e-12 | 200 m | 300 | 7.6e-13 / 3.2e-12 | 30 / 16 |
| 1.37e-12 | 600 m | 100 | 1.2e-12 / 6.3e-12 | 29 / 7 |
| 1.37e-12 | 1000 m | 30 | 1.0e-12 / 1.9e-12 | 30 / 20 |
| 1.37e-12 | 1000 m | 100 | 1.9e-12 / 6.3e-12 | 19 / 2 |
| 1.37e-12 | cube of 1132 m | 30 | 1.4e-12 / 2.7e-12 | 28 / 19 |
| 1e-11 | 600 m | 300 | 2.0e-12 / 1.8e-11 | 30 / 25 |
| 1e-11 | 1000 m | 300 | 2.9e-12 / 1.9e-11 | 30 / 18 |
| 1e-11 | cube of 1132 m | 300 | 5.0e-12 / 3.2e-11 | 30 / 21 |

Command: a probe crate built against each tree, `k-probe 1.37e-12 flip 30` and
`k-probe 1e-11 flip 30`. Through the finished door (`moved_by`, then
`boolean::subtract` of a notch, 1 km beam, ε 1.37e-12, 20 poses, `k-probe 1.37e-12
door 20`) the moves all succeed and the cut is what is lost: after 30 moves the base
cuts 20 and the head 13; after 100, the base 11 and the head 0. The refusal is a
`CrossingInsertion` whose edge fails `EndpointEnd` at the escalation. At 1e-9 and
1e-6 the drift reaches no verdict (up to 300 moves).

No row in the tree sees it: `chain_rows`' brick draws a new motion each time, and
the one motion that is pinned repeated (7° about `(1, 2, 3)`) happens to be a benign
one, where head and base read alike. The replacement for the deleted row,
`a_motion_changes_no_parameter`, does not ask that a line's end stands on its
vertex. The implementer's probe of moved bodies (207 cases at three ε, no body
refused that the base builds) agrees with mine for one move and for drawn chains;
it differs only here, and I take it to hold no repeated motion.

### MINOR

**m1. Two exact-count rows are red on the head, green on the base, and are in no list**
(`crates/topo/src/ruled_region_rows.rs:960`,
`a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, 44 for a pin of 45;
`crates/topo/src/torus_region.rs:1862`,
`a_torus_faces_circle_legs_read_no_chart_frame_at_the_escalation`, 27 for 28).
DEMONSTRATED on clean worktrees of both commits at the default ε, one `cargo nextest
run -p topo --lib` each. Both rows are in the slow set, so a fast set
passes over them and the nightly run would not. `a79d580692` does not touch
them. Each count falls by one and every answer still agrees with the window, so the
change is benign; the pin and the prose history beside it are not kept. Confidence: sure.

**m2. A fuzz row is red about one run in six**
(`rigid_motion.rs`, `a_squared_frames_v_is_a_cross_product_over_its_length`).
DEMONSTRATED (1 of 10 runs, at `5.95u`). Its `5u` in squared length was the
quotient's bound and not the new rule's. See "The two questions" below.
`e772920de6` answers it. Confidence: sure.

**m3. `RigidMotion::swing` stores a pair as unit on the caller's word** (C1)
(`rigid_motion.rs:1226`). DEMONSTRATED. `RigidMotion::<Interval>::identity().swing(2, 0)`
is `[0, 0] [0, 0] [2, 2]`: a certified direction two long, from a `pub` door. The base
gave NaN there. The module doc and the README say that no door can do this. Its one
production caller (`crates/geom/src/pole_form.rs:61`) passes a slope's sine and cosine,
so no body shows it. Confidence: sure.

**m4. `Frame::radial` and `Frame::tangential` lose a reading at `Sym` on a composed frame** (C4)
(`crates/geom/src/frame.rs:117`, `:125`). DEMONSTRATED. They go through `along`, which takes
the root of a length, where the module doc says that a frame's combination
`w·cos + u·sin` is stored undivided. On a frame that is a product of two parametric
motions, `surface.eval(u, v) − (origin + radial(u)·r + axis·v)` is undecided in all three
components at 512 terms by degree 16 and 32, where the base decides zero by form. No body
verdict was seen to move: six bodies, composed or not, answer alike on both trees at
`Sym`. `plane_normal` (`crates/sweep/src/blend/battery.rs`) has the same shape: it takes a root of
an axis that the frame hands out as unit. Confidence: sure of the reading, and that none of those
verdicts moves; likely for `plane_normal`, which was read only.

**m5. The row that guards "undivided at `Sym`" cannot go red for what it names**
(`unit_vec.rs`, `stored_rows::a_moved_lines_end_is_its_moved_vertex_as_a_form`).
DEMONSTRATED. Its doc says red where a move or a read divides by the image's length. With
a moved direction divided at `Sym` it stays green, as do the sweep's and the STEP
import's rows; only three rows of `sym` about its operation table fail. The
README gives this same reason for not dividing. On turned and squared frames the root
does fold; it does not on composed ones, and no row holds one. Confidence: sure.

**m6. "What is stored is what storing it again gives, bit for bit" is false of what is stored as it stands** (C2)
(`unit_vec.rs`, module doc; README, "A stored direction"). DEMONSTRATED, 200,000
draws: a frame's axis taken out as a direction moves when made again 2,135 times
(1.1%), and a direction carried by an exact relabelling of the axes 4,956
times (2.5%). A made, a turned and a negated direction never moved. The base moved
40,619 and 64,344, so this is far better than before; the sentence claims more than that, and
the README at `a79d580692` ("written and read back, it does not move") claims the
same. The same cause gives one axis two spellings: `axis_unit()` and
`along(frame.axis())` part in 1% of frames. Confidence: sure.

**m7. Three rows lost the power to fail that they had** (C9)
(`crates/geom-brep/src/certify.rs`). In `a_direction_is_as_tight_as_the_tighter…` the
premises are deleted and the second case is now three zeros, which tells no reading from
another; its neighbour's `narrowed > 100` is deleted with it, and the meeting of two
readings that they guard has no live effect (filed, by the unit). BY READING. The containment
row's "the premise" is inverted in place. Confidence: likely.

**m8. Prose that describes the rule of an earlier commit of the branch** (C10). The branch
first stored a vector as made and divided at the read, then turned over; the text did not
all follow. Listed under Style, S1. The one that misinforms a decision is the
row's own "Built": "a move stores its image", where a move at `f64` divides.
Confidence: sure.

### NOTE

**n1.** The factor's rows are gone in kind, and the plants show what stands in for them. A
moved spline row dropped: red `a_motion_changes_no_parameter`. A direction stored undivided:
red four rows (`a_direction_moved_many_times_reads_unit`,
`a_direction_stored_again_keeps_every_bit`, and the two `chain_rows` bricks). So
each deleted row's defect is caught, except a line's end leaving its vertex (M1).

**n2.** `UnitVec3::stated` answers `None`, "names no direction", for `(1e160, 0, 0)` and
`(1e-170, 0, 0)`, which `along` makes correctly. As on the base. The README says that every
vector of finite nonzero length has a direction. A file cannot reach it by accident.

**n3.** `corrected_unit` does measure how far from unit a vector is, `|v·v − 1|`, to choose
which form to keep. By reading, no decision reads it and no refusal comes of it, so
"nothing measures how far from unit" is right in intent and wrong as a sentence.

**n4.** The protection that poisoned a non-unit vector handed in by a bug (`checked`,
`held`) is gone, as the rule asks. `crates/step-import/src/recognize.rs` once
answered `None` for an axis with no direction and now makes a poisoned curve; I did not find an
input that reaches it (unsure).

**n5.** Some guards widened with the unit and are honest where measured, or carry no reason
where they stand: `CENTERED_WIDTH_RATIO` 0.35 to 0.5, cone 26's flux guard 3e-13 to 6e-13 in
the lever rows (put back to 3e-13 in `a79d580692`), the plane-frame family rescaled
to `6e-5·eps()`. Read only, but for the second, which the table below bears on.

## The two questions about the correction's error (C2, C7)

- **What the rule leaves.** Worst found over 120 million vectors: squared length off one by
  `6.32u` corrected, `5.48u` for the plain quotient, so in length `3.2u` against `2.7u`. Each
  component against the true unit vector: `2.33u` corrected, `2.52u` quotient. So the
  implementer's `6.2u` is right, and per component the new rule is the better.
- **Is a reader sized for the quotient?** None found that the new error breaks.
  `running.rs` `DIRECTION_UNITS = 4` per component has room, though its guard row draws
  `Vec3::normalize` and not the rule that stores (a guard on the wrong function: it should be
  known to hold `2.33u` by the measurement above only). `curve_pair/pose.rs`'s 4.5u is about
  length, so `3.2u` keeps it, and its total of `15.1u` under `16u` stands. The `u`-per-operation
  charges in `intersect.rs` and `ssi/enclose.rs` were read and leave room.
- **Does a row still hold how far from unit a stored direction may be?** For directions,
  yes: `a_direction_moved_many_times_reads_unit`, `a_direction_stored_again_…` and both
  `chain_rows` hold the computed length to `2ε`, and all of them go red undivided. For a frame's
  columns, `every_mint_stores_a_rotation_within_its_bound` (`MINT_UNITS = 4`) does. After
  `e772920de6` no row states a bound for `v` alone, and I think that none is owed.

## The restated rows (`a79d580692`)

1. **The limits that grew are honest, and the old ones were lucky.** A guard is four times one
   pose's miss. I turned the same faces by 17 nearby angles (31 for the sphere) on both trees
   and read each record's reference with the repository's oracles. Misses over the area,
   median and worst:

   | limit | base | head | new limit |
   |---|---|---|---|
   | cone 3, shape, 5e-15 | 1.2e-14, 2.4e-14 | 1.2e-14, 2.4e-14 | 3e-14 |
   | cone 4, shape, 5e-15 | 1.6e-14, 2.9e-14 | 1.6e-14, 2.9e-14 | 7e-14 |
   | cone 18, shape, 3e-16 | 7.4e-16, 2.3e-15 | 9.3e-16, 2.3e-15 | 6e-15 |
   | cone 20, flux, 2e-14 | 2.2e-14, 7.8e-14 | 1.8e-14, 7.7e-14 | 2e-13 |
   | sphere patch at R 250, area, 2e-15 | 1.2e-14, 3.7e-14 | 9.7e-15, 3.7e-14 | 3e-14 |

   Over 323 placed cone readings the median, the 90th percentile and the worst agree between the
   trees within a tenth or so, and over 425 of the cylinder's the area's median is 0.59 against 0.58
   ulps, worst 29 on both. So **no reader lost a digit**: the base's own median pose fails every
   one of the five old limits. The cylinder's 8 ulps are of the same kind.

   What stays (NOTE): a limit drawn from one pose is a pin, and the next last-place change will
   redden it again. The sphere's 3e-14 is under the worst nearby pose, and cone 26's flux,
   put back to 3e-13, is under the median of nearby poses on both trees (3.6e-13 and 4.3e-13).
2. **The references are right.** All 155 constants (66 cone, 60 sphere, 29 cylinder) equal the
   oracles' output on records dumped from my own build of the frozen head, none differing; against
   the constants of `f2fadaea96`, 69 differ. Independently of the oracle's contour form, I
   integrated `(x − a)·n` over the surface itself for cone faces 1, 3, 4 and 5 placed: area and shape agree to
   16 digits (cone 4: `0.158529015193651901` for `0.1585290151936519`), flux to 2e-13 relative.
3. **The three premises.**
   - `point_value_refuses_a_plane_wider_than_a_point`: can still fail as written for. A width
     along the axis now truly names one direction, and a width across it does not.
   - `a_quarter_turned_seam_…`: can still fail. It picks a seam whose turn rounds and stops loudly
     if none of the five does.
   - `an_edges_plane_is_its_carriers_frame_as_stored`: **weaker.** It was written for a plane
     squared again. On the head squaring again moves none of its 64 frames, which is why it went red, so
     that fault now passes. The new witness is a plain division, which only a
     `normalize` would do. The fault is harmless on these frames, and moves about 1% of others.
   These three were read, not rerun.
4. **Moved bodies**: see M1.

## Claims

| | verdict |
|---|---|
| C1 | **Falsified**, narrowly: `swing` (m3). Every other way in divides or stores an isometry's image (read). |
| C2 | Stands (executed) for what is made or turned: 0 of 3,000,000 moved; one to three divisions, never more; huge, tiny, subnormal right; zero, infinite, NaN whole poison. **Falsified** as worded for what is stored as it stands (m6). No decision reads the comparison (read). |
| C3 | **Falsified** by M1. Stands (executed) for one move, and for drawn chains of 1, 30 and 300 over 19 shapes: equal verdicts at 1e-9 and 1e-6; at 1.37e-12, of 1680, the head has 1565 valid and 1554 cut, the base 1533 and 1523. |
| C4 | `Interval` stands (executed): 200,000 boxes and 2,000 motion products lose no member, none wider than the quotient; bodies alike, widths within 5%. `Sym` **falsified** for a reading (m4), verdicts alike. |
| C5 | Stands (executed): made within 6.3e-16, moved within 8.9e-16, whatever the count of divisions. |
| C6 | Stands (executed): 0 changed of 850,000; turns down to 5e-324 are not taken for exact. A mirror in `x = y` is not exact, and divides. |
| C7 | Stands (executed): 19 shapes by 12 poses, no line direction and no stated frame moves on a second trip. What moves is points, and in 3 poses the axes of a circle that the import builds from a moved vertex, as on the base. Digests: only the two not yet pinned again are known to me, by report. |
| C8 | Stands: revolved bodies validate and cut alike at the three ε (executed); the axis is read as stored (read); the aim door's frame at an enclosure now encloses a rotation, by its row (executed). |
| C9 | Mostly stands: n1, with m5 and m7 against it. The four `Interval` poses that now answer are checked by the row's own hit test (read). |
| C10 | **Falsified** in prose (S1, S2). No name, parameter, error or tag of the factor is left in the crates (executed, by search). The README paragraph is short enough. |

## Deviations from the row

- The plane's rule (`UnitVec2`) is left to a row of its own: reported.
- A direction divides when made and not at the read, the fallback that was agreed on PR 9965
  on condition that Ev is told: reported in the row's "Built". Whether Ev has been told is not
  visible in the tree.
- **SILENT:** the row warns that without the factor a 1 km line's end drifts and could move a
  verdict near the least ε, and asks for the stepping mints first. They landed, and the drift is
  smaller and still there (M1). "Built" does not say so.
- **SILENT:** "Built" says that a move stores its image; at `f64` it does not (m8).

## Planted defects

Over `geom-core`'s and `topo`'s transform, frame and unit rows (1,267), and five rows of
sweep and the STEP import. The two standing reds of m1 are left out.

| plant | red |
|---|---|
| plain quotient for `corrected_unit` | `a_direction_stored_again_keeps_every_bit`, `a_vector_with_no_direction_reads_as_poison`; m1's cone row turns green |
| a moved direction divided at `Sym` | three rows of `sym`; not the row that names it (m5) |
| the same at `Interval` | one row of `sym` |
| `permutes_axes` true for a small turn | `a_direction_stored_again_keeps_every_bit`, `every_mint_stores_a_rotation_within_its_bound`; not `an_exact_move_keeps…`, which holds only exact moves |
| a direction stored undivided | four rows (n1) |
| a moved spline row dropped (a deleted row's defect) | `a_motion_changes_no_parameter` |

## Style

Questions exercised: Q1 to Q6 and Q8; Q7 found nothing. The three that matter most are S1, S3
and S4.

**S1. Doc sentences left from the design that was turned over** (Q4, Q5; sure; a class). They
say that a direction is held as made and becomes unit at its read:
`crates/topo/src/transform.rs:27`; `:1373` and `:1469` (both "red under a read" of a kind that no
longer exists); `crates/step-import/src/entities.rs:1244` and `:3012` ("whatever its length");
`crates/geom-brep/src/sector_shape.rs:98` ("unit at their read");
`crates/topo/src/injective.rs:69087`; `crates/geom-brep/tests/revolved_point_anchor.rs:539` and
`crates/geom-brep/src/pcurve_cache/line_incidence_rows.rs:148` ("its read's enclosure");
`crates/sweep/src/blend/battery.rs:1735`
("kept as the unit it already is"); `crates/geom-core/src/linalg/unit_vec.rs:89` ("cannot be read
unnormalized"). A search for `its read` and `as read` finds more than these.

**S2. Open rows that name doors that are gone** (Q4; sure; a class). `checked`, `held`,
`by_construction` or `about_at_an_enclosure`:
`work/boxfinish/a-plane-unit-has-no-in-plane-lift-to-a-space-unit.md:22`,
`work/boxfinish/rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion.md:21`,
`work/scalar/unitvec3-map-scalar-takes-any-closure-so-a-witness-can-be-scaled-off-unit.md:34`,
`work/scalar/a-frame-squared-from-stated-points-at-a-dual-is-not-its-bases-mint.md:21`,
`work/onehome/sweep-corner-chart-hand-spells-a-levered-decided-mint.md:28`,
`work/onehome/squareframe-holds-its-axes-as-unitvec3.md:15,36`,
`work/onehome/an-enclosure-frame-holds-a-rotation-by-its-mints-and-no-type-states-it.md:30`,
`work/embed/a-poisoned-unit-direction-is-announced-nowhere-between-its-door-and-a-read.md:27`.
Some may be answered by this unit and not only out of date. The unit's own filed row,
`a-direction-in-the-plane-is-multiplied-on-…:20`, says "its one read" of a read that does
nothing.

**S3. Two ways to one unit vector of a frame** (Q1; sure). `swing` stores `w·c + u·s`
undivided at an enclosure or in symbols; `Frame::radial` and `Frame::tangential`
(`crates/geom/src/frame.rs:117`, `:125`) store `u·c + v·s` by a root. They are one operation on
two pairs of axes, and part in what they decide (m4). `axis_unit()` beside `along(frame.axis())`
is the same shape at `f64` (m6).

**S4. The module doc of `unit_vec.rs` is longer than the code that it explains** (Q2; sure). Sixty
lines list by scalar and by door what each stores and why, and the list is already wrong in two
places (m3, m6). The README has the rule and the doc repeats its reasons.

**S5. A row's name and doc promise a cause that it does not test** (Q3; sure). m5, and
`an_edges_plane_is_…` after its restatement: its text argues from "a unit axis divided by its
length", which no code path near it does.

**S6. A guard row draws the wrong function** (Q3; likely). `running.rs`,
`the_direction_charge_holds_a_normalized_directions_rounding` measures `Vec3::normalize`; what
is stored now comes from `corrected_unit`. The number holds by my measurement, not by the row.

**S7. Counts kept as a diary** (Q2; likely; older than this unit). The docs above the two rows of
m1 record eight or more former counts with their causes. This change moves the
count without an entry, which shows the cost.

**S8. Hard wrapping lost in edited comments** (likely; a class). Lines well past their neighbours'
width where a phrase was replaced: the README paragraph,
`unit_vec.rs`'s `turned_toward`, `new` and `walked` docs, `finish.rs`'s "returned typed", and in
`a79d580692` `blend_ball_side_bits.rs` and `sketch_plane.rs`.

**S9. Fixtures that divide before a door that divides** (Q1; unsure). `along((b − a) / (b − a).norm())`
in `crates/topo/src/session_box.rs`, `along((root - start).normalize())` in
`crates/topo/src/boolean/reduce.rs`: left from `checked`, which needed it.

**S10. A deviation in the pinned bits is told as a fact about the code** (Q6; unsure).
`blend_ball_side_bits.rs` in `a79d580692` re-pins `1/√2` one ulp lower, now the
further of its two neighbours, where the old doc said "the `f64` nearest". Right by the
rule, which keeps a stored unit direction; the comment could say that it is a cost.

## Rows worth keeping

Adapted from the probe, and not compiled in this form. It is red on the frozen head and green on
the base, for a 1 km brick:

```rust
/// **One motion repeated keeps a line's end on its vertex**: a motion's matrix
/// is a few roundings off a rotation, the same ones at every use, so a
/// chain of one motion adds up what a drawn chain averages out.
#[test]
fn a_brick_moved_by_one_motion_many_times_keeps_its_ends() {
    let tol = Tol::witness();
    let start = brick::<f64>((-500.0, 500.0), (-1.0, 2.0), (-1.0, 1.0), tol);
    let mut worst = 0.0_f64;
    for k in 0..30 {
        let motion = drawn_rotation(k); // about a drawn axis, by a drawn angle
        let mut body = start.clone();
        for _ in 0..100 {
            body = transform_rigid(&body, &motion).unwrap();
        }
        worst = worst.max(worst_line_end_off_its_vertex(&body)); // as `chain_rows` reads it
    }
    // Read: 1.9e-12 on 699af135, 6.3e-12 on f2fadaea96.
    assert!(worst <= 3e-12, "an end stands {worst:e} m off its vertex");
}
```

For m3, at `Interval`: `RigidMotion::identity().swing(two, zero)` holds no certified vector of a
length other than one. For m4 and m5: the form row of `a_moved_lines_end_…` on
a frame that is the product of two parametric motions.

## What was run, and what was only read

Run, on worktrees of both commits: 3,000,000 made directions, and the tables above at `f64`,
`Interval`, `Dual` and `Sym` (`geom-core` probe); 19 shapes by up to 40 poses by three chain
lengths at three ε, the repeated motions, the finished door, 8 shapes at `Interval`, 6 bodies at
`Sym`; 228 STEP round trips twice; 6 planted defects over 1,267 rows, 4 of them over 5
more; the two red rows on both clean trees; the fuzz row 10 times; 120 million vectors for the worst length;
82 dumps of the lever rows and 17 poses of each through the oracles, 31 for the sphere at home; 4 surface integrals.

Not run: the workspace's whole fast or slow set, and the rows of `a79d580692`. At `Sym` the larger budgets
finished 7 body cases before I stopped them, alike on both trees, and the small budget 24, alike.

Read only: the uses of unit vectors in `curve_pair`, `intersect` and `ssi` for a budget sized to
the quotient; `mapped.rs`'s revolved point; the arc-held poses; n3, n4, n5, m7.

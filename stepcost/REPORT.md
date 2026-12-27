# What a step of each cap costs

A measurement on `scalar/what-a-step-costs`, which never merges. Facts and not a design.

**Can a cap correspond to time?** Not as the caps count today: for 33 of the 78 searches in the table, a step's time varies more than ten times from p10 to p90. Counted instead as interval operations and margins, each at a weight, the questions of each suite tried stay within five times from p10 to p90, and within three where they take 0.1 s or more. An interval operation alone does that in `sweep` and in `geom-brep`'s `tests/all` (6.0 and 6.5), but not in `geom-brep`'s own tests, where 12% of the questions run wholly in `f64`.

**What no counter sees matters as much**: about a third of the demo tour's measured time is the volume's first reading, which is under no cap, and one arm of it charges nothing for up to 2.1 s a face (point 4).

## How it was measured

- **Code**: main at `02e2b622d81`, plus the recorder (`crates/geom-core/src/steplog.rs`).
- **Builds**: `--release`, which has debug-assertions on here, with `-C force-frame-pointers=yes`. Times come from that build. Operation counts come from a second one (`--cfg step_ops`), joined question by question.
- **Machine**: 4 virtual CPUs, Xeon 2.10 GHz, 16 GB, rustc 1.97.1. Timed runs went one at a time on a quiet machine, and `par_map` on one thread.
- **A question** is one search that keeps a counter. "Under no other" means that no other counted question holds it, so that no second is counted twice.

| suite | asked | seconds | how it ended |
|---|---|---|---|
| `sweep` `tests/all`, 33 suites | 380 tests | 934 | 1 failed |
| `geom-brep` lib, slow rows | 537 tests | 1,097 | 1 failed, 1 stopped at 90 s |
| `geom-brep` `tests/all`, slow rows | 300 tests | 1,224 | 2 failed, 1 stopped at 90 s |
| `topo` lib, slow rows | 632 tests | 1,150 | 5 failed, 6 stopped at 60 s |
| the corpus, `editor-core` | 40 tests | 109 | all passed |
| the demo tour, whole | 1 run | 1,003 | passed |
| the twisted loft turned 0.6, 0.05 m, ε 1e-9 | factors 1 and 2 | 1.5 and 337 | refused; built |

## 1. The three searches, on a quiet machine

In `sweep`. The first numbers hold, to about 20% where a question is large enough for the cap to matter.

| search, one step | p10 | p50 | p90 | most | p90/p10 |
|---|---|---|---|---|---|
| fit: a grid point fitted and proved (256 points and more) | 163 µs | 283 µs | 344 µs | 1.31 ms | 2.1 |
| embedding: a pair of face pieces settled (64 pairs and more) | 54 µs | 0.99 ms | 2.41 ms | 9.7 ms | 45 |
| volume: a unit of refining | 77 ns | 505 ns | 1.11 µs | 2.71 µs | 14 |

Interval operations a step explain 96 to 97% of the variance in each. Margins, coefficients, allocations, control points, the scalar and memo hits all explain less (`raw/regress.txt`). `topo`'s own rows hold the dearest pair, 0.144 s (`revolved_notch_bodies`, two plane faces, 3 pairs), against the 0.3 s that the brief quotes. A question that spent all 65,536 pairs took 32 s there (`tongue_rows::at_f64`).

## 2. One unit for all

Time over what the count foretells, for questions of 1 ms and more under no other. Weights are fitted on half of the tests and read on the other half (`holds.py`, `raw/holds.txt`).

| suite | questions | interval operations alone | with margins | with margins, symbolic operations and allocations |
|---|---|---|---|---|
| `sweep` | 10,962 | 6.0 (7.5%, 0.65%) | 2.4 (3.6%, 0.30%) | 1.7 (0.2%, 0.01%) |
| `geom-brep` lib | 10,169 | 80,000 (17.7%, 2.9%) | 4.9 (6.7%, 1.3%) | 2.0 (0.2%, 0.01%) |
| `geom-brep` `tests/all` | 5,136 | 6.5 (8.8%, 2.5%) | 2.2 (2.9%, 0.88%) | 1.9 (1.1%, 0.06%) |

Each cell is p90/p10, then the share of questions, and of time, more than ten times off the median.

- **My ten lines gave 2.3 for `sweep`.** That left out the questions with no interval operation. With them it is 6.0.
- **At 0.1 s and more**, interval operations alone give 1.5, 1.7 and 2.8.
- **An operation takes** 23.7 ns at the median in `sweep`, 22.7 and 29 ns in `geom-brep`.
- **Counting costs** 0.6 to 8.3% on four tests, allocations counted too (`raw/cost.txt`). One count alone was too cheap to resolve (under 1 ns).
- **The weights are not settled**: a margin fits at 24 to 57 ns and a symbolic operation at 89 to 190 ns, by suite, with allocations fitted beside them.

**The caps whose searches run mostly in `f64` or symbolic arithmetic.** "Out" is the share of questions of 0.1 ms and more over ten times off (`raw/*f64-caps.txt`).

| cap, search | interval alone, out | margins and symbolic added |
|---|---|---|
| `GAP_CELLS` `pair_section/gap.rs` | 95% | 0% |
| `PIECE_BUDGET` `curve_pair/beside.rs` (`past_ends`, `keeps_a_side`) | 100% | 0% |
| `PIECE_BUDGET` `curve_pair/walk.rs` | 93% | 0% |
| `PIECE_BUDGET` `curves/on_carrier.rs`, `half_angle.rs` | 75% | 0% |
| `CELL_VISITS` `line_patch` | 72% | 0% |
| `RING_PIECES` `curve_face/composite/walk.rs` | 47% | 0% |
| `WINDOW_PIECES` `curve_pair/pose/window.rs` | 79% | 2% |
| `CELLS` `pair_section/ruling.rs` | 99% | 2 to 10% |
| `MAX_REFINE` `pcurve_cache/projected.rs` | 35% | 9% |
| `CELL_VISITS` `pcurve_cache/spline_incidence.rs` | 61% | 16% |
| rounds and knots of an image, `carrier_image.rs` | 41% | 40%; 0% with allocations |
| knots of a wedge, `topo/edge_wedge.rs` | 42% | 42%; 0% with allocations |
| `section_refine_work` `spline_implicit/cells.rs` | 60% of 25 | 60%, allocations too |

These are `geom-brep`'s figures. In `sweep` alone, `BALL_VISITS`, `PAIR_VISITS`, `pieced_arc.rs` (both walks) and `blend/reach.rs` are mostly `f64` too; all but `reach.rs` (17% out) come within ten once the four counts are added. **So weights do it for nearly every search, and none shown needs a unit of its own.** With all four, what stays out is `section_refine_work` (60% of 25 questions), `CELLS` (up to 20% of 10), `spline_incidence.rs` and `projected.rs` (5%). The image and wedge builds do spline algebra in `f64`, which allocations stand in for; coefficients combined were not tried as the fourth term search by search.

**What it would take.**
- *Interval operations*: a thread-local count in the interval backend (`interval-transcendentals`), as this branch has it. It sees them whatever scalar a question runs at.
- *Margins*: `k_stats` already sees every one. *Symbolic operations*: the node constructor, `sym/scalar.rs`.
- *Plain `f64` arithmetic* cannot be counted there: `+ − × ÷` are std's operators. It needs a wrapping scalar, or a charge where the work is known (a spline evaluated, a curve read). A question at `f64` alone therefore reads by its margins and such charges.
- A thread-local count also has to be carried over `par_map`'s jobs.
- **A hazard, not measured**: the certification memos are thread-local (`geom-brep/src/memo.rs`), and a hit costs nearly nothing. A count taken inside the arithmetic would then depend on what the thread was asked before, so whether a document reaches its cap could too, against `[determinism]`.

## 3. Every cap

`caps.md` has a row for each: what a step is in plain words, its time at p10, p50, p90 and the most, the whole cap at p50 and p90, and the body at each end. Ten of the dearest, and four more that show the range:

| cap | one step | questions | p10 | p50 | p90 | most | p90/p10 | whole cap at p50, p90 |
|---|---|---|---|---|---|---|---|---|
| `max_cell_pairs`, topo `clearance.rs` | one pair of pieces of two faces (or one face with itself) is asked whether they can touch, and is then settled or cut smaller | 3,289 | 61.5 µs | 542 µs | 2.41 ms | 144 ms | 39.3 | 35.5 s, 158 s |
| `EXIT_PIECES`, geom-brep `ssi/one_arc.rs` `face_walk` | one piece of a box's face is asked whether the meeting curve leaves through it | 9,018,974 | 1.51 µs | 7.52 µs | 21.9 µs | 2.24 ms | 14.5 | 30.8 ms, 89.8 ms |
| `REGULARITY_CELLS`, geom-brep `ssi/exhaust.rs` `sweep` | one cell of the space of both surfaces is asked whether it can hold a piece of their meeting that was not found | 9,218 | 256 ns | 12.2 µs | 2.25 ms | 836 ms | 8,770 | 2.45 s, 449 s |
| `KERNEL_QUESTION_WORK`, topo `props.rs` | one weighted sample of a volume integral, refining | 49 | 185 ns | 510 ns | 6.28 µs | 7.78 µs | 33.9 | 12.8 s, 158 s |
| `KERNEL_QUESTION_WORK`, one face, geom-brep `props/quad/trimmed.rs` | the same, one face, from its first round | 962 | 87.2 ns | 207 ns | 313 ns | 2.91 µs | 3.58 | 13.2 s, 20 s |
| `OFFSET_FIT_MAX_SAMPLES`, geom-brep `offset_fit` | one point of the grid through which the offset surface is fitted, with its share of the proof that the fit is good | 219 | 25.9 µs | 300 µs | 1.1 ms | 1.68 ms | 42.6 | 4.91 s, 18.1 s |
| `FACE_PIECES`, geom-brep `ssi/four.rs` | one piece of a box's face is asked whether two walls can meet in it | 8,328 | 26.4 µs | 81.5 µs | 16 ms | 674 ms | 607 | 334 ms, 65.5 s |
| `KERNEL_QUESTION_WORK`, one face, geom-brep `props/quad/run.rs` | the same, one face, from its first round | 120 | 1.01 µs | 4.98 µs | 38.7 µs | 95.2 µs | 38.5 | 318 s, 2,480 s |
| `FEET_BUDGET`, topo `clearance/part_distance.rs` | one piece of an edge is dropped onto the other face's surface, to see on which side of the trim it lands | 347,482 | 22 µs | 76.2 µs | 120 µs | 18.7 ms | 5.44 | 156 ms, 245 ms |
| `SSI_HULL_WORK`, geom-brep `ssi/certify.rs` `subdivide` | one span of a found curve is read again for the curve's largest error | 4,396 | 156 ns | 697 ns | 65.2 µs | 5.54 ms | 419 | 2.86 ms, 267 ms |
| `PIECE_BUDGET`, geom `curves/on_carrier.rs` `point_walk_within` | one piece of a curve is asked how near a point is | 5,223,102 | 57.8 ns | 900 ns | 1.58 µs | 1.33 ms | 27.3 | 3.69 ms, 6.46 ms |
| `CELL_VISITS`, geom-brep `line_patch` | one cell of a spline face is asked whether a line can meet it | 3,248 | 681 ns | 360 µs | 7.93 ms | 29.5 ms | 11,600 | 5.91 s, 130 s |
| `GAP_CELLS`, geom-brep `pair_section/gap.rs` | one arc of a turn is asked whether two surfaces come within the tolerance there | 6,168 | 496 ns | 1.24 µs | 2.27 µs | 440 µs | 4.57 | 20.3 ms, 37.1 ms |
| `NEAR_CUTS`, topo `cell_region.rs` | one cut of the search for how near a cell comes to an edge | 474,134 | 48.6 ns | 88.6 ns | 203 ns | 316 µs | 4.18 | 5.67 µs, 13 µs |

- **The caps' own sizes in time**: from 5.6 µs (`NEAR_CUTS`) to 5 minutes at p50 and 41 minutes at p90 (`KERNEL_QUESTION_WORK` over a rational face).
- **`ssi/exhaust.rs` has the widest step**: 8,800 times from p10 to p90 over all suites, 836 ms at the most. In interval operations its questions of 0.1 ms and more are within 3 times.
- **The twisted loft turned 0.6** is refused in 1.5 s at factor 1 and built in 337 s at factor 2, about half of it under a cap. `FACE_PIECES` (`ssi/four.rs` `face_walk`) takes 118 s in 1,472 questions of at most 27 pieces: a piece takes 9.1, 19 and 32.9 ms, so its whole cap of 262,144 would take 83 minutes.
- **The corpus hardly spends a cap**: 5.6% of its 64 framed seconds run under one or the first reading.
- **The tour**: 57 scenes. The volume takes 69% of its 919 framed seconds, most of that in the spring beside `projectbox` (6 spline faces of 386 and 579 control points) and in `budfillet` (`raw/tour-scenes.txt`). A weighted unit costs from 0.19 to 7.8 µs refining and up to 89 µs in a first reading. The kernel's weights do not even this out.

## 4. Work under no cap

No row was filed. "Finite" means that the code bounds it, though no cap sees it.

| work | where (on main `02e2b622d81`) | seconds | an existing row? |
|---|---|---|---|
| the volume's first reading of every face | `topo/src/props.rs:1894` `at_round_zero_over` | **316 s in the tour**, 47 s in one reading of the spring's body; 27 s in `sweep`; 37 s of the loft turned 0.6 | deliberate, ruled on PR 9813 (closed `work/quad/a-faces-round-zero-is-not-priced-before-it-runs.md`); open: `work/quad/the-kernel-question-constant-is-uncalibrated-over-the-slow-set-and-the-tour.md` |
| in that reading, a polynomial spline face over a whole rectangle, **counted as 0 units** | `geom-brep/src/props/quad/patch.rs:223` and `:269`, `spent: 0` | 61 s over 36 faces of 386 control points in the tour, 2.1 s the dearest | in part: open `work/quad/the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend.md` (its area pass; not the exact rule itself) |
| each face read once more at the end | `topo/src/props.rs:2546` `rederive`, `:2571` `rederive_faces` | 6.5 s in `sweep`, 8.0 s in the tour | none found; finite |
| a found curve's first hull | `geom-brep/src/ssi/certify.rs:1331` `subdivide` | 84 s in 99,473 questions that charged nothing | none open; closed `work/encl/certify-and-refine-loops-spell-one-stop-rule-two-ways.md` designed the budget |
| the same shape: an image's first build | `geom-brep/src/carrier_image.rs`, `topo/src/edge_wedge.rs` | 16.8 s and 7.5 s | none found; finite |
| the closed-form checks of a body's structure | `topo/src/validate.rs:8351` `structural_via` | 74 s in `sweep`, 38 s in the tour, 36 s of the loft, 38 s (59%) of the corpus | none found; finite |
| the ladder of tube radii | `geom-brep/src/ssi/certify.rs:4267` `climb_tube` | 13 s in `sweep`, 121 s in `geom-brep`, 38 s of the loft | none found; bounded by the ladder's floor |
| a wall's speeds, read over every cell again each time it is wrapped | `geom-brep/src/ssi/enclose.rs:2199` `chart_speeds`, from `ssi.rs:2225` `mint` | 22% of 117 stack samples of the loft | none found; finite, repeated |

`structural_via` was sampled in one test only (55 samples): half was `tied_vertex.rs:115` `leaving` into `extent.rs:922` `extent_sup`, a fixed 16 pieces.

## What failed, and what was not measured

- **Nine tests failed; none was compared with a run of main without the recorder.** Eight are named in tracker rows on main: `topo`'s five each in a `main-red` row, `geom-brep`'s two `review_r1_rational_probes` in `work/lathe/main-red-two-rational-probes-…`, `sweep`'s in `work/shell/a-twisted-lofts-cap-…`. The ninth, `curve_face::pose_rows::a_graze_of_a_far_centred_conic_is_read_wrong_nowhere` (seed 1), I found only in rows about it from November; it reads wrong at every distance it asks. Worth a look.
- **Eight tests were stopped** at their limit. What they had asked till then is in the tables, but not the question that was open.
- **Left out**: `topo`'s `tests/all` (265 slow rows; never built), and the corpus's `die_composed_tour` (22 GB) and `cut_cylinder`.
- **Not framed, so in no table**: `RETRY_FORMS`, `GRID_CAP`, `TOUCH_WORK`, `MOST_SPAN_PIECES`, and most bounds of depth alone. `MOST_CELLS` is framed, and nothing that ran asked it.
- **Point 2's unit was not tried on the corpus, the tour or `topo`**: no counting build of them was run. So it is not known whether it evens out the spring's 89 µs a unit.
- No format, lint or gate was run: this is a scratch branch.

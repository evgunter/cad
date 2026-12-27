# What a step of each cap costs

A measurement on `scalar/what-a-step-costs`, which never merges. Facts and not a design.

**Can a cap correspond to time?** Not as the caps count today: a step's time
varies more than ten times from body to body for about half of them. Counted instead as
interval operations and margins, each at a weight, every search measured holds within
ten times from p10 to p90, and to 1.5 to 2.8 times where it takes 0.1 s or more. An
interval operation alone does that in `sweep` and in `geom-brep`'s `tests/all`, but not in
`geom-brep`'s own tests, where 12% of the questions run wholly in `f64`.

## How it was measured

- **Code**: main at `02e2b622d81`, plus the recorder (`crates/geom-core/src/steplog.rs`).
- **Builds**: `--release`, which has debug-assertions on here, with
  `-C force-frame-pointers=yes`. Times come from that build. Operation counts come
  from a second one (`--cfg step_ops`), joined question by question.
- **Machine**: 4 virtual CPUs, Xeon 2.10 GHz, 16 GB, rustc 1.97.1. Timed runs went one
  at a time on a quiet machine, and `par_map` on one thread.
- **A question** is one search that keeps a counter. "Under no other" means that no other
  counted question holds it, so that no second is counted twice.

@@SUITES@@

## 1. The three searches, on a quiet machine

The first numbers hold, to about 20% where a question is large enough for the cap to matter.

| search, one step | p10 | p50 | p90 | most | p90/p10 |
|---|---|---|---|---|---|
| fit: a grid point fitted and proved (256 and more) | 163 µs | 283 µs | 344 µs | 1.31 ms | 2.1 |
| embedding: a pair of face pieces settled (64 and more) | 54 µs | 0.99 ms | 2.41 ms | 9.7 ms | 45 |
| volume: a unit of refining | 77 ns | 505 ns | 1.11 µs | 2.71 µs | 14 |

Interval operations a step explain 96 to 97% of the variance in each. Margins, coefficients,
allocations, control points, the scalar and memo hits all explain less (`raw/regress.txt`).

## 2. One unit for all

Time over what the count foretells, for questions of 1 ms and more under no other. Weights are
fitted on half of the tests and read on the other half (`holds.py`, `raw/holds.txt`).

| suite | questions | interval operations alone | with margins | with margins, symbolic operations and allocations |
|---|---|---|---|---|
| `sweep` | 10,962 | 6.0 (7.5%, 0.65%) | 2.4 (3.6%, 0.30%) | 1.7 (0.2%, 0.01%) |
| `geom-brep` lib | 10,169 | 80,000 (17.7%, 2.9%) | 4.9 (6.7%, 1.3%) | 2.0 (0.2%, 0.01%) |
| `geom-brep` `tests/all` | 5,136 | 6.5 (8.8%, 2.5%) | 2.2 (2.9%, 0.88%) | 1.9 (1.1%, 0.06%) |

Each cell is p90/p10, then the share of questions, and of time, more than ten times off the median.

- **My ten lines gave 2.3 for `sweep`.** That left out the questions with no interval
  operation. With them it is 6.0.
- **At 0.1 s and more**, interval operations alone give 1.5, 1.7 and 2.8.
- **An operation takes** 23.7 ns at the median in `sweep`, 22.7 and 29 ns in `geom-brep`.
- **Counting costs** 0.6 to 8.3% on four tests, allocations counted too (`raw/cost.txt`). One
  count alone was too cheap to resolve (under 1 ns).
- **The weights are not settled**: a margin fits at 24 to 57 ns and a symbolic operation at 89 to
  190 ns, by suite, with allocations fitted beside them.

**The caps whose searches run mostly in `f64` or symbolic arithmetic.** "Out" is the share of
questions of 0.1 ms and more over ten times off (`raw/*f64-caps.txt`).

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

These are `geom-brep`'s figures. In `sweep` alone, `BALL_VISITS`, `PAIR_VISITS`,
`pieced_arc.rs` (both walks) and `blend/reach.rs` are mostly `f64` too; all but `reach.rs`
(17% out) come within ten once the four counts are added. **So weights do it, and only `section_refine_work`
(25 questions) and `reach.rs` stay out.** The image and wedge builds do spline algebra in `f64`, which
allocations stand in for: coefficients combined, or `f64` operations, were not tried as a fourth term
search by search.

**What it would take.**
- *Interval operations*: a thread-local count in the interval backend
  (`interval-transcendentals`), as this branch has it. It sees them whatever scalar a question runs at.
- *Margins*: `k_stats` already sees every one. *Symbolic operations*: the node constructor, `sym/scalar.rs`.
- *Plain `f64` arithmetic* cannot be counted there: `+ − × ÷` are std's operators. It
  needs a wrapping scalar, or a charge where the work is known (a spline evaluated, a curve read).
  A question at `f64` alone therefore reads by its margins and such charges.
- A thread-local count also has to be carried over `par_map`'s jobs.
- **A hazard, not measured**: the certification memos are thread-local (`geom-brep/src/memo.rs`), and
  a hit costs nearly nothing. A count taken inside the arithmetic would then depend on what
  the thread was asked before, so whether a document reaches its cap could too, against `[determinism]`.

## 3. Every cap

`caps.md` has a row for each: what a step is in plain words, its time at p10, p50, p90 and the most, the
whole cap at p50 and p90, and the body at each end. The dearest twelve by time and four that show the range:

@@CAPS@@

- **The caps' own sizes in time**: from 5.6 µs (`NEAR_CUTS`) to 5 minutes at p50 and 41 minutes at p90
  (`KERNEL_QUESTION_WORK` over a rational face).
- **`ssi/exhaust.rs` has the widest step**: 7,000 times from p10 to p90 over all suites, 836 ms at
  the most. In interval operations its questions are within 2 times.
- **The twisted loft turned 0.6** is refused in 1.5 s at factor 1 and built in 337 s at factor 2, 62% of
  that under a counter. `FACE_PIECES` (`ssi/four.rs` `face_walk`) takes 118 s in 1,472 questions of at most
  27 pieces: a piece takes 9.1, 19 and 32.9 ms, so its whole cap of 262,144 would take 83 minutes.
@@DEMOS@@

## 4. Work under no cap

No row was filed. "Finite" means that the code bounds it, though no cap sees it.

| work | where (on main `02e2b622d81`) | seconds | an existing row? |
|---|---|---|---|
| the volume's first reading of every face | `topo/src/props.rs:1894` `at_round_zero_over` | 27 s in `sweep`; 37 s of the loft turned 0.6, over 13.35 M units | deliberate, ruled on PR 9813 (closed `work/quad/a-faces-round-zero-is-not-priced-before-it-runs.md`); open: `work/quad/the-kernel-question-constant-is-uncalibrated-over-the-slow-set-and-the-tour.md` |
| each face read once more at the end | `topo/src/props.rs:2546` `rederive`, `:2571` `rederive_faces` | 6.5 s in `sweep`, 0.8 s in the corpus | none found; finite |
| a found curve's first hull | `geom-brep/src/ssi/certify.rs:1331` `subdivide` | 60.5 s in 40,408 questions that charged nothing | none open; closed `work/encl/certify-and-refine-loops-spell-one-stop-rule-two-ways.md` designed the budget |
| the same shape: an image's first build | `geom-brep/src/carrier_image.rs`, `topo/src/edge_wedge.rs` | 13.8 s and 2.7 s | none found; finite |
| the closed-form checks of a body's structure | `topo/src/validate.rs:8351` `structural_via` | 74 s in `sweep`; 38 s, 59% of the framed time, in the corpus | none found; finite |
| the ladder of tube radii | `geom-brep/src/ssi/certify.rs:4267` `climb_tube` | 13 s in `sweep`, 121 s in `geom-brep`, 38 s of the loft | none found; bounded by the ladder's floor |
| a wall's speeds, read over every cell again each time it is wrapped | `geom-brep/src/ssi/enclose.rs:2199` `chart_speeds`, from `ssi.rs:2225` `mint` | 22% of 117 stack samples of the loft | none found; finite, repeated |

`structural_via` was sampled in one test only (55 samples): half was
`tied_vertex.rs:115` `leaving` into `extent.rs:922` `extent_sup`, a fixed 16 pieces.

## What failed, and what was not measured

@@FAILED@@
- **Not framed, so in no table**: `RETRY_FORMS`, `GRID_CAP`, `TOUCH_WORK`, `MOST_SPAN_PIECES`, and most
  bounds of depth alone. `MOST_PAIRS`, `MOST_CELLS`, `WITNESS_CELL_CAP` and `FLOOR_READS` are framed, and no
  test that ran reached them.
- **Points 2's unit was not tried on the corpus, the tour or `topo`**: no counting build of them was run.
- No format, lint or gate was run: this is a scratch branch.

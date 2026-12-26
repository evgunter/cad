# What a step of each cap costs: the first piece

Scratch, never merged. The brief is the SCALAR program's
`what-a-step-of-each-cap-costs.md`. This branch holds the instrumentation,
the records of three searches (the offset surface's fit, the embedding walk,
the volume's quadrature) and what is left of the brief.

## How it was measured

- **Code**: main at `02e2b622d81` plus this branch at `3cb6c1bf645` (the
  commit of the binary that ran). `crates/geom-core/src/steplog.rs` is the
  recorder. A *question* (`Q`) is a search that keeps a counter, a *door*
  (`D`) a stage with none; each record has the steps spent, how it ended, the
  time, the part of that inside other questions, and leaf counts (margins
  decided, spline calls, coefficients combined, symbolic operations, memo
  hits). The recorder's own time is taken out (2.7 s of 846 s).
- **Build**: `cargo test --release -p sweep --test all`, which in this
  repository has `debug-assertions` on, with `-C force-frame-pointers=yes`.
  `crates/sweep/tests/all.rs` is cut down to 33 suites so that it compiles in
  a quarter of an hour. `par_map` runs its items in turn on one thread.
- **Machine**: 4 virtual CPUs, Xeon at 2.10 GHz, 16 GB, rustc 1.97.1.
  **Every timing was taken beside a test run of `topo`** (load about 5 on 4
  CPUs), so the figures are preliminary. A row timed twice under that load
  agreed to 1% (9.94 s and 10.02 s), but a quiet run may be faster throughout.
- **Bodies**: 382 tests of `sweep`, one process each, ε 1e-9. 380 passed; one
  is a row that main ignores as red; `stepcost_rows::a_twisted_wall_is_fitted`
  was stopped at 60 s and left no record. Many tests ask one body in many
  poses, so a percentile is over questions, not over shapes.

```
stepcost/run.py <log dir> <binary> $PWD/crates/sweep 60 < names   # one test a process
stepcost/piece1.py <log dir>     # the three searches
stepcost/spread.py <log dir>     # those that spent enough to matter, and other counts
stepcost/read.py <log dir> [name pattern]   # any question by name
```

The scripts read `*.tsv`: unpack `raw/suites.tsv.gz` into a directory first.
It holds the records of the three searches alone, so the nested table and the
table by pair can be had only from a new run; `raw/piece1.txt` and
`raw/spread.txt` hold them as printed from the full log.

## What was found

Times for one step. The first line of each search is every question; the
second leaves out those too small for a cap to matter.

| search, a step | questions | p10 | p50 | p90 | most | p90/p10 | most/p10 | whole cap at p50, p90 |
|---|---|---|---|---|---|---|---|---|
| fit: one sample of a grid fitted | 101 | 21 µs | 28 µs | 256 µs | 1.26 ms | 12 | 61 | 0.45 s, 4.2 s |
| … 256 samples and more | 18 | 143 µs | 241 µs | 301 µs | 1.26 ms | 2.1 | 9 | 3.9 s, 4.9 s |
| embedding: one pair of face pieces settled | 2,345 | 63 µs | 0.74 ms | 2.4 ms | 41.5 ms | 38 | 660 | 49 s, 158 s |
| … 64 pairs and more | 1,259 | 53 µs | 0.88 ms | 2.2 ms | 7.6 ms | 42 | 144 | 58 s, 145 s |
| …… all faces planar | 237 | 35 µs | 53 µs | 93 µs | 1.05 ms | 2.6 | 30 | 3.5 s, 6.1 s |
| …… some curved, none a spline | 945 | 0.33 ms | 1.14 ms | 2.3 ms | 6.3 ms | 6.9 | 19 | 75 s, 150 s |
| …… some a spline | 77 | 0.36 ms | 1.65 ms | 3.7 ms | 7.6 ms | 10 | 21 | 108 s, 242 s |
| volume: one unit of refining (charged) | 28 | 82 ns | 485 ns | 1.0 µs | 2.8 µs | 12 | 35 | 31 s, 65 s |
| volume: one unit of the first reading (not charged) | 2,004 | 0.64 µs | 0.77 µs | 10 µs | 59 µs | 16 | 91 | not under the cap |
| … 100,000 units and more | 66 | 124 ns | 233 ns | 324 ns | 1.06 µs | 2.6 | 9 | not under the cap |

- **The fit.** Interpolating is 0.3% of the time; the rest is the
  certificate, which reads *cells* while the cap counts samples. A cell costs
  289 to 624 µs from p10 to p90 (2.2 times), 4.5 ms at most. The dear body is
  the vase's wall (`encl_curved_loft_shell::shelling_the_vase_…`, 1.26 ms a
  sample, stopped at its cap after 5,034 samples and 6.4 s).
- **The embedding walk.** The cap does not see the asks made about a pair of
  faces before the walk (32% of the time, four fifths of that in searches
  with counters of their own: `by_feet` 15% of all, the boundary's near run
  7%). Inside the walk the searches with counters are 5%; the other 95% is a
  pair's own work, under no counter, and it holds nearly all of the spread
  (31 times from p10 to p90 without them, 32 with). One pair takes 0.65 µs at
  p10, 44 µs at p50, 0.69 ms at p90 and 101 ms at most
  (`a_lofted_kiss_cut_across_…`). Dearest by body, 64 pairs and more:
  `an_arc_spine_past_a_full_turn_reads_violated`, 7.6 ms; cheapest: ten
  planar faces in `a_body_that_does_not_pass_…`, 31 µs. A question that
  reached all 65,536 pairs took 2.2 s (`the_carvetail_fold_…`, 34 µs a pair).
- **The volume.** Of 44 s, 5.5 s was charged to the cap: the first reading
  (32.5 s) and the interval reading of each face again at the end (5.9 s,
  `topo/src/props.rs` `rederive`) are under none. A unit by face spans 1.2 ns
  (a quarter cylinder of `a_small_cross_drilled_rod_…`: too fast for
  every unit charged to have been evaluated; why was not looked into) to 4.3 µs
  (`a_round_loft_cut_at_its_walls_knot_…`) among faces of 10,000 units and
  more. The fitted walls of the twisted loft (1,274 control points) are at
  1.1 to 1.4 µs, 12 s for one shell's volumes.
- **Other counts, as a pointer and not a result.** Over the coefficients
  that the spline primitives combine, the three searches lie together: 83 to
  167 ns in the fit, 120 to 228 ns in the embedding walk of bodies with a
  spline (79 questions), 139 to 405 ns in the volume (p10 to p90, medians 130,
  180, 250 ns; the volume's most is 12 µs). Over margins decided, the
  embedding walk of any body is 2.2 to 11.8 µs (5.5 times, 205 µs at most).
- **By the way**, the twisted loft (0.3 turned, 0.05 m, factor 1) was shelled
  once with every stage framed: 98 s, of which `ssi/four.rs:452` 35 s,
  `climb_tube`'s own work 13 s, the volume 12 s, `shell_open_at`'s own work
  11 s, `ssi/certify.rs:1339` 9 s, the four fits 4 s (`raw/first-three.tsv.gz`,
  the `S` lines: name, scalar, questions, ticks, ticks in children, steps).

The reading of about 0.3 s a pair that the brief quotes was not met. It came
from `topo`'s own rows, which were not run.

## What is left of the brief

1. The same three on a quiet machine, and the fit of the twisted wall over
   angle, distance and tolerance (`stepcost_rows::a_twisted_wall_is_fitted`,
   to be split up: it needs more than 60 s, and a killed process loses its log).
2. `topo`'s and `geom-brep`'s slow rows, the corpus, the demos.
3. The other caps. The hooks are in and compile: every `bisect` caller and
   every `Counter` names itself by file and line, and the loops with a counter
   of their own are framed (`grep -rn 'steplog::q(' crates`). Not framed:
   `RETRY_FORMS`, `GRID_CAP`, `TOUCH_WORK`, `MOST_SPAN_PIECES`, and bounds of
   depth alone. Their times are in no table yet.
4. The twisted loft turned 0.6 at factors 1 and 2
   (`STEP_THETA=0.6 STEP_D=0.05 STEP_FACTOR=2`, `stepcost_rows::a_twisted_loft_is_shelled`).
5. What the spread is made of, by regression, and one unit for all, with what
   counting it costs. Interval operations and allocations are counted under
   `--cfg step_ops`, which has not been built yet.

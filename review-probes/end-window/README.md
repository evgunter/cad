# Review probes: PR 9249, a refused end's window holds the root it refuses

Frozen head `e84f3d66954`, base `af8135f306b` (the merge-base with main;
the trees differ by the PR's seven files only).

**This branch is the head plus review instrumentation, not a merge
candidate.** `walk.rs` and `region.rs` carry `REVIEW` blocks: a
thread-local of each `Meeting::End`'s run, site counters, and site
mutants read from `REVIEW_MUTANT` at run time (which
`scripts/gates/no-ambient-env.sh` and four source-scan rows of topo
rightly refuse). The rows worth keeping are named below; lift them
without the instrumentation.

## Rows

- `geom-brep` `curve_face::composite::review_end_window_rows`:
  - `review_pin_a_refused_ends_window_holds_its_root_at_three_more_sites`
    asserts. Green at the head; red under `REVIEW_MUTANT=a`
    (`past_the_end`, `ROOT_ON` in the gap), `b` (`past_the_end`,
    tangency) and `f` (`settle`, an end's `ROOT_ON` in the gap), none of
    which the PR's two rows reach. Its `walk` helper needs
    `take_end_runs` dropped to stand without the instrumentation.
  - `review_census`, `review_knot_census`, `review_secant_census`: 110
    carriers (plane, cylinder, sphere, torus; sines 1 to 1e-5; degrees 2,
    3, 5; curved rational; a knot at the end and beside it; far from the
    origin; a dip with two roots), from float steps and bands either
    side of the exact root, start and stop, at ε 1e-9, 1e-12 and 2e-13,
    at `f64`, `Interval` and `Dual64`. They print; `census-head.txt`,
    `knot-census-head.txt` and `secant-census-head.txt` are their tallies
    at the head.
  - `review_cross_dump`, `review_reader_dump`, `review_departure_dump`:
    one line per span, for a differential of base against head.
  - `review_sites_the_prs_row_reaches`, `review_run_lengths`.
- `topo` `splitting::classify::review_end_window_rows::review_red_a_recorded_stop_a_float_step_from_its_shallow_crossing_is_the_stops`:
  **green at the base, red at the head**, at ε 1e-9.
- `topo` `sphere_region::sphere_region_spline_rows::review_region_legs_past_a_spline_arcs_end_in_the_gap`
  prints; `region-legs.txt` is its output, identical at the base, at the
  head and at the head with the `landings` gate removed
  (`REVIEW_MUTANT=g`).

## Site mutants (`REVIEW_MUTANT=<letter>`, each the pre-PR point window at one site)

| | site | the PR's two rows | pinned by |
|---|---|---|---|
| a | `past_the_end`, `ROOT_ON` in the gap | green | `review_pin_…` |
| b | `past_the_end`, tangency | green | `review_pin_…` |
| c | `past_the_end`, reach in the gap | **red** (both) | the PR's rows |
| d | `near_end`, steep `BRACKET_SIDE`, `ROOT_ON` in the gap | green | nothing; no fixture of mine reaches it |
| e | `settle`, an end at a crease | green | nothing; unreached |
| f | `settle`, an end's `ROOT_ON` in the gap | green | `review_pin_…` |
| h | `near_end`, the interval arm's `End` window | green | nothing; reached 5,734 times, no window misses |
| g | `region::landings`, the gate removed | green | nothing; all 253 `region` rows of topo green |

`reader-moved-base-to-head.txt`: the 2,086 refusals (of 35,859 spans)
that a reader holding the end's record read as that end's meeting at
the base and reads as a typed refusal at the head.

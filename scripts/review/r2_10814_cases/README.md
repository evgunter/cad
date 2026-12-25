# Review probes for PR 10814 (reviewer R2)

Frozen head `25974fe15`, main `95e9e9737`, ε 1e-9 unless said.

**The runner** is `census::arc_interiors::review_10814_r2_probe` (every reader
of the census, and `touch_arc::about` for `K` lines) and
`boolean::review_10814_r2_door` (the overlap door). It does nothing without
`R2_CASES`:

```
R2_CASES=cases.txt R2_OUT=out.txt R2_DOOR_OUT=door.txt CARGO_INCREMENTAL=0 \
  cargo nextest run -p topo --no-capture \
  -E 'test(/review_10814_r2_(runs_the_cases|asks_the_overlap_door)/)'
```

`R2_BOX=<half width>` adds `about` over an `Interval` box of every number of a
`K` line.

**The survey**: `../r2_10814_survey.py gen <seed> <count> cases.txt truth.json`
(seeds 21 to 24, 2500 each, were the run reported), then `cmp truth.json
out.txt`. `moves.py truth.json out-head.txt out-main.txt` tabulates what
moved. On main the runner needs `cones_meet` without `Angles` and `meets_at`
with `ProbeAt`.

**The cases here**:

- `abut.txt` (`abut.py`): two faces that abut along edges inside one touch's
  arc. `review_10814_r2_rows::faces_that_abut_within_a_touchs_arc_share_nothing`
  is one of them as a row, red at the head.
- `far_near_miss.txt` (`far_near_miss.py`): a corner at a shallow crossing of a
  circle and an ellipse, which is unread where the two carriers pass 3ε or 6ε
  from each other a third of a turn away.
- `horn.txt`, `horn.truth.json` (`horn.py`): a horn whose bounds cross twice
  within the band (`horn2x_*`), and one at a touch.
- `touch_then_cross.py`, `interval_ends.py`: generators only.

**The mutants**: `../r2_10814_mutants.patch` plants 22, each switched on by
`R2_MUTANT=<n>`. Apply it, build once, run the touched rows under each.

## Second round (head `029e32609`)

What is above is the first round's, and its mutants patch is gone: the code
that it changed is. The runner's `K` lines now print `beside` for the four
ways the two edges can run, and with `R2_BOX` say whether a member of the box
denies what the box said.

**The mutants** are in the kernel's sources at this branch's commit `02cc420bc` (the
probes on `029e32609`; the merge of `9e9046a68` after it took them out), 38 of them, each
inert without `R2_MUTANT=<n>` (`ray_order::r2m`, `half_angle::r2m`): 1 to 11
in `ray_order.rs`, 12 to 26 in `touch_arc.rs`, 27 and 28 in
`curve_pair/whole.rs`, 29 in `validate.rs`, 30 to 32 in `half_angle.rs`, 33 in
`curve_pair/pose.rs`, 34 to 38 in `census.rs` (`Leaving::of`). Build once and
run the rows under each.

**New probes**:

- `crates/topo/src/review_10814_r2_order.rs`: `ray_order::Pairs` against the
  true order of rays whose readings are what `Leaving::of` would give, over
  random clusters. Three of the four rows are red: an order is answered that
  the true one denies. `R2_ORDER_SPREAD` is how far apart the rays of a
  cluster may point, in degrees.
- `census::arc_interiors::review_10814_r2_rows::a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing`:
  the same in the kernel, red. `sixty.txt` (`sixty.py`) is its family.
- `crates/geom-brep/src/curve_pair/review_10814_r2_meet.rs`: `meet` of an arc
  with a conic that passes it in the band off the arc asked
  (`R2_MEET_OUT`, `R2_MEET_N`, `R2_MEET_SEED`, `R2_EPS`). Run it with and
  without `R2_MUTANT=30` to see what only the new pass answers.
- `short_edges.py <seed> <count> <cases> <truth>`, and its modes `osc` and
  `tiny`: edges that stop inside a touch's arc, osculating pairs, and edges a
  few ε long. `second_look.py` asks again about each reading that `cmp` counts
  wrong, on circles that stop short of what is no part of the corner.
- `boxes.py`: `K` lines for `R2_BOX`.

**At `9e9046a68`** (this branch's tip is the probes on it): the four rows of
`review_10814_r2_order` and `a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing`
are red at ε 1e-9, 1e-6 and 1.37e-12, and
`faces_that_abut_within_a_touchs_arc_share_nothing` is green.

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

# EMBEDCHART curve-ulp-past-v: measure (MEASUREMENT ONLY, never merges)

Tree: `origin/main` + `embedchart/torus-wedge-measure`'s harness, then
the fix `embedchart/curve-ulp-past-v` merged. Stamps: `graph_of:graph_run`
split into `graph_run:past-v` and `graph_run:advance`. `TMP_ULP` prints
each run's zeros in `graph_of`'s fold, each past-V overshoot, and each
curve read alone through a corner in `graph_read` (columns, own cell,
V's reading). Profile: dev, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, the
`sweep` `all` binary, `--exact --nocapture --test-threads=1`.

## Tie bar (10 asks, about 14 s)

Before: 7 Embedded, 3 Refused; all three exit at `graph_run:past-v`
(budget d40, Departure, plane Of against torus Of). The plane curve's
own parameters run 2 ulps past V (`1.743204948279481` against
`1.7432049482794805`), with no whole turn (`Params::nearest` picks
k = 0 on every zero).

After: 7 Embedded, 3 Refused. One ask (faces 3v1/6v3) leaves past-V
for `graph_of:unsigned`. Two (1v9/3v1, 7v3/8v3) stay at past-V. Their
cell is `u = (-0.2770000000000007, -0.2748359375000007)`. V's reading
is `(-0.277, -0.2769999999999996)`, and the cell's end is the plane
face's own chart box, 7e-16 past it.

## Fat corner bar (265 asks, about 8 min)

Before and after identical, 185 Embedded and 80 Refused, every exit
the same. The 24 `graph_of:graph_run` stamps are all
`graph_run:advance`, and 0 are `graph_run:past-v`.

## Tour walk (release)

Main `3a5617670` against the fix: 82 of 85 hold on both, every `WALK`
line identical.

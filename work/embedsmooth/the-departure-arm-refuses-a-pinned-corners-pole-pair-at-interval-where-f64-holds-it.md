---
id: the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it
kind: issue
title: the departure arm refuses a pinned corner's two-face pair at its pole at Interval, where f64 holds it, since PR 8893
status: open
opened: 2026-12-17
priority: P2
cost: M
---


Filed by GREEN (lane B, branch `green/sweep-pins-1217`), which pinned the
red row this leaves.

## Measured

`sweep::all a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`
(`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs:203`;
the check is `refuses_at_its_side`, `:162`, whose `CollapsedChart` arm is `:171`), on main `5e043ae29` by hosted `probe.yml`
(slow set), at ε default (run 49999290986), 1e-6 (49999287567) and
1e-12 (49999283007), the same at each:

```
a pinned corner, turned about a generic axis: a wall against itself at its collapsed side refuses CollapsedChart, never crosses: Refused(Uncertified { a: FaceKey(3v1), b: FaceKey(6v1), shared: Vertex(VertexKey(1v1)), arm: Departure })
```

The pose "as built" still ends `CollapsedChart`; the turned pose is the
first that does not, and the row stops there, so the last three poses
are not read. The `f64` sibling passes at all three ε.

## Which merge

**PR 8893** (`embedsmooth/spline-pole`), bisected by PICKUP on hosted
probes (green at `c9785445b4`, run 49616011102; red at the merge
`be5b39f569`, run 49616024741). PR 8893 makes the departure arm read a
spline net's collapsed side as the chart's collapsed side
(`crates/topo/src/injective.rs:5214`, the spline arm of `singular_ends`, :5156), so the
pinned corner's two-face pair at the pole is now presented and asked,
and at `Interval` it refuses before the walk reaches the wall's
self-pair. The bisect and the reading are on GREEN's row
`main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart`.

## The question

Whether the departure arm should hold that pair at `Interval` as it
does at `f64` (a defect of the spline arm), or `Interval` failing to
hold it at a point where the chart's derivative vanishes is the honest
limit of the wider lane (then the row is re-stated to expect it, by
name, at the poses where it occurs).

## Reproduce

`cargo nextest run -p sweep --test all --run-ignored all -E 'test(=a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval)'`,
or `gh workflow run probe.yml --ref <branch> -f package=sweep -f slow=true -f filter='test(/a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval/)'`.
The row is pinned red at every ε (`test_utils::pinned_red::row`) on
that refusal, so it goes red the day the arm holds the pair or stops
another way; take the pin out in the PR that settles this.

## Note (2026-12-20, EMBED, `embed/collapsed-side-certificate`)

The wall's self-pair at its collapsed side now certifies (the blow-up
`S − x = t·D`, `injective::certify_self` and `monotone_at_collapse`), so
the row was re-stated to expect `Embedded` in every pose and renamed
`a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval`; it
stays pinned red on this refusal, which is now the only stop. Measured with
the self-pair and the side's monotone pairs certified: at `Interval` the
pinned corner is `Embedded` as built and a hundred units out, and refuses
this payload turned, on non-dyadic coordinates and mirrored. Since PR 9654's
fix pass each pose is its own assertion: the two embedded poses in
`a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`, the
three refusing ones pinned red by name in
`a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval`.

For whoever takes this, **unmeasured**: the blow-up's plane may also part the pair (3, 6). No run
read a plane on that pair.
- Measured: each wall's fan of headings at `V` is 20.15° wide. That is a probe of `S_u` along each
  wall's collapsed side on the f64 pinned corner as built and turned.
- Computed by hand, not run: the two fans are about 90° apart, on either side of a plane through
  `V` square to the turn's axis `(1, −1, 0)`.
- `parted_at_collapse` reads one face's two cells; a two-face pair would need the departure to read
  it.

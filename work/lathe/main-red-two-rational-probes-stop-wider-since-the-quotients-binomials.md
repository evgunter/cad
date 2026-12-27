---
id: main-red-two-rational-probes-stop-wider-since-the-quotients-binomials
kind: issue
title: main-red: two of review_r1_rational_probes' stopping widths read far wider than their pins since PR 10431
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-27
pr: 11847
---


Two slow-set rows of `crates/geom-brep/tests/review_r1_rational_probes.rs`
fail on main at the default ε, on the pin of the width that the volume's
reading stops at:

| row | pin | main at PR 10431's first parent (`9d3b11fe4a`) | at its merge (`35a9bf7487`) | on newer main |
|---|---|---|---|---|
| `probe_extreme_weight_hypar` (`:672`) | 2.470e-6 | green | 6.338e-5 | 6.104e-5 |
| `probe_extreme_weight_square` (`:647`) | 1.589e5 | green | 2.494e21 | 2.494e21 |

So PR 10431 moved them. Both widths went **wider**, by 25 times and by
sixteen decades. The enclosures still hold the truth: no answer is known to
be wrong. The hypar is a patch of degree one with corner weights from 0.1
to 10, and a face like it now stops short of a width that it reached
before.

Why the enclosure widened has not been looked at. Both patches are
bilinear, so no row of binomials past 56 is met, and that PR says such rows
read the same points as before: whatever moved them is something else in
its diff. PR 10836 and PR 10837 have merged since and did not mend it.

The rows ask for a deliberate re-measure where a width moves. A re-pin at
the new widths would accept the loss, so the cause comes first.

Replay: `cargo test -p geom-brep --test all probe_extreme_weight -- --include-ignored`.
Found by SECTARMS while running geom-brep's slow set.

Still red on main `39e90ddc6f2` (2026-12-26): 6.104e-5 and 2.494e21, the figures of the last column.

## Closed: the divisor moved, not the enclosure

The pinned number is a length: the flux enclosure's width over three times
the area. PR 10431 changed which area `mean_boundary_displacement` divides by,
from the middle of the enclosure to its lower end
(`work/quad/a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area.md`).
Both patches have a very wide area enclosure, so they alone moved. The two
enclosures that each row prints at its stop, divided each way:

| row | width of flux | area | over 3 × the middle | over 3 × the lower end |
|---|---|---|---|---|
| hypar | 4.3557e-5 | [0.23785, 11.525] | 2.4686e-6 (the old pin, to 1e-3) | 6.1042e-5 |
| square | 2.9802e16 | [3.9837e-6, 1.25e11] | 1.58945e5 (the old pin) | 2.49367e21 |

The old figures were not bounds. The true length is the flux's width over
three times the true area. The square's area is 1, which makes it 9.9e15 where
the old pin said 1.6e5. So the rows are pinned at the new widths. What the
flux enclosure does is the same as before to the pin's own 1e-3.

---
id: main-red-two-rational-probes-stop-wider-since-the-quotients-binomials
kind: issue
title: main-red: two of review_r1_rational_probes' stopping widths read far wider than their pins since PR 10431
status: closed
closed: 2026-12-26
branch: quad/area-refines
opened: 2026-12-25
priority: P1
cost: E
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

## Closed (2026-12-26, `quad/area-refines`)

**The cause is the meter, and not an enclosure.** PR 10431 divides the flux's
width by three times the *least* area, where it was the middle of the area.
Both probes compare that quotient, and both faces have an area whose first
reading is far wider than itself, so the quotient grew while neither enclosure
did.

The pins are read again under that meter, `HYPAR_FLOOR` 4.549e-5 m and
`SQUARE_FLOOR` 2.209e21 m, and say what they measure. They are a whole-face
call's, which refines the flux alone. A walk refines the area as well: the
square's, which is 1, reads to 0.02 within a tenth of a question's budget
(`a_steep_walls_area_narrows_as_it_is_refined`, `props/quad/rational.rs`).

---
id: main-red-two-touch-rows-pin-widths-that-answer-otherwise-off-the-default-eps
kind: issue
title: main-red: two rows on a torus touching a cone pin box widths that answer otherwise at ε 1e-6 and 1.37e-12
status: closed
opened: 2026-12-25
closed: 2026-12-29
---

Two rows of `crates/geom-brep/src/contact.rs` pass at ε = 1e-9 and fail at the two other tolerances the kernel is run at, on
main at `a1af15a715a`:

| row | ε | box width | the row expects | it reads |
|---|---|---|---|---|
| `contact::tests::a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` (`:6226`) | 1e-6 | 1e-4 | true | false |
| the same | 1.37e-12 | 1e-5 | false | true |
| `contact::tests::a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box` (`:6272`) | 1e-6 | 1e-4 | undecided | touching |
| the same | 1.37e-12 | 1e-5 | touching | undecided, the margin in `[0, 3.7e-10]` |

Inferred from the values and not looked into: each row names the widths at which an enclosure stops settling a touch, and
those widths move with the band, so the fixture is written for 1e-9 and the reader is not at fault.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep --no-fail-fast -E 'test(a_fillets_touch_on_a_cone) | test(a_touch_that_is_no_identity)'`.

2026-12-29, PR 11649: closed as a duplicate of `two-wide-touch-rows-are-red-away-from-the-default-tolerance`, which has the table above.

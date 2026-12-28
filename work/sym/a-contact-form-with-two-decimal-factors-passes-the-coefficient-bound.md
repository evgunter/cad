---
id: a-contact-form-with-two-decimal-factors-passes-the-coefficient-bound
kind: issue
title: A contact numerator with a second decimal literal in its lengths passes the 256-bit coefficient bound, and its touch is left undecided over a wide box
status: open
priority: P3
cost: M
opened: 2026-12-24
---

Found by `embedsmooth/wide-touch`. A sibling of `coefficient-ring-width-is-not-monotone-in-reach`, with a user's shape behind it.

The contact reader proves a touch over a wide box by one identity, the dihedral's sine's numerator (`AlongFaces::sine_numerator`, `crates/geom-brep/src/contact.rs`). For a torus on a cone it is of the fifth degree in the part's lengths. A decimal literal carries 53 bits, and a fifth power of one 265, past `COEFF_BITS` (256, `crates/geom-core/src/sym/rational.rs`). The walk freezes and the touch is left undecided.

**Measured**, on `a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` with its tube radius multiplied by a literal:

- by `10 · 0.125`: proved over ±1e-4 and ±1e-2;
- by `10 · 0.1`: undecided over ±1e-4;
- by `10 · 0.1` with the bound at 512 bits: proved, 4.4 s for the test against 4.0 s.

It refuses and does not certify wrongly, so this is reach and not soundness. Closes when such a touch is proved, or the bound's cost is measured and kept.

**An arc rim of two walls cut otherwise is left undecided too** (2026-12-25, PR 10925). In `a_touch_along_an_arc_is_proved_over_a_wide_box` (`crates/geom-brep/src/contact/tests/arc_rim_rows.rs`) a cone above an arc and the same cone below it touch, their lean `0.3 ± 0.01`, the lower one's written by another formula that is equal at every member. With each wall one sub-arc the touch is proved. With the lower one on two sub-arcs it is undecided. With one formula for both leans, one sub-arc against two reads the touch up to `± 0.2`. The cause was not traced. Two candidates: the finer copy's control points are rounded, so its sine is no exact identity, and then no bound on the coefficients helps; or the products of those literals pass `COEFF_BITS`, as above.

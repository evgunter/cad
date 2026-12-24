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

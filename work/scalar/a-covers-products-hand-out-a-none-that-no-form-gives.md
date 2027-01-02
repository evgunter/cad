---
id: a-covers-products-hand-out-a-none-that-no-form-gives
kind: issue
title: A cover's Bernstein products hand out a None that no form gives
status: open
opened: 2027-01-02
---

`Bern::times` (`crates/geom-brep/src/contact.rs`) gives a product at every
degree, and `None` for a form of no coefficients alone, which nothing makes:
`Bern::hull` and `Bern::degree` already take a first coefficient. So `bvec_times`,
`bvec_dot`, `bvec_cross`, `Homogeneous::of` and `over`, `Parallel::along`,
`PosedRow::of`, the closures in `gradient_piece` and `net_pieces`, and
`Sides::bounds` each carry an `Option` for it, and their callers an arm that
refuses as unread and is never reached.

**To do:** `times` returns the form, and those arms go. It touches some forty
sites of `contact.rs`, where PRs 12340, 12385 and 12342 are open, so it waits for
them.

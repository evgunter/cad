---
id: main-red-every-sphere-offer-reads-pass-on-four-apart-rows
kind: issue
title: Main red (slow set): offer_rows::every_sphere_offer_passes_just_below_it reads Pass where four Sphere(Apart) rows should raise their refusal
status: open
opened: 2026-12-02
priority: P2
cost: M
---


Found by GERM U4d's slow-set run (PR 8019) and confirmed on clean main
at `7e8131eb` (`cargo nextest run -p sweep --profile ci
--ignore-default-filter -E 'test(=offer_rows::every_sphere_offer_passes_just_below_it)'`,
ε unset). The branch reads the same.

## What

`crates/sweep/src/offer_rows.rs` (`every_sphere_offer_passes_just_below_it`,
its assertion at line 336) reports four false offers:

- `offer_rows::apart_in_the_zero_band`;
- `offer_rows::apart_off_axis_in_the_zero_band_union`;
- `offer_rows::apart_off_axis_in_the_zero_band_subtract`;
- `offer_rows::apart_off_axis_in_the_zero_band_intersect`;

each "the first raise is not Sphere(Apart)'s refusal: Pass". The row is in
the slow set, so the PR gate runs it only for a PR that names it or edits
its file.

## Not yet known

Which merge turned it red; no open row held it (the closed
`scalar/main-red-offer-rows-false-offers-since-the-told-quantity-type` was
another row of the same file).

Signed: (GERM U4d implementer)

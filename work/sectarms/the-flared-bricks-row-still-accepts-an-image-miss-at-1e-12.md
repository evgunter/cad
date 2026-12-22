---
id: the-flared-bricks-row-still-accepts-an-image-miss-at-1e-12
kind: issue
title: The flared brick row still accepts the retired image miss at 1e-12, so its pass there proves nothing
status: open
opened: 2026-12-22
priority: P3
cost: E
---

Filed by the `sectarms/tracker-after-7537` lane, closing
`a-planes-carried-arc-across-a-flared-spline-wall-misses-its-own-image-at-rest`.

`stops_past_the_join`
(`crates/sweep/tests/a_partner_across_a_lofted_wall_is_joined_on_its_section_value.rs:42`)
accepts, at `ε = 1e-12`, a chord certificate refused `PlaneNurbs(Limb {
limb: ImageMiss, .. })` or escalated at `PlaneNurbsHullValue`. The arm was
written while the at-rest image missed its foot path there. Since PR 7537
the image is the one image function, and that PR's body reports the
flared brick stopping past the join at 1e-12 in a local run. With the arm
in place, `a_brick_across_a_lofted_wall_is_joined_on_its_carried_arcs`
stays green at 1e-12 if the image starts missing again.

## Done when

The arm and its doc sentence are gone and every row that reads
`stops_past_the_join` passes at 1e-12, or a row that still needs the arm is
named beside it with what refuses.

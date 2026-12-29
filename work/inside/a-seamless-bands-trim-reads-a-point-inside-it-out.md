---
id: a-seamless-bands-trim-reads-a-point-inside-it-out
kind: issue
title: A seamless band's trim placement reads a point inside the band Out
status: open
opened: 2026-11-21
priority: P2
cost: M
---



Filed by the SECTCONE U1 lane (PR 7354), from a CI run of `topo`'s section-certificate rows. The finding is suspected: it rests on the guard's verdict and was not reproduced locally.

## What

PR 7354's first push gave plane × cylinder's tilted-ellipse component a witness point: `curve.eval(0)` on the closed ellipse, which lies on the wall. On that push, both of these went from `Err(Undecided)` to W3's `Out` on the band (CI run 44988689441, job `test (kernel)`):

- `section_cert_rows::w2_refuses_a_seamless_band_and_clears_a_banded_wall`: `[Ok([Out(F)]), Ok([Out(F)])]`;
- `w2_asks_the_partner_operands_face_for_a_g_claim`: `[Ok([Out(G)]), Ok([Out(G)])]`.

The face is `seamless_band(-1.0, 1.0)`: the unit wall about `z` over `z ∈ [−1, 1]`, closed on itself with no meridian edge. The partner is `tilted_slab()`, which cuts the wall in ellipses whose points satisfy `z ∈ [−0.1, 0.3]`. Every point of either ellipse is therefore inside the band. Yet `ops::place_witness` → `contain::placement_on_carrier` placed the witness `Out` of it.

A W3 that reads `Out` for a point inside the face clears a loop that may lie inside both faces. That is the interior loop the guard exists to refuse.

If the reading is real, the class is wider than plane × cylinder. W3 would clear an interior loop on every witnessed section loop on a seamless band, cylinder × sphere's ruling-sweep witnesses included: a soundness class of the interior-loop guard.

## Mitigation in PR 7354

The plane × cylinder loops name no witness, as the guard's hand classifier never did. They clear by W2 on a wall that describes and otherwise refuse, so these rows hold their old verdicts. A circle on a sphere keeps its witness.

## Done when

The trim placement of a point inside a seamless band reads `In`, or refuses. A row pins it: the witness above, placed on `seamless_band(-1.0, 1.0)`.

## Read 2026-12-26 (nothing run)

- Is the `Out` a reader's fault? Likely the fixture's. `seamless_band`
  (`crates/topo/src/boolean/section_cert_rows.rs`) winds both rims the same
  way round. `full_rim` states each circle about `+z`, and `mef` leaves
  `he_plus` (carrier-forward) in the OLD loop (`crates/topo/src/euler.rs`,
  "`he_plus`: ... in the OLD loop"), at the lone site and at
  `he1 == he2` alike. Both old loops are the band's.
- `ruled_region` puts the face along `N × τ`. With `N` outward and both rims
  counter-clockwise that is `+z` at each: above the bottom rim, which is the
  band, and also above the top rim, which is outside it. So a path that
  reaches the top rim first would read a point of the band `Out`, and one
  that reaches the bottom rim first `In`.
- `test_support_fixtures::seamless_drum` builds the same shape of wall with
  its rims wound opposite ways, and says so in its doc.
- `test_support_fixtures::seamless_band_on_cone` has the same `mef` steps, and
  its `cone_rim` states each circle about `-normal`, so its two rims run
  opposite ways. `full_rim` takes the same `normal` and uses it for the plane
  alone, not the circle.
- Next step: place the row's witness on `seamless_drum`'s wall. `In` there
  would make this row a mis-wound fixture and not a soundness class.

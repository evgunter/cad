---
id: a-window-on-a-span-with-no-least-speed-is-dropped
kind: issue
title: geom-brep: a curve meeting a surface reads as missing it: a window on a span whose least speed is not positive is dropped
status: review
opened: 2026-12-24
priority: P1
cost: M
pr: 10377
branch: sectarms/a-spline-end-on-a-plane-is-met
---

Found by the reviewer of PR 10300, on a clamped cubic lying in a plane;
the same on main `ab74f757f`.

## What goes wrong

On a span with no positive least speed, `curve_face::cross` drops every
window that its walk could not settle, with any meeting inside it, and
answers `Ok(Isolated)`. It was found on a curve whose two ends lie
exactly on the plane and leave it tangentially, when an end weight is
light. The clamped cubic on knots
`0,0,0,0,0.4,1,1,1,1` with `z = [0, 0, 0.3, 0, 0]`, at zeros 1e-6, 1e-9
and 1e-12:

| weights | least speed | answer on main |
|---|---|---|
| all 1 | 1.52 | refused, a window at each end |
| `[0.01, 1, 1, 1, 0.01]` | 1.15 | refused, a window at each end |
| `[1e-4, 1, 1, 1, 1e-4]` | -46316 | no meeting |
| `[1e-6, 1, 1, 1, 1e-6]` | -5.7e6 | no meeting |
| `[1e-6, 1, 1, 1, 1]` | negative | no meeting |
| `[1e-6, 1e6, 1, 1e-6, 1e6]` | -5.7e12 | no meeting |

The composite walk does record a window at each end. They are lost after
it: `escalation_reach` (`crates/geom-brep/src/curve_face.rs`) widened a
window by `Kε` over `NurbsCurve3::speed_lower_bound`, and `on_span`
metered its gap to the span by the same speed. That bound is read off
the control net and is documented as possibly zero, negative or poison.
Negative, it turns every gap's sign, so every window on the span reads
as standing past it.

## What it reaches

- Every surface kind, since the reading comes after each kind's own
  walk; end and inner contacts; every caller of `cross`.
- Not only light weights: a closed cubic is certified by its loop's
  least speed and read on its clamped view, whose own net can have none.
  4 of 5108 random views, weights all one, had a positive loop bound and
  a negative view bound. So a certified edge can reach it, and a finished
  body's was not seen to (below).
- A clamped spline edge cannot, once certified: check 2 (`certify.rs`,
  `CertifyRead::NurbsSpanMeter`) wants its bound decided positive.
- Exact conic arcs of 30 to 179 degrees have positive bounds, and so
  does the net above at an end weight of 1e-3.
- **It is not rare**: PR 10377's reviewer finds no positive bound on
  about 5% of random rational curves with weights 0.1 to 10 and uneven
  knots.
- **Any meeting in an unsettled window is lost, plain transversal
  crossings included**, and not only a touch or an end. The reviewer's
  run at the three zeros against main's kernel: 8,130 of 13,455 readings
  wrong on spans with no positive bound, about 170 of the poses being
  plain crossings.

## The middle's speed as a metre

A second fault of the same kind, found by PR 10377's review: a reader
metred its span's gaps by the speed at the middle parameter, which reads
a gap as none where the curve is slow there. At zero speed every window
is dropped, and in `boolean/overlap.rs` (`sort_params`) every cut of an
edge reads as one. That needs no cusp: a certified edge may be slow at
its middle.

- `overlap` then answers `Ok(false)`, with no refusal, for two faces that
  meet in a corner 0.05 wide bounded by slow edges
  (`holdings_rows::a_corner_bounded_by_slow_edges_is_an_overlap`). Its
  callers (`holdings.rs`, `nary.rs` `lift`) take that as "holds no part
  of that member face" and leave the face out of the record.
- **No union was made to finish with such a record.** Driven at the
  three zeros, a union whose spline edge lies in another body's face
  plane is refused, typed, at the pair's judgement
  (`SplineCrossingUnsettled`, `Tangency`), at ordinary speed as at slow.
  If that refusal is ever lifted, this reading is what stands behind it.
- `line_runs.rs` had the same metre, and its callers hand it lines only.

## Whether a boolean finishes wrong by it

Driven on `main` at `2f52809662`, ε 1e-6: a unit cylinder's top rim restated as a closed cubic with one slow stretch, against a box, by union, cut and common, beside the same rim as its exact circle.

| the rim | what `main` does |
|---|---|
| the edge's own view has no least speed (loop 2.0e-5, view -1.9e-5) | the edge certifies; **the body does not finish**: tier 3's chart-image check meters the same view and escalates (`ParamSpan`) |
| the view has one, and the tool's side face splits the rim in the slow stretch, so that a piece's view has none | every one of 60 poses refuses, typed, two loops at 30 each: at the split's insertion on one, at the crossing itself on the other |

P1 and not P0: no boolean was made to finish wrong by it. The second row
is what was driven and no proof: both refusals are other gates' and
neither reads the dropped window.

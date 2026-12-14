---
id: a-root-joined-to-an-end-past-the-escalation-refuses-in-the-curve-pair-reader
kind: issue
title: A root joined to a span end by an in-band run, past the band's escalation from it, refuses in curve_pair::meet where the end rule gives it to the end
status: closed
opened: 2026-11-30
closed: 2026-12-06
pr: 8579
---


Found by the `one-end-rule-for-every-lane` lane (2026-11-30), measuring the end rule (C5's curve × face clause, `crates/geom-brep/README.md`; `geom_brep::curve_pair::Span::place_root`) at every reader on one input.

## What

Two lines, ε = 1e-9 (band `(ε, 10ε)`): the span of the `x` axis from the origin, and a line crossing it `s` zero bands along at a slope that leaves the span's start `0.5ε` off it. The run from the start to the crossing is on the other line throughout.

| crossing | `curve_pair::meet` | `curve_face::cross` (same span against a plane) |
|---|---|---|
| `5ε` along | one meeting, `End(Start)` | one meeting, `End(Start)` |
| `50ε` along | refuses, `curve_pair_meet_stretch` | one meeting, `End(Start)` |
| `5ε`, `50ε` past the start | one meeting, `End(Start)` | one meeting, `End(Start)` |

`meet` reads each span's ends against the other span first (`closed`, `walk::meet`), and a candidate nearer a found meeting than the band's escalation is not read again (`ringed`), so within `10ε` it already gives the root to the end. Past that the crossing is read as a second meeting, `stretches` reads the point between the two on the other span, and the pair escalates: "whether they are two crossings or one run is undecided". Under the end rule it is decided: the run is on the other span throughout, so the crossing is the end's meeting.

It refuses, so nothing is wrong today. It is the one input on which the curve-pair reader and the curve × face reader still answer differently.

## Where

- `geom_brep::curve_pair::stretches` (`crates/geom-brep/src/curve_pair.rs`): the escalation.
- `geom_brep::curve_pair::PlaceRead::of`: a polished parameter's place, read by `Span::place_param`, which has no object to join a run on. `Span::place_root` takes the certificate.
- `geom_brep::curve_pair::on_surface`'s `place` (the co-surface arm): a crossing's point placed on the edge's span by `Span::place_param`, the same reading with no object. A gap chord refuses there (`MeetRefusal::Place`); the same certificate would serve it.
- The row that pins it: `curve_pair::end_rule_rows::a_joined_root_past_the_escalation_refuses_on_its_stretch`.

## What a fix needs

A certificate that a run of one span is everywhere decided on the other span. The curve × face lane's (`curve_face::carrier_distance::run_within`) reads a signed distance with a bounded second derivative; a point's distance from a curve has none at the curve, so only its 1-Lipschitz bound holds there, which costs about one piece per zero band of run. And a candidate the rule gives an end that already holds a meeting must be read as that meeting, not as a second one at the same end.

## Closed

`curve_face::carrier_distance::run_on_curve` certifies a run on a line or circle. The distance to the curve is split into two smooth distances, from a plane holding the curve and the run and from the curve's extrusion square to it, each read by `run_within` on the band narrowed by √2. So no piece per zero band is spent.

`curve_pair::meet` reads an inside meeting that a certified run joins to an end already holding a meeting as that end's (`joined_to_ends`). The pinning row turned around as `end_rule_rows::a_joined_root_past_the_escalation_is_the_ends`. An ellipse or a spline is not certified and refuses as before.

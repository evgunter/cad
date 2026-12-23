---
id: a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap
kind: issue
title: A steep ellipse's twelve-band finger (k = 60) builds at its closed form but tier 3' escalates at curve_carrier_gap
status: closed
opened: 2026-12-10
priority: P3
cost: M
refs: [8886]
closed: 2026-12-23
pr: 9830
branch: restfront/loop-crossing
---



Found driving PR 8886 (`an-ellipse-arcs-span-is-levered-by-its-global-speed-floor`)
green. With the merge's pcurve span check and the tier-3′ census's
length floor both reading an ellipse arc at its own speed, the steep
ellipse's band-apart pose builds every op at its closed form at both
`k` (`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`).

## What

At `k = 60` (the finger `12ε` wide, ε = 1e-9) every op, both operand
orders, passes `validate_closed`, the geometric certificate and the
operand check, and measures its closed form to the last printed digit,
but `validate_pseudomanifold` returns one
`CensusEscalated { Indeterminate { predicate: "curve_carrier_gap", margin: 6.0008e-9 } }`
(band 1e-9 / 1e-8; a probe on PR 8886's branch, run 48519298379). The
gap is decided in `geom::curves::on_carrier` (`crates/geom/src/curves/on_carrier.rs:197`
and `:250`), on a section edge's point against a carrier it is not on;
`6ε` is half the finger's width, so the census is likely asking whether
the finger's `12ε` arc lies on one of the notch walls' planes.

`k = 10` (the finger `24ε`) passes tier 3′: every op is `SOUND`.

## Done when

Read which pair the census asks about and why its gap meters at half
the finger, then either decide it (the arc's true distance from a wall
it does not lie on is about `12ε` along the flank) or name the door's
limit. The row's `k = 60` arm then reads `SOUND` or a named refusal.

## Closed

The pair is two arcs of the ellipse itself, either side of the finger's
notch: one curve, `12ε` apart. `geom_brep::curve_pair` read them as one
curve and asked a point halfway between one arc's end and the other's,
which lies in the notch `6ε` from both. A foot past the span is now held to
the span (`Span::witness_params`), so no such point is asked and the two
read apart by their ends
(`one_curve_rows::two_spans_of_one_curve_meet_only_where_their_ends_do`).
Every op at `k = 60` reads `SOUND`, and the sweep row asserts it. Tier 3's
self-meeting arm asks the same pair of the finger's face.

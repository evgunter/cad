---
id: a-boundary-slope-that-holds-zero-reads-as-a-decided-graze
kind: issue
title: ssi boundary: a root's slope enclosure that holds zero, and a strip's gradient bound that does not certify, read as a decided-Zero graze or tangency
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero, section-pinched-mixes-decided-tangencies-with-undecided-ones]
---


Found by the `ssiedge/tube-zero-lower-bound` lane (PR 8922) in its
sweep for the shape that PR fixes in limb 3. The shape: an enclosure
that holds zero, or a bound that did not certify, is turned into a
measured `0.0`. A band verdict then decides that `0` as `Zero`, a
definite refusal, where it should be undecided.

## Sites

- `crates/geom-brep/src/ssi/section.rs:791`. A boundary root's
  `slope` is `0.0` when its `h′` hull `dh` is certified but holds zero
  (`rising` is `None`). `decide_crossing` (`section.rs:835`) reads it
  through `Margin::levered` and `band_verdict`, as a decided `Zero`, and
  refuses `SsiError::BoundaryGraze` with that verdict. A hull that holds
  zero has not proved that the crossing grazes.
- `crates/geom-brep/src/ssi/boundary.rs:411`, `sine` for the implicit
  partner. When `gradient_sup` over the strip's box is not finite and
  positive, it returns `0.0`. `side_region` (`boundary.rs:726`) then
  decides that as `Zero` and refuses `SsiError::BoundaryTangent`. A
  gradient bound that did not certify measured nothing.

## What closing it takes

Carry the undecided reading through as the limb 3 fix does. The
straddling slope decides its enclosure's two ends and escalates
(`BandVerdict::Undecided`, via `geom_core::k_stats::straddle`) unless
both ends lie in the zero band. An uncertified `sine` escalates or
refuses as unmeasured. It is never a margin of zero.
`section-pinched-mixes-decided-tangencies-with-undecided-ones` then
sees these as undecided tangencies, which is that row's other half.
Measure which rows pin a `BoundaryGraze` or `BoundaryTangent` verdict
`Zero` today, and re-pin them.

## Sibling: a zero-free slope decided on its near end alone

Found in PR 8922's review (finding M2). `crates/geom-brep/src/ssi/section.rs:784`:
where `dh` is zero-free, `slope = div_down(zero_free_lower_bound(dh), den)`
is the slope enclosure's lower end only, and `decide_crossing`
(`section.rs:835`) decides that one end. A near end inside the zero
band whose far end reaches past it is then a decided-`Zero`
`BoundaryGraze`, where limb 3's rule (`ssi/certify.rs`
`tube_transversality`) would escalate: the whole enclosure inside the
zero band is a decided graze; anything else that does not clear is
undecided. Closing it carries the slope's upper end (`sup|h′|` over the
denominator's certified lower bound) and decides the enclosure by
that rule.

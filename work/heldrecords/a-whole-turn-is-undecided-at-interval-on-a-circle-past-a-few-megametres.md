---
id: a-whole-turn-is-undecided-at-interval-on-a-circle-past-a-few-megametres
kind: issue
title: A span of exactly a whole turn reads undecided at Interval on a circle of radius 3e6 or more, where f64 reads it whole, so the whole-turn read parts by lane
status: open
opened: 2026-12-16
priority: P3
cost: E
---


Filed by `heldrecords/mirrored-cross` (PR 9336, final pass), from its delta
review's NOTE A.

## What

`curve_pair::Span::place_root` asks whether a closed span is a whole turn
by the turn rule (`Span::whole_turn` → `geom_core::period::Period::whole_turn`).
It reads the headroom `P − extent` at the carrier's turn-defect rate,
against the band. That reading is lane-alike only while the period's own
rounding at the rate stays under the band's zero: roughly while
`ulp(τ)·r < ζ`, where `ulp(τ) ≈ 8.9e-16`.

**The pose** (the delta review's `probe_delta_whole_turn_by_radius_and_gap`,
branch `heldrecords/review-mirrored-cross-delta1-7c41e2`):
- a circle of radius `r ≥ 3e6` at the witness band (`ζ = 1e-9`), over
  exactly `(0, τ)`;
- a root `2.3ζ/r` from the seam with its side undecided, so the whole
  turn is asked.

At `f64` the headroom is a point, reads Zero, and the span is whole. At
`Interval` the period is an enclosure an ulp wide, so the headroom at the
rate spans more than the band's zero. The rule is then undecided, and
`place_root` escalates on `curve_pair_span_whole_turn`. The two lanes part
in answer.

**Also noted here (style Q1 of the same review):** a circle's turn-defect
rate is its radius both ways, so `Period::whole_turn`'s `Bounded` read logs
`curve_pair_span_whole_turn:Zero` twice per read, once at the inf and once
at the sup. Logging one record per margin needs the rule to see that the
two rates are one, which is a change in `geom-core`'s turn rule, not here.
`certify` avoids it by matching the circle's kind, which the cover gate
counts against `span.rs`.

## Owed

A whole-turn read that both lanes decide alike at any model scale. One
example is reading the turn as the span's minted fact where the mint
states it; another is a band that grows with the period's rounding at the
rate. Pin it at `r = 1e7`.

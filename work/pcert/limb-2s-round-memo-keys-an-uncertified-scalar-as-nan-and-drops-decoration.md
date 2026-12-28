---
id: limb-2s-round-memo-keys-an-uncertified-scalar-as-nan-and-drops-decoration
kind: issue
title: Limb 2's memos key a certified scalar without its decoration, and two crate::memo users keep key spellings of their own
status: open
opened: 2026-10-31
priority: P3
cost: E
---


Found in the review of PR 6062 (SECT `sect-seamslow`, 2026-10-31), whose
span-hull memo (`pcurve_cache::span_memo`) had the same shape and was
fixed there.

## Measured

`pcurve_cache::limb2_memo::Key::of` renders the carrier and the surface
through `map_scalar` at each scalar's certified bracket ends, NaN where
the scalar does not certify, beside `T::WITNESS`. Two things a round can
read are not in it:

- **An uncertified scalar's value.** Every uncertified scalar keys as
  NaN, while the round reads the carrier's knots and weights on their
  `f64` value channel (`carrier_net::framed_carrier_net` builds the net
  over them), so two carriers differing only in an uncertified knot or
  weight share a key.
- **A certified scalar's decoration.** `Com`, `Dac` and `Def` key alike,
  while certification arithmetic can take a different path on a
  decoration (`spline::blossom`'s `step`, through `same_enclosure`), so a
  hit need not be bit-identical to a miss, which `memo.rs`'s module docs
  promise.

`span_memo` closes both by keying what its body reads: it crosses its
net through `Interval::from_certified` before the memo (every scalar
then `Def` or `Trv`, so the bracket's presence is the decoration), and
keys the knots' and weights' value channel as `f64` bits. The two memos
now key by different rules: a `String` render with the witness kind, and
a `Vec<u64>` without it, which `span_memo`'s docs argue it does not need.

## What closing it takes

Key limb 2's rounds by what the round reads: cross the carrier's
scalars, or key the decoration and the value channel, and then one
keying rule for every `crate::memo` user, with the witness kind where
the memoized body computes in the scalar.

## 2026-12-23: the ends are keyed, the decoration is not

The sections above describe a key that is gone: there is no `String`
render and no `map_scalar`. `limb2_memo`, `limb2_quick` and `span_memo`
now write one spelling, `crate::memo::Words`, and a carrier or a surface
is keyed by every number its own walk visits
(`geom_core::scalar_map::numbers`), a frame's stored third axis among
them (`limb2_memo::operands`).

- **Closed: an uncertified scalar's value.** `Words::scalars` writes one
  as a NaN and then its raw ends. The gap was wider than the knots and
  weights above: a window's end reached it too, so a window ending at an
  uncertified `2.9` was served the rounds of one ending at an uncertified
  `0.5`. Row:
  `limb2_memo_rows::two_uncertified_scalars_share_no_round`, a window and
  a weight.
- **Open: a certified scalar's decoration.** `Com`, `Dac` and `Def` still
  key alike in limb 2's two memos (`span_memo` crosses its net first, as
  above). `Words::scalars`' docs say so and point here.
- **Open: one keying rule for every `crate::memo` user.** The three memos
  above share `Words`; `offset_meters::chart_key` and
  `carrier_net::basis_key` keep spellings of their own.

## Clean-up (2026-12-24)

Retitled to the two open points of the 2026-12-23 section.

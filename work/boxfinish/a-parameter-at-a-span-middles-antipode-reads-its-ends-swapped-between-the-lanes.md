---
id: a-parameter-at-a-span-middles-antipode-reads-its-ends-swapped-between-the-lanes
kind: issue
title: Span::place_param at the antipode of the span's middle logs the two ends' sides swapped between a box and its f64 witness, so the leaf reads as a flip
status: closed
opened: 2026-12-23
priority: P1
cost: E
pr: 10213
closed: 2026-12-23
---

Found by the second review of PR 10022, following a record that parts on arcs
of one rim. **Measured** on a scratch merge of PR 10022 (`b14736f0f0`) with
PR 9931 (`54144e5636`), which cures `Span::read` and not this reader.

## What is wrong

`crates/geom-brep/src/curve_pair/span.rs` `Span::place_param_read` names its
parameter about the span's middle (`Span::branch`, `Period::near`). At the
middle's antipode, the halfway point of the gap that an arc leaves, both copies
are half a turn off. At `f64` rounding picks one. An enclosure straddles the
mark, and always takes the upper.

The place is `Past` on either copy, and both ends' sides are logged. On the
lower copy the start reads `Negative` and the stop `Positive`; on the upper
they are swapped. So `curve_pair_span_end_side` reads `Negative` at the
witness and `Positive` over the box, and `resolve::compare` calls it a turned
choice. The drive reads that as `FlipCrossing`, and halving the box does not
help: it is so at a point box.

Over 400 arcs of a circle, a point box against its `f64` witness: 54 turned,
346 alike, and the place `Past` in every one.

`Span::read` had the same defect. On main, two arcs of one rim meet it in
`curve_pair::meet`, since the middle of an arc is the antipode of the middle of
the rest of its rim. PR 9931 records `Span::read` as one question, so its sides
are off the record. `place_param` asks none.

## What is not known

**No body was driven to it.** Its callers outside tests, by `grep`:
`curve_pair.rs` `PlaceRead`, `curve_pair/on_surface.rs` `place`,
`topo` `census/point.rs`, `boolean/face_reading.rs`, `split.rs` and
`shell.rs`. `on_surface` is the likeliest: a line through an arc's middle and
its circle's centre crosses the carrier at the antipode too.

## Owed

The place recorded once as the answer, as PR 9931 does for `Span::place`, or
the parameter named so that no copy is a rounding's, as `Span::place_root` does
(`Span::on_turn`; `work/heldrecords/a-curve-face-cross-on-cut-cylinder-reads-its-ends-mirrored-between-the-lanes.md`
is the same tie in that reader, closed).

**P1, because** the drive then refuses a leaf over which nothing turned, on
ordinary arcs, once a caller that logs meets it.

**Closes when** `place_param` at an arc's antipode leaves one record at `f64`
and over a box (`a_parameter_at_the_middles_antipode`, `review/open-ring-2`,
`crates/editor-core/tests/arcs_of_one_rim_record.rs`).

## The cure (2026-12-23)

`place_param` names its parameter on the turn from the start
(`Span::on_turn`), as `place_root` does. In the gap a closed span leaves, the
stop's side alone reads past, in every lane, and its margin is the distance to
the nearer end (`Period::span_margins`). The one tie left is at the start,
where the start's chord is read first. The row is `geom-brep`'s
`a_parameter_in_a_closed_spans_gap_is_past_one_end_in_every_lane`: with the old
naming it fails on the two sides swapped.

`Span::branch` stays for what is decided inside a span. Its reader
`Span::witness_params` had the same tie, until PR 10372
(`work/boxfinish/witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane.md`).

**`topo`'s `ring_path` had the same fault.** Its in-span reading put a sign for
each end on the record, on a parameter named about the span's middle. It is
one reading now, the lesser distance (`Period::inside_by`), the same number on
both copies. The naming on the turn from the start would not have done there:
no chord is read first, so its tie at the start would have shown.

In place of the row this names as its closing condition
(`a_parameter_at_the_middles_antipode`, a probe that is never merged), the
`geom-brep` row holds more: the two lanes' logs are equal, entry for entry, at
the antipode and at four other places in the gap, on a circle, an ellipse and a
spiric, and over a box.

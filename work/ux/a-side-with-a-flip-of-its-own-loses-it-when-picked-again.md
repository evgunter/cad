---
id: a-side-with-a-flip-of-its-own-loses-it-when-picked-again
kind: issue
title: a pivot, axis or plane mate's side written with a flip of its own loses it when picked again, and the copy turns over
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

*From reading the code, and not run.* A plane, axis or pivot mate holds its
sense on the mate, but a bundle may still write one of its sides as a
`Flip`. The placement editor opens such a mate by the mate's sense alone:
`Base::of` in `crates/viewer/src/placement.rs` takes a flip off a side, and
counts the flips inside it, only for a kind whose sense is a flip on a
side (a flag or a frame). So a seat picked again on that side is written
without the flip, at the same sense, and the copy turns over.

A pivot keeps how its sides' flat faces look at each other
(`MateRow::flip`). That may not help here, since a side read through a
flip may give no face to compare.

The editor never writes this form. It comes from a document built through
the API.

## What it should do

A seat picked again leaves the copy the way up it was, as
`crates/viewer/README.md` says of every row: the side's own flip is
counted into the row's one sense when the side is replaced. A row in
`crates/viewer/tests/flag_and_pivot.rs` should first show the fault, for
each of the three kinds.

## Read 2026-12-26 (nothing run)

Does the pivot's `faces_meet` help? Only where both sides had a face to compare before the pick:
`MateRow::flip` corrects a given sense by `over` only when `faces_meet` answers `Some` for the old
pair and the new one, and otherwise returns the given sense as it stands. Planes and axes have no
such correction at all (`MateRow::flip`, `crates/viewer/src/placement.rs`).
Is the flip known anywhere for these kinds? No. In `Base::of`, `as_flip` is false for a kind that
`holds_sense`, so `flipped` and `turned` are both false and the `Flip` stays inside `Base::side`;
`editor_core::mate::flipped` is not asked. `MateRow::turned_side` also returns false early for them.
So the parity has to be read afresh (`flipped` answers it for a side that reads a variable) and
moved into the row's sense when a written side is replaced. Recording it in `Base` for these
kinds does not by itself change what `turned_side` writes, because of that early return.

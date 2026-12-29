---
id: a-valid-pair-beside-a-slot-narrower-than-its-lines-enclosures-splits-at-every-depth
kind: issue
title: A valid pair beside a slot narrower than its lines' enclosures splits at every depth on a chart with no implicit
status: open
opened: 2026-12-28
priority: P2
cost: H
---

## Finding

A face has two arms with a slot between them, and another face shares the first arm's
end and leaves through the slot. The two are valid. Where the lines are enclosed wider
than the slot, a cell about the first arm's end is never certified: the second arm may
lie behind that end at some of its values, so `present_chart`
(`crates/topo/src/injective.rs`) can't say which side of the shared edge the face is on,
and splits. No smaller cell says more, since the enclosures do not narrow with the cell.

The refusal is right for what is read. Before PR 12071 the pair was certified on a
ground that also certified crossings
(`a-line-that-reaches-across-a-cell-is-taken-to-have-none-of-the-face-behind-it`).

## Measured

By the two reviews of PR 12071, one pair of cells at a time, the lines enclosed ±1e-3
and ±2e-3:

- **On a spline chart**, laid each of three ways, with a slot of 0.1, 0.5 and 1.5 times
  the first enclosure: split through seven halvings, and in cells down to 1e-7 wide. At
  3 and 5 times it the pair is certified as before.
- **On a cylinder** the pair is certified once the cell is about ±1e-5.

Pinned by `presented_face_rows::a_valid_pair_beside_a_slot_inside_its_lines_enclosures_is_split_on_a_spline`.

## How far it reaches

At `f64` a line's enclosure is a rounding, and a finished face has no slot as narrow.
So it is over a box (`Interval`) alone.

The shape at risk in a body is two facing walls that no single edge joins, on a face
with no implicit. Where one edge joins them (a slot's floor), its own direction is not
certain either once the two enclosures overlap.

**No such body could be built to ask.** A lofted round post over a box, less a bar whose
slot in the wall is 1e-5 to 0.1 wide, with a flat floor and with a stepped one that
leaves its two walls joined by no single edge, the bar held to a box of 0 to 3 slot
widths: `topo::subtract` refuses all 80. With the bar held at a point it already has no
march for a plane against the spline wall at that scalar (`NoMarch`). Once that builds,
the same bodies are the ones to ask.

## What it would take

The two lines' order is a fact of the finished body, which a reading of their enclosures
alone loses. Tier 3 knows that the slot is open at every value. A kept fact, that two
facing lines of a face stand in one order, would let `Behind::of` take the facing line
as past this one though the enclosures overlap.

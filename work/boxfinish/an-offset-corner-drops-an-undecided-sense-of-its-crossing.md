---
id: an-offset-corner-drops-an-undecided-sense-of-its-crossing
kind: issue
title: Over a box an offset's corner keeps the Newton's root where a touch about it is undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by reading (2026-12-27), on main at d1e9289c4ce. **Nothing here has been
run yet**, and no document is known to reach it.

Two readings in `crates/topo/src/offset_derive.rs` run in a `k_stats::step`
that keeps them only where they answer one way, and drops them where they are
undecided:

- `kept_root` asks whether the root that the Newton found is crossed the way
  the old corner was (`OffsetDeriveRead::CornerSense`). Only `Negative` is kept
  and sends the corner to the wall's other crossing. Undecided returns the
  Newton's root, with nothing on the record.
- `touches_about` asks whether the carrier touches the moved surface there. Only
  `Pose::Tangent` is kept, and is a graze. Undecided reads as no touch.

At a point that is a choice of the reading in the band's gap. Over a box it is
"not known" taken for "no": a member that reads `Negative` puts its corner on
the other crossing, and a member that touches refuses the graze, while the box
is built as its nominal is, with nothing open. The words of both steps ("the
answer rests on the Newton's own readings") hold where the reading is DECIDED
the other way.

**What may hide it**: the old corner's own readings, near the same tangent
point, may leave every such box open first.

**Poses to try**: a line edge that ends on a cylinder's wall, its height over a
box such that `sine · was · reach` runs from under −Kε to past +Kε with the
nominal positive, the wall then offset; the same with the moved wall's depth
across a touch. `replace_face`'s test `a_corner_keeps_the_crossing_of_its_sense`
has the shape at a point.

**Done when** a box that holds members of both answers leaves the reading open,
or it is shown why no such box gets there, by a count over drawn poses at
several widths, records of box and members compared whole.

## 2026-12-27: the sense is cured, the touch is hidden

**The sense.** `kept_root` asks each sine by itself, and an old corner whose sense is undecided over a box refuses (row
`an_undecided_sense_is_open_over_a_box_alone`). `touches_about` still drops an undecided pose.

**No box reaches either today.** Of 400,000 drawn poses of a line over a cylinder at `Interval` (half-widths 1e-9 to 1e-3), 292 boxes kept a
root with nothing open. 136 of them had one of the two readings undecided, and every member of all 292 kept the same crossing. Nearly all the
others stop before, at `CornerOnSurface`
(`work/boxfinish/a-moved-corner-on-a-round-wall-is-never-found-over-a-box.md`).

**P2 until that one is cured**, and then to be asked again: the touch is what is left of this row.

---
id: a-projected-mint-picks-a-sector-on-every-span-of-its-net
kind: issue
title: Minting a projected image picks a sector on every knot span of the net, however short the edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the sweep of `a-nets-speed-table-is-rebuilt-on-every-ask`
(2026-12-24): readers whose work, and not only whose answer, grows with
the stored net where the edge is a short span of it.

## What

`pcurve_cache::projected::project_ending` walks every knot span of the
carrier's net (`tops`), and `refine` runs `choose_quarters` on each, up to
four `frame_box` readings of the span's restricted controls, before it
asks `outside` whether the edge meets the span at all. A span the edge does
not meet needs no sector; its quarter only links the partition
(`unwrap_quarters`). Nothing holds the image between two asks, so each
mint and each derivation of a row walks the net again.

## Measured

Callgrind, `--release`, `f64`, one `chart_pcurve_over` on a cylinder of an
edge over four spans of an unweighted cubic arc: 0.73 × 10⁶ instructions
on a net of 32 spans, and 9.06 × 10⁶ on one of 512.

On a cone ∪ a rod whose section leaves through the cone's base,
`choose_quarters` is 9.5 × 10⁹ of 66.1 × 10⁹ instructions, and
`project_ending` with it 12.3 × 10⁹: the largest reader of this shape in
that operation. Before an edge kept the whole net of its section
(PR 10303) the operation asked `project_ending` as often, 378 times, for
4.2 × 10⁹. The 8.0 × 10⁹ between them is more than all that the operation
costs over that (6.8 × 10⁹), and nothing asks for it: the arcs and the
questions are the same, and each reads a short span of its net.

With main as of `9a29b55b9a` the operation asks it 72 times and not 378, for
2.3 × 10⁹ of 52.4 × 10⁹. An ask costs what it did, 32 × 10⁶.

## What a fix has to weigh

The quarters of the spans outside the edge are stored in the image
(`ProjectedImage::azimuth`, one a piece), and `unwrap_quarters` carries the
branch through them to the edge's own pieces. Taking an outside span's
quarter from its neighbour can leave the edge's pieces on another branch,
which `u_off` then undoes in rounded arithmetic. So the image's bits can
move, and a stored row is compared with a derived one. The alternative is an
image that holds only the pieces its edge meets, which changes the
partition its readers walk.

The `Interval` side of the same image (`certify_projected`'s hulls, one a
piece) was read and not measured.

## Read 2026-12-26 (nothing run)

How far can the skipped quarters move an edge's image? `unwrap_quarters`
changes a quarter by multiples of four only (`d` is taken mod 4, less 4
where over 2), so each piece's quarter mod 4 is what `choose_quarters`
picked for it alone. The pieces an edge meets are consecutive, and the
unwrapping between two neighbours reads those two alone. So leaving out or
inventing the quarters before the edge's first piece shifts all of the
edge's pieces by one common number of whole turns, and never one against
another. `project_ending` then takes `u_off` (and a torus' `v_off`) from
`Placement::turns` at the span's midpoint, which undoes that shift.

What can differ is what the row says: the size of the shift, and so the
rounding of the azimuth at that branch plus `u_off`, and the stored
quarters of the outside pieces. A walk that starts at the first piece met,
its quarter in `0..4`, makes the edge's branch independent of the net
outside it. `refine` calls `choose_quarters` before `outside`, and `outside`
reads the piece's ends alone, so the order can be swapped once an outside
piece has some quarter to store.

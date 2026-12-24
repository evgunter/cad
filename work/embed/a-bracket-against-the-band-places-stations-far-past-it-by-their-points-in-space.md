---
id: a-bracket-against-the-band-places-stations-far-past-it-by-their-points-in-space
kind: issue
title: Two faces' bracket against the band places a station in space wherever it would lower the upper end, however far past the band
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`Bracket::witness` (`crates/topo/src/clearance.rs`) places the middles of two
cells on their faces wherever their distance would lower the bracket's upper
end. On a cell across the trim that is the face's point door, by the point in
space (`cell_region::place`). It is asked however far apart the two middles
stand, a metre as well as a band.

**Found on the teapot's vessel**, the dearest body of the tour's embedding walk
(72 s of 139 s; release, ε 1e-9, a 4-core box, 2026-12-24). Its 160 brackets
take 7.0 s of the 72, and placing 13,568 stations 3.8 s of that. Stacks sampled
early in the body gave these brackets' placings a much larger share, which
timers over the whole of it do not bear out.

**What an upper end past the band is good for.** A pair whose lower bound
reaches it is a leaf, and so is a pair whose lower bound is past the band, so
such an end spares no refinement. It is read in two places
(`Against::after_level`): the bracket's width, by which refinement is seen to
stall, and the pair of ends that a refusal inside the band names.

**Measured: placing none past the band does not pay** (local switches, the whole
tour, each verdict of its 84 bodies compared). *A* drops such a distance. *B*
keeps it, unplaced, to see a stall by:

| | today | A | B |
|---|---|---|---|
| stations placed in space, all 306 brackets | 14,967 | 607 | 48 |
| cell pairs split | 13,178 | 44,042 | 5,863 |
| the brackets' time | 7.6 s | 19.8 s | 2.3 s |
| brackets whose answer moves | | 180 | 43 |
| the vessel | 71.6 s | 66.2 s | 75.9 s |
| all bodies | 139.2 s | 147.4 s | 140.1 s |
| bodies whose verdict moves | | none | none |

With A nothing stalls, and two springs' wires run each bracket to its budget of
4,096 pairs. With B the bracket gives up sooner: 15 pairs of the vessel's faces
that it parted are left to the walk, which costs more there than it saved. One
run each, so a second or two between columns may be the box.

**The same stations cost memory at `Sym<Interval>`**:
`a-faces-bracket-against-the-band-grows-the-symbolic-table-by-every-station-it-places`.

**Done when** a bracket that places fewer is shown to cost less over the tour with
every verdict unmoved, or the memory it takes at `Sym<Interval>` is mended by
another means.

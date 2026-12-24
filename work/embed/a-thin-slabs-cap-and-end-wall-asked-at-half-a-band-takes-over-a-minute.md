---
id: a-thin-slabs-cap-and-end-wall-asked-at-half-a-band-takes-over-a-minute
kind: issue
title: A thin slab's cap and end wall, asked alone at a band twice their distance, take over a minute to read as within the band
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by the review of PR 10095, and timed again by its fix pass on main at
`c0ebea16df` (2026-12-23, debug build at opt level 0, a 4-vCPU box, one ask at
a time or two).

The thin slab of `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`,
`2 × 1.5·K·ε` with a height of `K·ε` and a lean of `0.9ε`. Its top cap and the
end wall whose far edge leans out past it are asked alone (`embedded`), at a
band twice their distance (`Band::linear_at`). The verdict is right, a `Sliver`,
and slow:

| body, `f64` | main | with PR 10095's reading |
|---|---:|---:|
| as built | 107 s | 106 s |
| turned | 92 s | not run |

The review read 114 to 119 s for four such asks on that branch. The reading of a
straight edge as it runs changes nothing here, so the cost is main's.

**Not traced**: which reading spends it. The far edge stands within the band of
the cap over its whole length, so its first distance found should end the part
ask (`read_to_face`, `crates/topo/src/clearance/part_distance.rs`, returns
`Read::InBand`). At the band's edge the same pairs are read in under a second.

**Done when** the pair is read at half a band in about the time it takes at the
band's edge, or the row says why it cannot be.

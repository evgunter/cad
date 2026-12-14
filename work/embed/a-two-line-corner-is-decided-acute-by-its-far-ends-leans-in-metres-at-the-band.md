---
id: a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band
kind: issue
title: present_plane's in_quadrant decides a two-line corner acute by its far ends' leans in metres against the band, so a thin spike is refused or cut by the band
status: open
opened: 2026-12-12
priority: P2
cost: M
refs: [the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate]
---


## Finding

From `embed/widths-as-signs` (2026-12-12), after its merge of main.
`crates/topo/src/injective.rs`, `present_plane`'s `pieces`, the closure
`in_quadrant` (about line 7428 at `0abec2fdf5`): a two-line corner is
decided convex and acute where each edge's far end stands off the other
edge's line on its face side (`lean(n, w)`) and forward along it
(`lean(e, w)`), each read with `positive(…, SELF_INTERSECTION_CORNER)`,
that is `interval_sign_as` against the run's band. Each lean is a
sine or a cosine of the corner's angle times the far edge's length:
a rate multiplied by a length and held against the band, the shape
`[topology.tiers]` (Ev, PR 8533) rules out of the certificate.

What it decides is which ray the corner's sector is cut on: the edges'
unit directions' sum where the corner is decided acute, else the unit
normals' sum. At a thin spike that choice decides refuse-or-cut, not
only which of two sound readings: the normals' sum cancels (`1 − cos θ`)
to a rounding, its lean off each edge holds zero, and `ray_inside`
refuses the corner (`Structural` at its vertex). So where the band
keeps a thin spike from being decided acute, the band is what refuses
it. Measured in the review of `embed/widths-as-signs` (PR 9120):

- the reach scan, a spike in a cell about its vertex: at a rim of
  `1e-2` it reads `Structural` up to `1e-7` rad and `Pair` from
  `3.2e-7`; at a rim of 1 from `3.2e-9`; at a rim of `1e3` from
  `3.2e-11` (the band's threshold on the far end's lean, `rim · θ`);
- `in_quadrant` read by sign (`quadrant:sign`): every spike reads
  `Pair`, and three rows go red at the default ε,
  `a_spike_or_a_slit_is_cut_by_its_sides_sign_and_refused_where_not_decided_acute`,
  `a_spike_is_structural_only_in_a_cell_holding_its_vertex` and
  `two_spikes_at_one_vertex_are_refused_without_a_split`, which rest on
  it (their docs say so). At ε 1e-6 six go red: those three and the
  three acute rows (`an_acute_corner_on_a_shared_rim_reads_apart_down_to_the_band`,
  `an_acute_corners_ray_off_a_shared_vertex_is_read_off_its_edges`,
  `an_acute_sectors_pieces_are_bounded_by_the_cells_projections`),
  whose in-band legs are pinned per θ.

## What would replace it

The same two facts of position by their signs alone, as the unit above
reads the strip end's far ends: `enclosure_sign_as(lean(n, w),
SELF_INTERSECTION_CORNER)` and `enclosure_sign_as(lean(e, w), …)`, so a
corner is acute exactly where both enclosures are strictly positive.
Owed before it changes: the six rows above re-stated on what they
then read (a thin spike's refusal moved to the distances between what
does not meet), and a measurement on the populations that unit used (topo, sweep's embedding modules, the tour, both scalars, default
ε and 1e-12) of which cells move between the quadrant and the sector,
since an acute corner a rounding off a right angle or a spike would
now take the quadrant.

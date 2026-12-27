---
id: a-slot-in-the-band-across-a-seam-is-refused-since-the-count-cannot-tell-its-bits
kind: issue
title: A sound ball with a slot in the band across the seam of its two faces is refused, since the count cannot tell its bits
status: open
opened: 2026-12-27
priority: P2
cost: M
---

The unit ball in two lunes, less a thin curved slot 0.6 long that crosses the
seam where they meet, is a sound body. Where the slot's mean width is in the
band, the cut is refused as `SeamRegionCoverUnresolved`
(`crates/sweep/tests/seam_region_cover_census.rs`,
`a_slot_in_the_band_is_refused_across_a_seam_as_it_is_inside_a_face`). It has been
since PR 11763 counts such a region by its faces' areas (`told`,
`crates/geom-brep/src/props/quad/rotational/region_cover.rs`). Before, nothing
counted the region, and the body passed with its faces right and turned alike, at
the same volume.

| Cut, width at its widest | ε | Before | Now |
|---|---|---|---|
| lens 11, 14 and 20 ε; slot 14 ε | 1e-6, 1e-9 | builds | refused |
| lens 22 ε; slot 20 and 22 ε | 1e-6, 1e-9 | builds | builds |
| slot 14 ε | 1.37e-12 | builds | refused |
| slot 30 ε | 1.37e-12 | builds | builds |

A slot is about as wide all along, and a lens runs out to a point at both ends, so
its mean width is less than its widest. The sides of both are arcs.

**What a user loses.** The refusal comes at the slot, so a later cut that would
have taken the slot away is lost with it: a slot of 14 ε and then a rod of radius
0.5 that swallows it is refused at the slot, and in the other order builds, at
3.4592982. The same slot inside one lune is refused on both trees, by that face's
own ring (`FaceRead::RingWinding`).

**Why.** Such a gap leaves the region's side open, so the faces' areas say a whole
count within the band and not which side of it. Two faces make one whole sphere
so whether their bits are right or turned. Three or more make one where they are
right and `n − 1` where they are turned, but a mean width in the band does not
tell a gap from an overlap, so they are left undecided too, unless the rim closes
(`rim_closes`, `crates/topo/src/props.rs`).

## What tells the sound body from the turned one

**The material at the rim**, as for
`two-torus-faces-that-close-across-a-touching-rim-are-refused`, whose mend this is
in kind. Along the slot's two long sides the solid's wedge at the one edge and at
the other point away from each other while the bits are right, and across the slot
into each other once they are turned. By construction, not run.

`curved_overlap_sides` (`crates/topo/src/census.rs`) reads the two wedges of a pair
of edges that share a run. It takes the torus's rim as it is, where the two edges
are one curve within the band. Here they are not: at 14 ε two edges stand in the
band of each other over part of the slot and past it over the rest, so
`curve_pair::meet` gives no run. So the reading is the same and the pairing is not:
the mend here has first to pair edges that run beside each other in the band. Do
the torus's row first.

**Not read**: faces split at the equator, where each holds one pole. The Boolean
builds no such slot (`CurvedSectorSideUnsupported`, at 30 ε too), so whether the
poles would tell the bits there is open. With one or both polar caps cut off, the
areas read a side, and the slot of 14 ε builds.

**What done is.** The row's slot of 14 ε builds, right, and is refused turned, by
its loops and by its bits, at ε 1e-6, 1e-9 and 1.37e-12.

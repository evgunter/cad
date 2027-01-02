---
id: tier-3-passes-a-face-folded-back-over-its-neighbour-along-a-flush-edge
kind: issue
title: Tier 3 passes a body one face of which is folded back over its neighbour along their flush edge
status: closed
opened: 2026-12-28
priority: P0
closed: 2026-12-28
---

Found by the lane of PR 11649.

## What

Where two faces are flush along an edge, check 4 took the edge's class from the
contact reader, which reads the sine between their normals about the edge
(`crates/geom-brep/src/contact.rs`, `contact_held`), and which way the faces leave
it from the edge's stations. A wall whose chart turns over inside the edge has a
sine of zero on both sides of the place, so the contact is a touch all along. The
stations see the turn only where the faces bend away from each other: between two
flat faces the first station alone is asked which way they leave the edge
([a-flat-walls-pairing-is-read-at-one-station-of-its-edge](a-flat-walls-pairing-is-read-at-one-station-of-its-edge.md)).
The edge was marked a seam and the body passed.

**The body**: `crates/topo/src/turning_wall_rows.rs`, a slab whose top is two unit
squares either side of one edge, one on a plane and the other on a cubic chart in
the same plane. The chart leaves the edge the right way at both ends and back over
the other square at 0.44 of the way along. On main at `bfff8ab3167` without the
reading, `validate_geometric` answers `Ok(())` to it at ε 1e-6, 1e-9 and 1.37e-12,
for a chart that leaves the edge 0.004, 0.02 or 0.3 the wrong way as for one that
does not.

**A verb makes it**: a loft at degree 2 through three square sections, the middle
one so low that the walls leave the first in its own plane, and with one corner
0.001 to 0.02 inside the square where the others are 0.2 outside. That wall starts
out over the cap along the end of their edge. On main it built, and
`validate_geometric` answered `Ok(())`, at the same three ε
(`crates/sweep/tests/a_loft_whose_wall_folds_over_its_cap_is_refused.rs`). So did
its STEP file, read back
(`crates/step-import/tests/a_file_whose_wall_folds_over_its_cap_does_not_import.rs`).

## The fix

Which way the faces leave the edge is read over the whole edge
(`contact::sides_along`), and an edge where it turns refuses as `MixedDihedral`,
`MixedStations::Fold`. A reading that is left undecided is `WedgeRung::Span`, which
tier 3 lets stand: past the reader's degree, beside a curved analytic face, and
where the folds spend its work
([a-body-stands-whose-edge-check-4-ran-out-of-work-on](../scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md)).

---
id: the-cone-pairs-decide-their-apex-where-no-face-holds-it
kind: issue
title: The cone pairs (cones.rs ConeRuledPose) read a region only as a ball and decide the apex's stance and lever every clause from it, whether or not a face of the pair holds the apex
status: open
opened: 2026-12-24
priority: P2
cost: H
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), whose `[ev]` PR 10628 named it ("the cone pairs, too, decide their apex where no face holds it").

## What

The section table now hands a plane × cone pair the region its own faces can share, held as a cover (`geom_brep::pair_section_over`, `reads_its_own_region`), and plane × cone reads it as a window along the cone's axis from its apex. The cone pairs (`ConeRuledPose`, a cone against a cylinder or a cone, and a cone against a sphere through `decide_sphere`) are still read over the operation's region, a ball (`the-other-region-arms-read-the-operations-region-not-the-pairs-own`; handed the pair's own region they would read only its ball, `pair_section.rs` `pair_section_read`, `region_of`), lever every clause from the apex across the ball (`crates/geom-brep/src/pair_section/cones.rs:326`, `region.lever_from(apex)`), and decide the apex's stance on the partner (`ConeRuledPose::apex_stance`, `cones.rs:823`, reached at `cones.rs:563`) whether or not a face of the pair holds the apex. So a frustum's virtual apex can still list a node, or refuse (`Pinched`, `PartnerApexOnCone`), where no face of the pair reaches it.

## Done when

The cone pairs are read over their own region and read the cover as plane × cone does: the apex's stance is decided only where the cover does not stand clear of the apex, and each clause is levered at the cover's own reach from the apex. A row: a frustum against a cylinder or a sphere through its virtual apex, generic poses, both orders.

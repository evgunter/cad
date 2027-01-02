---
id: the-cone-pairs-decide-their-apex-where-no-face-holds-it
kind: issue
title: The cone pairs (cones.rs ConeRuledPose) read a region only as a ball and decide the apex's stance and lever every clause from it, whether or not a face of the pair holds the apex
status: review
opened: 2026-12-24
priority: P2
cost: H
branch: sectcone/cone-pairs-own-region
pr: 12227
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), whose `[ev]` PR 10628 named it ("the cone pairs, too, decide their apex where no face holds it").

## What

The section table now hands a plane × cone pair the region its own faces can share, held as a cover (`geom_brep::pair_section_over`, `reads_its_own_region`), and plane × cone reads it as a window along the cone's axis from its apex. The cone pairs (`ConeRuledPose`, a cone against a cylinder or a cone, and a cone against a sphere through `decide_sphere`) are still read over the operation's region, a ball (`the-other-region-arms-read-the-operations-region-not-the-pairs-own`; handed the pair's own region they would read only its ball, `pair_section.rs` `pair_section_read`, `region_of`), lever every clause from the apex across the ball (`crates/geom-brep/src/pair_section/cones.rs:289`, `region.lever_from(apex)`), and decide the apex's stance on the partner (`ConeRuledPose::apex_stance`, `cones.rs:757`, reached at `cones.rs:508`) whether or not a face of the pair holds the apex. So a frustum's virtual apex can still list a node, or refuse (`Pinched`, `PartnerApexOnCone`), where no face of the pair reaches it.

## Done when

The cone pairs are read over their own region and read the cover as plane × cone does: the apex's stance is decided only where the cover does not stand clear of the apex, and each clause is levered at the cover's own reach from the apex. A row: a frustum against a cylinder or a sphere through its virtual apex, generic poses, both orders.

## Found by the every-pair-own-region unit (2026-12-28)

Every other pair traced in ℝ³ is now read over its own region (`geom_brep::reads_its_own_region`, `pair_section.rs`); the cone pairs stay on the operation's region. Handed their own region (the unit's mutant `cone-pairs-own`), three rows go red:

- both cylinder-on-apex touch rows escalate, and the cause is the ball, not a band-sized region (below);
- a build is lost: `sweep` `a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op` refuses its cone × cone pair, `GermSectionUnbuilt { a_kind: Cone, b_kind: Cone, why: Refused(Spen…) }` (the message was cut in the log), where over the operation's region it builds every op. Its cause was not measured.

The touch, measured on `sweep` `a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall` (45°, tipped, ρ 0.5, `c ∪ r`): the cone face × rod wall pair's region is the meet of the two covers, whose ball is the cone face's own (centre `(0, 0.5, 0)`, radius `√1.25`, the cone's base disc at `y = 0` and apex at `y = 1`), so the pair's region is no smaller than the face. The ruling sweep (`ruling::sweep_divided`) reads the whole double cone against that ball, and the rod's wall meets the cone's far nappe (`y > 1`) in a loop through `(±0.5, 1.5, 0)`, which lies on the ball's sphere, so `RulingRead::Cut` there is in band (margin `−1.0e-8`, `Escalated { Coincidence(Section, Moot) }`). Over the operation's ball, centred at the apex `(0, 1, 0)` with radius `1.118`, that loop is well inside, the sweep lists it, and placement on the faces leaves the touch, which the join refuses by name (`CurvedBooleanUnsupported` on the cylinder). The same holds turned 0.7 about `(1, −2, 0.5)` (`a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall`, added by the unit; green on main, probe 52273167461).

So reading the cover as plane × cone does (each clause levered at the cover's reach from the apex, and the sweep cut by the cover's window along the cone's axis, which here stands clear of the far nappe) is what reading the cone pairs over their own region needs; their ball alone puts a section no face reaches on the region's boundary. Rows: both cylinder-on-apex rows keep their named refusal when the cone pairs move, and `a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op` still builds every op.


## Review fix pass (2027-01-01, PR 12227)

The review of PR 12227's frozen head found the stance decided on the cover's nearest from the apex in space while the window is cut on its range along the axis: a cover clear of the apex in space whose window still reaches it read `ConeStance::Clear` with the apex inside the sweep's domain (a whole cone against rods cut short of its apex refused `BranchStraddle` where main builds, and its touch panicked at the debug coverage). The stance now reads the domain's own measure (`Over::excludes_apex`): the cover's ball clear of the apex, or its window with an end the apex stands past. "Only where the cover does not stand clear of the apex" above is read so: a cover stands clear of the apex where the domain its sweep is cut by excludes it. The window's end the apex stands past is applied where the cover puts it (no longer halfway to the apex). Rows, mutants and the items the pass filed are in the PR body and `log.md`.

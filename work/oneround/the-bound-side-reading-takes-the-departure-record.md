---
id: the-bound-side-reading-takes-the-departure-record
kind: unit
title: The bound-side reading and the boolean's sector passes take the departure record and the corner's arm; the seams the departure unit left close
status: open
opened: 2026-11-30
priority: P1
cost: H
parent: unsourced-levers-await-a-source
---


The second part of the departure unit's cut (`a-sector-bound-is-a-departure-record-not-a-scaled-vector`, branch `oneround/sector-departure`). That unit made the record (`topo::star::Departure`, one door `Departure::of`), the corner's arm (`geom_brep::sector_shape::CornerArm`), the both-bounds door (`geom_brep::decide_at_lever`) and one corner predicate (`topo::star::corner::corner_holds`), and converted every corner predicate. It left these readers on seams that hand them the old lever, named temporary at each site:

- `topo::star::Bound::support` and `Departure::support`: the bound as a `BoundSupport` (a curved edge's `extent`, `edge_extent_inf`, a bound from below on the diameter). Read by `bound_side::read` / `read_plane_side` / `first_order_as` (a curved bound or a divider at one lever, `ReadFault::Departure`'s arm), `Tie::witnessed` (the witness at `arm.length()`), `geom_brep::conic_bend_side(self.dir, extent.length(), …)`, `splitting::neighborhood::bound_side`, and `boolean::sectors::BoolSector::of_star` (`start_reach` / `end_reach`).
- `Sector::seam` (`topo::star::walk`): the corner's lever as the shorter of the two edges' old levers. Read by `BoolSector::arm` and through it the boolean's sector passes (`sectors.rs`, `recl.rs`, `vtxfac.rs`, `fan.rs`, `insert.rs`), by the split's germ order (`splitting::insert::section_chords`, `star::germ_order`, `geom_brep::tied_germ_turn`) and by the apex germ (`chord_join::apex_section_ruling`, `germ_apex`).
- `Star::span` (`star::cut`): the farther of a sector's two bounds' old levers, `germ_line`'s.
- `boolean::fate`'s bisector rays read with no reach of their own: a divider of a `BoolSector`, which carries no `CornerArm` until `BoolSector` does.

**Wanted:** each reader above takes the record and the arm and decides through the door; `conic_bend_side` loses `extent` (its `BendBounds::Unbounded` arm a refusal); a tie's witness is the edge's point at an arc length no longer than the face's radii of curvature and the edge's far end, its parting levered at that point's distance from the vertex; `Departure::support`, `Bound::support`, `Divider::seam`, `Sector::seam` and the `extent` field of `Behind::CurvedEdge` are deleted.

**Also left to this unit by part A:**

- **The jet is not monotone in the lever.** The bound-side descent's jet (`link::metric::Departure::Jet`, rise plus parting, `s·l + b·l²/2`) has one nonzero root `−2s/b` where `s` and `b` differ in sign: a definite sign read at both bounds of a reach holds between them, but an agreed Zero does not (the reading can pass the band at `l* = −s/b` inside `[below, above]`). Reading it at both bounds owes that third reading where `l*` lies between them, with a row.
- **The cut's corner reading decides the same jet in two readings.** `star::corner::corner_holds` reads a direction's tilt off a bound first and, only where that is Zero along the bound, its parting one order down, each against the band alone, so `s·l + b·l²/2` is never one reading: a tilt inside the zero and a parting past the escalation read In where every point of the edge is within the band of the bound (row `star::corner::tests::a_jet_is_decided_in_two_readings`, at today's outcome, In). Not only the bound-side reading's.
- `boolean::fate::tip_wraps`' half-turn count folds `arm.below()` of `sectors::reading_lever` (two runs' reaches, through `geom_brep::EdgeReach::outside_the_arm`, the reach's one listed seam) into `Period::decide`'s one lever: a single-bound read on the cut's ground, outside `CornerArm`. And `sectors::exact_lever` reads `.below()` of an exact pair.
- **Placed points beside a vertex** (from the departure unit's delta review, Y2): the census's `OnVertex` corners (`census::face_cone`, `FaceContainment::OnVertex`) read two solids' corners at their own vertices, band-coincident and not equal, with no gap between their rays: the merge base's reading, not moved by part A, whose gap reaches only the `OnEdge` arm (an edge's halves minted at the contact point's foot and placed there). Placing a vertex's corner at the contact point, its gap carried, is this unit's, the placed points' unit.
- **The cut's straight corner mints its halves at the cut point** (Y3): `boolean::fate::straight_corner` reads both halves with `cover::halves_reach` at `p`, which `piece_beside` places on the line only by `param_near`, with no foot and no placement, so no gap; the census mints at the foot and places at its point. One discipline for both is owed here.
- **`CornerArm::decide_levered_reading` returns the margin it decided on** (Y3): the `Decided`'s diagnostic margin of `1·l` reads the arm's length back out (a probe of the review reads 2.0). Its one reader is `topo::sector_shape`'s apex window; the arm's length should not leave through a diagnostic.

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
- **Placed points beside a vertex** (from the departure unit's delta review, Y2; corrected by its confirming read, C-m3): the census's `OnVertex` corners (`census::face_cone`, `FaceContainment::OnVertex`) read two solids' corners at their own vertices, band-coincident and not equal. Each side is built by `validate::WedgeSide::of` at `Origin::At(its vertex)`, so a direction from the other solid's vertex is decided with the distance between the two vertices as its gap (`Origin::gap_to`; row `census::on_vertex_corner_rows::a_direction_from_a_band_coincident_vertex_is_read_with_their_gap`, red when `WedgeSide::of` drops its origin). Part A moved this reading: the merge base read no gap there. Within one corner (one face's two sides at one vertex) and within tier 3's `pinch_corners_at` (every side leaving one vertex) the rays leave one point and carry none. What stays here: placing a vertex's corner at the contact point, as the `OnEdge` arm places an edge's halves, the placed points' unit.
- **The cut's straight corner mints its halves at the cut point** (Y3): `boolean::fate::straight_corner` reads both halves with `cover::halves_reach` at `p`, which `piece_beside` places on the line only by `param_near`, with no foot and no placement, so no gap; the census mints at the foot and places at its point. One discipline for both is owed here.
- **`CornerArm::decide_levered_reading` returns the margin it decided on** (Y3): the `Decided`'s diagnostic margin of `1·l` reads the arm's length back out (a probe of the review reads 2.0). Its one reader is `topo::sector_shape`'s apex window; the arm's length should not leave through a diagnostic.

**From the departure unit's confirming read** (C-m3 and the notes after it; the reviewer's evidence in `analysis/oneround/sector-departure/delta-report.md`, section "Confirming read of a31780dc0f", on `oneround/sector-departure-review-r2` at `7bc5fdcd54`):

- **Nothing checks that a wedge's two sides are read at one point.** `CornerArm::of` asserts its two reaches' read points are one; `validate::WedgeSide` and `SideLength` do not. The reviewer's probe: two sides of one mint read 1000 apart decide `Positive` with no gap.
- **`CornerArm::of`'s assert rests on a kernel-made fact at `boolean::fate::places`' walk back past null edges**: a null edge's two vertices holding one point bit for bit. It is made by the kernel and exercised, not proved. A measurement on the program's channel found the Boolean's fused pairs not always the same bits (192 of 53,232). Whether that walk can meet such a pair is not read here; if it can, `CornerArm::of` panics on a body the kernel itself made.
- **For a curved side the gap bounds the tangent rays, not the edge**: `Origin::gap_to` is the distance between the rays' origins, and a curved edge leaves its ray at second order.
- **Three words for one thing**: `EdgeReach::placed_at`, `PlacedReach`, `AimReach::Shifted`.


**From the look at the merged head `b1830b4dab` (2026-12-05; `delta-report.md` on `oneround/sector-departure-review-r2` at `c25eecd299`):**

- **`SideLength::unplaced()` is public and its doc claims more than it does.** Its one caller (the census's overlap line through the contact point, `Cone::Corner`) is right where the corner is an edge's two halves: the gap from the contact point to the foot is counted. Where the corner is a vertex's, `Origin::Here` resolves to the point the other side is read at, so the line through the contact point is taken to leave the vertex and the pair carries no gap: the base's reading, but "the move is counted, never dropped" is not true of it. The reviewer's probe still reads a refused placed side `Positive` after `unplaced()`.
- **The wedge's cusp arm is reached by no production path found.** A trace planted in it over topo's and geom-brep's `ci` sets fires eight times, all from its two unit rows; after the turn lever the Boolean body that used to reach it (`union_flush_onto_edge_contact::a_dangling_null_edge_inside_another_along_one_end_builds_in_every_op`) no longer asks the wedge that question. Sweep and editor-core were not traced. Either a production path reaches it and a body pins it, or it is an arm nothing needs.

**Open point (filed by the link's departure unit, PR 8333, 2026-12-05).** `bound_side::first_order_as` reads a bound against a face's plane at the bound's own reach. The census tangent link reads a direction against a sector's plane at the direction's own extent, as the base did, and leaves open whether a direction lying over a sector is capped at that sector's far side; that question is with Ev, and this reading is the same question asked of a bound.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-23: parked on the design question itself, `a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges`, in place of the umbrella.

- 2026-12-23, evidence from the review of PR 10017 (`a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`): **`vtxfac::cone_classes` reads a false side where the edge or the partner's face is curved.** A sector's datum takes no curvature charge (`BoolSector::datum`), so a first-order side is the tangent's, and it is published for the edge. Vertices `g` apart, `K = 10`, ε 1e-9, the rise off the tangent plane `r = K·zero + g·k/4` for `k = 0..13`:

  | pose | truth | `g = 0.9·zero`, charged `2g` | charged `g` | `g = 0` |
  |---|---|---|---|---|
  | a 1 m chord `r` under the tangent plane of a convex ball of radius 1 m | Out, by half a metre | Out to `k = 7`, then In | Out to `k = 3`, then In | In throughout |
  | a hollow ball, the chord `r` above | In | In to `k = 7`, then Out | In to `k = 3`, then Out | Out throughout |
  | an arc of radius 1 m on a plane face, its tangent rising by `r`, bending under | In, by 45 mm | refused to `k = 7`, then Out | refused to `k = 3`, then Out | in band at `k = 0`, then Out |

  - The ball rows repeat at ε 1e-6 and at 1 mm size. That PR charges `g` where the charge was `2g`, so it widens the wrong window by `g` (`k = 4..7`); with the vertices at one point, and past either window, the side was already false.
  - **No Boolean tried reaches it**: a pyramid with such an edge on a quarter cylinder's corner, radius 1 m, 0.1 m, 30 mm, 10 mm and 1 mm, the vertices together and `g` apart, refuses `CurvedPierceUnsupported` first in every op.
  - Rows at today's false outcome, which this item turns: `boolean::vtxfac::tests::an_edge_a_curved_partner_bends_away_from_is_read_by_its_tangent` and `an_arc_bending_under_a_plane_face_is_read_by_its_tangent`.

- 2026-12-24: opened, `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray` being closed. Every corner now reads its edges themselves (`geom_brep::claim::corner_holds`), so of the seams above the corner readers are gone: `boolean::fate`'s bisector rays, `validate::WedgeSide` and its cusp arm, `star::corner`'s jet, the census's placed corners. `bound_side`, `Sector::seam`, `Star::span`, `vtxfac::cone_classes`, `fate::tip_wraps`' count and `sectors::exact_lever` stand as written.

- 2026-12-24: three of the bullets above have lost their subject. No production code read a placed reach, a wedge's two sides or `SideLength::unplaced` any more once every corner of edges went through `geom_brep::claim::corner`, so `PlacedReach`, `EdgeReach::placed_at`, `SideLength`, `decide_at_lever_off` and `decide_at_levers` are deleted, with the gap rule. That settles "Nothing checks that a wedge's two sides are read at one point", "Three words for one thing" and the `unplaced` bullet.

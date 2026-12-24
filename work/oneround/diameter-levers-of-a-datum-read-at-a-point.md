---
id: diameter-levers-of-a-datum-read-at-a-point
kind: unit
title: a datum read at a point is levered by a span's diameter or chord (edge_extent_inf/sup, or a two-point read through the point doors), not by its reach from that point
status: closed
opened: 2026-11-23
priority: P1
cost: H
branch: oneround/reach-from-the-read-point
pr: 7661
closed: 2026-12-01
---

Found by `oneround/unsourced-unions` (PR 7294). Its review found the router (`curve_pair::pose`) and the ring path's crossing levers (`ring_path::spline_crossings`) levering a datum read at one point by a diameter or a chord. That PR moved them to the span's reach from the point (`edge_reach_bounds`, `cover::piece_reach_bounds`):

- the router's two levers;
- all three of `spline_crossings`' arms: the arc, the ruling/segment (whose chord was `ExtentBall::point(from).lever_from(to)`), and the iso piece (whose chord was `IsoPiece::travel().0`).

The second review found the last two outside this row's first sweep. The other callers below were left as they are.

**The class.** A datum read at one point `p` of a span (a sine, a slope, or a coefficient centred there) moves over the span by at most the datum times the span's reach from `p`, `R(p) ≤ D`, where `D` is the diameter. A diameter or a chord between the span's ends is not `R(p)`:

- **From above**, `D` (`edge_extent_sup`) bounds `R(p)` too. That is sound but loose: it refuses more than it needs to.
- **From below** it is unsound. A lower bound on `D` (`edge_extent_inf`, or the chord) is not a lower bound on `R(p)`. A definite sign read at `D` can come from a datum that `R(p)` reads in band. A segment met at its middle reaches half its chord.

`edge_extent_inf`'s own doc (`crates/geom-brep/src/extent.rs:528`) states this as its contract. It names "the root a face move's corner accepts as transversal" and "a section's crossing" as readings levered at `D`, and both are read at a point. So the doc's contract is the second thing to change, beside its callers.

**What the first sweep could not match.** It keyed on the names `edge_extent_inf` and `edge_extent_sup`, and missed two kinds of read:

- A chord or diameter read through the point doors carries no extent name: `ExtentBall::point(a).lever_from(b)`, `points_diameter`, `points_lever_from`.
- So does one stored by a helper and read elsewhere: `IsoPiece::travel`.

The second sweep (below) matched the point doors and `.lever_from(`. Even it cannot see two things:

- A lever stored in a record's field and read far from where it was made: `Piece::Segment.lever`, `BoundSupport::Chord`, `Leaving.reach`. Each has to be followed to its readers.
- Whether a region read from a pivot (`reach.lever_from(apex)`) has its pivot at the point the datum is read.

**In-class callers of `edge_extent_*`** (lines on PR 7294's tree after merging main `9863cf938e`): where, what the datum is, which bound.

- `crates/topo/src/offset_axial.rs` `corner_arms`. A line's arm used to be `edge_extent_inf`. PR 7294 reads it as the reach from the corner (both bounds), so it is out of the class. It is listed for the record.
- `crates/geom-brep/src/curve_face/pose.rs:1183` `line_cone_read`. The lead coefficient `a2/dd` of the quadratic centred at the apex's foot on the line, levered by `edge_extent_inf` of the line over `[lo, hi]`. What the coefficient moves by is the run's reach from the foot (at most its length). From below.
- `crates/topo/src/census.rs:399` `Span::extent`, read by `parallel_reading` (`:5492`). The cross product of two segments' directions, `pm_census_ee_parallel`, levered by the shorter's `edge_extent_inf` and acting on Zero (`gap_is_zero_as`). The sine has no point of its own. What the Zero claims is a separation over the pair's overlap. From below on a reading that acts on Zero, so the bound itself is also the wrong one (`extent.rs:544`).
- `crates/topo/src/replace_face.rs:4187` `corner_arm`, read at `:4587` and `:4602` (`lane.root(.., inc.extent, ..)`). A root's transversality, read at the root, levered by the carrier's `edge_extent_inf`. From below.
- `crates/topo/src/replace_face.rs:2831` and `:3262`. These hand `edge_extent_inf` of the old carrier to `derive_edge`, and through it to `offset_derive::section_of`'s pose readings (`section_closed`'s `extent`). This row has not settled whether those readings are taken at a point or over the whole section; the fix unit reads each.
- `crates/step-import/src/build.rs:2418`. `root_on`'s transversality at a tangent edge's root (`:2424`), levered by `edge_extent_inf`. From below. The `choose` extent beside it (`:556`) reads the edge's reach from a cone's apex as bounds, a wedge lever, so not in the class.
- `crates/geom-brep/src/certify.rs:5654` and `crates/geom-brep/src/edge_nurbs.rs:2152`. The spline lanes' per-sample transversality and the uniqueness tube, levered by `edge_extent_inf`. The transversality is read at each sample. The tube's extent is the whole span's, a diameter by its nature. From below.
- `crates/geom-brep/src/conic_bend.rs:82` `ConicDeparture::of`. The departure out of a vertex, the tangent there scaled by `edge_extent_inf`, and the bend. Read at the vertex, so the reach from the vertex is what it moves over. From below.
- `crates/topo/src/boolean/contact_verify.rs:339`. The tangent schedule's angular margins at each sample, capped by `edge_extent_sup`. From above, so sound but loose.

Out of class (a datum of the whole span):

- `crates/topo/src/ring_path.rs:1766`, `split_ring_path_spline_piece`, the piece's length.
- `crates/topo/src/offset_derive.rs:797` `section_closed`, the section's region bound from above.

**The second sweep: the point doors and `.lever_from(`**, production code (not `#[cfg(test)]` modules, rows, fuzz or probe files): 53 sites on PR 7294's tree before it merged main `9863cf938e`, read for this row and cited by function, since the lines move with every merge.

- **In class, fixed by PR 7294:** `ring_path.rs` `spline_crossings`' ruling/segment arm (the chord `from → to`) and its iso arm (`IsoPiece::travel`, the chord between the piece's ends on this branch, `edge_extent_inf` on main since PR 7228). The reading, and its rows, went when a meeting came to say whether it crosses (`curve_pair::MeetingKind`).
- **In class, left:** `crates/topo/src/ring_path/spline_wall.rs` `IsoPiece::reach`, the arm of an arrival's lean. The lean is a cosine read where the piece stops, levered at `IsoPiece::travel().0`, folded with the stop's bend radius. Since PR 7228 that is `edge_extent_inf` from below; on this branch before it, the chord. The reach from the stop is what the lean moves over.
- **Out of class, a direction with no point:** `crates/topo/src/cover.rs` `face_extent_below` (added by PR 7228), the largest boundary edge's `edge_extent_inf`. It levers a planar face's normal read as a unit direction (`separating::planar_axis`, `boolean/reduce.rs` `vertex_face_side`).
- **In-class candidate, not yet read to its consumer:** `crates/sweep/src/blend/battery.rs` `extent_of`. `points_diameter` of the rim's samples levers "what is read along the edge", the chain's G1 at a shared vertex (its caller's comment). The G1 is read at the vertex, whose reach can be shorter than the diameter. The verdict's direction is not yet read.
- **Not in class: a reach from the point the datum is read at.**
  - A departure's reach from its base or vertex: `link.rs` `Link::of`; `link/second_order.rs` `reach`; `bound_side.rs` `BoundSupport::lever` (a bound's chord from its base vertex).
  - The splitting folds, read from their own query point: `splitting/join.rs` `crossing_reach`, `splitting/order.rs` `sort_indices_by_point`, `splitting/containment.rs` `polygon_walk` and `extent_from`.
  - `ring_path.rs` `ruled_paths`, a cone ruling's lever from its base.
  - Read on PR 7294's first merge base and moved to the reach doors by PR 7228 since: `boolean/fate.rs` `leaving` and the division bounds, `boolean/overlap.rs`'s half-turn reach, `offset_together.rs`'s corner arms, and `offset_axial.rs`'s frame extent (now `ScopeRegion`, both bounds).
- **Not in class: a wedge reach from the edge's middle.** `wedge_reach.rs` and `pcurves/decision.rs` `edge_reach` read the faces' points from the edge's middle (the wedge levers this row excluded at the start).
- **Not classified here: a region read from a pivot.** Its pivot has to be checked against where the datum is read: `boolean/join.rs` (`:1488`, `:3208`, `:3225`, `:4238`), `boolean/section_cert.rs` (`:1247`, `:1314`, `:1393`), `boolean/trace.rs:357`, `geom-brep` `locus.rs:580`, `:615`, `intersect.rs:551`, `:2410`, `carrier_eq.rs:839`, `pair_section/torus.rs:147`, `pair_section/cones.rs` (`:180`, `:221`, `:459`, `:673`), and `props/curved.rs:6582`. Each names an apex, anchor, frame origin or foot. Most read a datum at that same point (a cone's pose readings from its apex), but this row has not checked each.

**Closed: `spline_crossings` has no arc arm.** It counts the meetings that `curve_pair` says cross, and levers nothing. What was found of the arm, while it was open:

The arc arm reads the arc's reach from the meeting (`√2` at a half turn's middle). Its old arm, the arc length (`π`), and the diameter (`2`) survive every `ring_path` row and the eight slow ring suites.

- **What is known.** No pose found reaches the crossing reading with those levers deciding differently:
  - The review's: a unit half turn met at its middle by a straight spline tilted out of its plane. `meet` escalates on `curve_pair_meet_stretch`: two in-band meetings `3.2·10⁻⁶` apart, before the crossing is read.
  - PR 7294's: the same half turn met in its plane by a cubic bent to the circle, `(1 − v²/2 + s·v + K·v³, v, 0)`, at `K` from 50 to 500 and `s` from `5·10⁻³` to `10⁻²`, under the band `(10⁻³, 10⁻²)`. `meet` escalates on `curve_pair_walk_pair_gap`, `curve_pair_meet_window` or `curve_pair_meet_stretch`, or says nothing.
  - The same cubic against a straight piece does reach the reading and decides cleanly. So what stops the arc is `meet`'s conic-against-spline reader, not the lever.
- **What is not excluded.** A pose whose curves match curvature well enough to pass the stretch and window rules, and still meet at a sine between `ε/(2r)` and `ε/(√2·r)`.
- **The bound swap is unkillable at a circle piece**: its cover is exact, so its two bounds are one.

**What a fix needs.** Every in-class caller has a point in hand (the foot, the root, the sample or the vertex), and the carrier and span that `edge_reach_bounds` (with `ExtentBall::of_cover_from` from above) reads. So no new door is needed in `geom-brep`. In `topo`, `cover::edge_reach_bounds` and `cover::piece_reach_bounds` serve the same purpose. Each caller's direction comes from its verdict:

- a definite sign takes the bound from below;
- a Zero acted on takes the bound from above;
- every sign takes both.

The differential needs re-taking per caller, as PR 7294 did for the router.

## Read against `main` at `093205aa3` (`oneround/reach-from-the-read-point`)

**Corrections to the lists above.**

- `curve_face/pose.rs` `line_cone_read`: the lead `A/|d|²` does not depend on where the quadratic is centred. What it moves the run by is still measured from the centre, the apex's foot, so the reach from the foot is its arm (exact on a line). Both its signs are acted on: Zero is `Lies` or `Parallel`, a definite sign goes on to divide by it.
- `census.rs` `parallel_reading`: a line's `edge_extent_inf` and `edge_extent_sup` are one value, its chord, so the lever is the shorter span's exact length and no bound is wrong. The sine has no point of its own. Its Zero claims the pair within the band over their overlap, which that length bounds from above. Its definite sign routes the pair to the crossing reading over the same length (`settle_in_band`'s argument). It is out of class, and is left with its doc saying so.
- `replace_face.rs` `corner_arm` and step-import's `root_on` hand their lever to one door, `offset_derive::analytic_root` (through `topo::root_along` for the import). Its graze is decided at every Newton iterate and at the root. Both consumers act on both signs: a decided graze is served (the corner stands on the other candidates; the import's vertex is left free). At an iterate, every reading short of Positive is a graze.
- The spline arm of the same corner root (`SectionLane::root`, `plane_spline_root`) hands the lever to `geom_brep::boundary_section`, which isolates the roots over the whole carrier. So the read point is made inside the lane, as in `certify.rs`'s and `edge_nurbs.rs`'s lanes.
- (a) `replace_face`'s two hand-offs to `derive_edge`, then to `offset_derive::section_of` and `section_closed`: every pose reading there is of a datum with no point of its own, a datum of the whole span.
  - These are `plane_plane`'s `offset_section_planes_parallel` (the cross product of two normals), the cone's coaxial guards (the axes' tilt) and the torus's axis fork. Each claim is over the old edge's whole span, so out of class.
  - The spline lanes `plane_wall_section` / `pair_section` size a domain and a tube by it (PR 7628's ground).
- (b) `sweep` `blend/battery.rs` `extent_of` is stored in `Link::arm_len` and was read by `chain_g1` at the shared vertex, where its Zero is acted on (the junction accepted G1). It was the bound from below where the one from above is owed, and a diameter where the reach from the vertex is owed.
  - `chain_turns` now reads each link's reach from the junction from above (`junction_arm`).
  - `cap_transverse`'s read of the stored field is left, as a record (`work/band/blend-battery-levers-a-chains-g1-from-below.md`).
- `trace.rs` `ray_crossings` (the whole-run door editor-core's trace marks read, `crates/editor-core/src/trace.rs`) levered every crossing's sense at the caller's scene `reach`, unsourced. That is the run from the ray's start: a bound from above where a definite passage is owed one from below. It is the same class as `ray_crossings_to`; PR 7661 converts it.
- (c) The "region read from a pivot" list. Each pivot is the read point, except `boolean/trace.rs` `ray_crossings_to`. Its crossing sense, read at each crossing, was levered from the ray's start over the whole run, so `circle_crossings_to` and `circle_crossings` (a pivot-free arc or circle ball radius) are the same shape. `props/curved.rs` is geom-brep's.

**Converted by this unit:** `line_cone_read`; `chain_turns`' G1 arm (`junction_arm`); `analytic_root` and its consumers' `Incident.extent`, whose analytic arm now carries the span; `IsoPiece::reach`; the `trace.rs` crossing readers (`ray_crossings`, `ray_crossings_to`, `circle_crossings_to`; the test-only `circle_crossings` is gone).

**Left, in class:**

- The spline lanes' per-sample levers, filed as `work/lever/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`, where the read point is made inside the lane from one lever handed in. These are `certify.rs`'s residual × NURBS lane, `edge_nurbs.rs`'s tube, `boundary_section` (`plane_spline_root`, `level_row`), and `contact_verify`'s tangent schedule (from above, sound but loose).
- Found by this unit's second sweep, on pivot-free region measures:
  - `curve_pair/pose.rs` `conic_conic`. `arm` is the larger of the two whole carriers' ball radii. It levers `polish::bound`'s basin at the polished pair, and only a Positive goes on. On a short arc the whole carrier's radius can pass the span's reach from the pair, so it is not a bound from below. The read point is made inside the polish.
  - `pair_section/spline_implicit.rs` `ray_at`. The end tangent's lead at a node, whose definite sign names the ray, is levered at `pose.ball().certified_diameter()`, a bound from above.
  - `PairSection.lever` on the spline arms (`spline_pair.rs` `section`, `spline_implicit.rs` `section_listing`): a net's ball radius, stored and read by topo `boolean/join.rs` `bool_join_foot_heading` at a site's foot. A record.
  - `pair_section/gap.rs` `Sweep.core_lever`: the whole core circle's radius, for a sine read at a sample of it. Sound from below (a whole circle reaches `2R` from each of its points), loose by up to 2.
  - Not settled: `chord_join.rs` `SectionCurve::lever` (the whole conic's ball radius, for the departure cosine at `p1`). It is sound if the claim is over the whole conic and not if it is over the chord's arc. Also `spline_implicit/sweep.rs`'s regular-cell slope: read over a cell, not at a point, but at a bound from above.
- `Reach::lever_from(pivot)` reads no pivot for a `Reach::Measured` or a `Reach::Face`: filed as `work/lever/reach-lever-from-reads-no-pivot-for-a-measured-or-face-reach.md`.
- Brought by main after this unit's base, found by value by its delta review. Neither is converted here:
  - `boolean/zip.rs` (about line 1158, main's `1ae0c82ff8`) is the one-vertex seam's sense: the cosine of the two leaving tangents at the vertex, levered at the ball radius of the outer curve's cover over its span. That lever is pivot-free. A Negative is acted on, so the lever is owed from below at the vertex. The site's own comment argues the direction for a whole period only, and says no row reaches a partial span.
  - `boolean/node.rs` (about lines 320, 339 and 404) is a second reader of the stored `PairSection.lever`, at a node:
    - `bool_node_ray`, whose Positive picks the ray;
    - `vtxfac::mint_node`, which is handed `held.lever()`.

    It is the same record as `join.rs`'s `bool_join_foot_heading` above.

## Closed (2026-12-01, PR 7661)

Part one. The sites that read a datum at one point and levered it at a span's diameter or chord now lever it at the span's reach from that point, read from below where a definite sign is claimed and from above for a Zero: the router's two levers, `spline_crossings`' three arms, the ring path's pieces, the trace's crossings on a ray and on an arc (`arc_reach`), the import's vertex root (on the chosen carrier over the printed edge's span), and the Newton root's graze, where a sine that is no number is now an unsupported root and a reach that is no number escalates.

What is left, each on its own row:

- part two, the spline lanes that lever each sample's transversality at the span's diameter: `spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter`;
- the sites named and not converted (`boolean::zip`'s one-vertex seam, `node.rs`'s second reader of `PairSection.lever`), listed in the section above;
- a crossing's sense on an arc is a definite sign levered at a chord from the crossing, which is the curved-edge class: `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray` and the fork on PR 7948.

---
id: the-links-cone-takes-the-departure-record
kind: unit
title: The link's gathered cone, tangent fan, horn and apex lobe take departures, not vectors scaled by a lever
status: closed
opened: 2026-11-30
priority: P1
cost: X
points: 16
parent: unsourced-levers-await-a-source
branch: oneround/link-departure
closed: 2026-12-18
pr: 8333
---


The link's unit of the departure records program (named "not this unit" in `a-sector-bound-is-a-departure-record-not-a-scaled-vector`'s brief). The link still takes a bound as one vector scaled by a lever: `topo::census`'s `departure` (the seam, named temporary there: the record's direction at the old lever, a line's chord or a curve's extent from below) feeds `TangentFan::Corner`'s `d0`/`d1` and `ApexLobe.ends`; `link::second_order::reach` reads a scaled vector's norm through the point door; `second_order::thorns`' `along(d, l)`; `link` `fan`'s rim at `reach · 1.01 / cos(π/8)`, hand-written slack.

**Wanted:** the gathered cone, the fan, the horn and the apex lobe take `topo::star::Departure` (a ray of the cone is a real point or a departure read at both bounds); the census seam `departure` is deleted.

## The unit (specified 2026-12-05)

Built on PR 7634's branch (`oneround/ev-sector-bound`, at `7202169fe5`, which holds `sector-departure`), with its PR against that branch. Letter H; a dual review, a concurrent pair. Reason: every touch analysis of the Boolean reads the link, the unit changes what each ray of its cone is levered at, and it builds on text Ev let go ahead unsure of its soundness (PR 7634: "it can go ahead and we'll see if the reviewers find any issues").

**The design** (ruled 2026-12-05 after the lane's read against the tree, below: two designers, three rounds; the first design, each ray read at both bounds of its own lever, does not bound readers that form positions out of several rays):

- **Two pictures, split by type.** A link of real points (`FaceSector::of_face`, `cleared`, the chord reading) stays as it is: its lengths are geometry, and `Link.ball`, `Link.reach`, `within`/`near` and `ArcReach`'s second reach are its alone. A cone of directions (the census tangent link with its horns and lobes, and the Boolean's `Cone::gathered`) holds unit directions and no points: nothing in it is a direction times a lever.
- **A bound ray keeps its departure** (a unit direction and its reach at both bounds; a line edge's far vertex is the same with an exact reach, and a reader that needs a real point takes it from the departure). A direction drawn in a wedge (a cut, a probe, a parity reference, where a parity arc meets a plane, a nappe's centre among its rulings) reads the wedge's far side along it: for `u = α·â + β·b̂` (`α, β ≥ 0`, the wedge's rays at reaches `l_a`, `l_b`) the extent `1/(α/l_a + β/l_b)`, the distance along `u` to the segment joining the two far points, bounded by all-below and all-above since it rises with each reach and `u` depends on neither (`geom_brep::LeverBounds::far_side`). The wedge mints the unit and its extent together, so no reader chooses an arm. A cut, as the end of a piece, stands at the wedge's far side along the cutting ray, whose own reach does not enter; a probe is the base's point on the chord between its ends' far points from below; a parity arc's meet is drawn among the arc's two ends, the far end carried to the near end's extent. A corner's turned rays past half a turn read at the lesser of its two bounds. A plane sector's arm is its corner's; a whole or half tangent plane's is the face's reach from the point, from below and from above; a sector with no bound from below refuses, and never falls back to a bound from above.
- **Each decision is an arm times a quantity of unit vectors** (or `arm²·bend/2` with its first-order residue at the same arm, one order down), the arm the lesser of the arms of the two things the decision compares, from the operands' types, never a parameter. A drawn direction's Zero is read as nonzero or refuse, never acted on.
- **One door.** `link::metric` stays the one place a link sign is decided; for a cone of directions its distances take unit vectors and an arm, and it reads at both bounds of the arm, with the `Reading`'s slack and residue at each, deciding only where they agree, through the one implementation of both-and-agree in `geom_brep`.
- **The tie.** A cone's sectors stand on their own apices, up to `Cone::tie` from `p`. The offset between two apices compared is a margin, charged as a slack (a definite sign holds over every point within it), the distance between the apices compared; a reach used at an apex other than the one it was read at widens by the distance between them (`geom_brep::EdgeReach::placed_at`); a ray's own reach never widens.
- **The shared readers are written once** (`pieces`, `place`, `misses`, `crossing`, `winds`, `reads_given`, `closes`, `material_round`, `rest::one_material`), generic over the picture, each picture supplying its primitives.
- **What goes, for cones of directions:** the census seam `departure`; the tangent fan's rim and its `1.01`; `second_order::reach` and `along`; `Link.ball`, `Link.reach` and `near` on a tangent link; `BoundSupport::point` as the cone's feed. `BoundSupport::Conic` carries the edge's reach at both bounds from `star::Departure::support`, so the Boolean's four sites (`sectors::fans`, `line_fans`, `vtxfac::cone_classes`, `recl::resolve_edge_edge`) hand the cone both bounds; `BoolSector`'s fields and part B's readers of the bound from below do not move.

**Not this unit:** part B (`the-bound-side-reading-takes-the-departure-record`: `bound_side::first_order_as`, `Behind::CurvedEdge.extent`, `conic_bend_side`); the three claim types of PR 8239 (nothing here mints or names them); the other records (`PlannedRun.order`, editor-core's carrier reach, `Leg::arm`, `SectionOval::extent`); the removal of `Lever::length`; the bare arms of `Margin::over_lever`; the deletion of the `unsourced` doors (a site that falls lowers its count). No door is added to `geom_core::running` and no formula moves into one (PR 8299).

**Cut in two (2026-12-05).** This unit is the census tangent link; the Boolean's four sites are `the-booleans-cones-take-the-direction-picture`. The cone's readers are made generic over the picture here, once: the picture of points stays for the real-point link (`FaceSector::of_face`, `cleared`, the chord reading), whose lengths are geometry, and the Boolean's `Cone::gathered` reads through the same readers on that picture until the second unit moves it. One reader set, two pictures, so nothing is kept in step by hand. Priced X at 16 points: every reader is re-derived over direction primitives and about 6k lines of rows and fuzz are re-fed, twice a hard row.

**Acceptance.** For the census tangent link, with its horns and lobes: no reader of a cone of directions forms a point from a lever or from two rays; each reader's lever is named in its doc as the lesser of its operands' arms; `Link.ball` and `Link.reach` do not exist for a cone of directions; the seam is gone; no site of the census tangent link reads one bound; the lever gates fall and rise nowhere. The Boolean's cones keep their verdicts, measured: a per-verdict differential of them, base against head, zero moves or each move named. The unit's own rows hold bodies the suite cannot tell apart (706 of 706 departures read the old lever equal to the record's reach on the base): a curved edge whose far distance from the vertex is short of its extent from below (the ellipse from its minor axis's end), a corner whose two reaches differ by 1e3 with a third direction read against the short one, and the ruling's two cubes; each red on the base or under a named mutant. Measured verdict by verdict (`TouchVerdict`, `Material`) against the base on f64 and `Interval` at 1e-9 and 1e-12 (the suite also at 1e-6), with decision counts by reader, under both lever functions (the lesser of the two operands'; the least of the whole cone), each's new refusals and new Zeros reported, and the body of two unit cubes touching at a corner, one with an edge of 1e-6 at that corner and a 1e-3 rad tilt between two other faces, at 1e-9, under both. Every verdict that moves is reported with its direction; **a class of valid bodies that newly refuses goes to Ev on the PR before it lands** (PR 7140).

## Read against the tree (2026-12-05)

Read by the implementer lane on `3685e22f6`, before any building. Findings only.

1. **Readers form positions out of several rays at once, each ray at its own lever.** A corner's fan (`link::corner_fan`) places its first ray at `apex + d0` (the seam's length for `d0`), its last at `apex + d1`, and its turned rays (quarter, half, three quarters) at the lesser of the two; the edge and inside fans and a cleared disc (`link::fan`) place a rim at the face cover's radius. Readers that combine them:
   - `Link::pieces`: a cut is `ray_meets(p, m, r, (a, b))`, the meet of the ray through `r` (any ray of the link) with a wedge's far side `a`–`b`, so it moves with the ratio of `a`'s and `b`'s levers, and with `r`'s.
   - `rest::sectors_material`: each piece's probe `c0.mid(c1)` (two cuts), the `ladder` probes `c0 + (c1 − c0)·t`, `Cone::winds(q, w)` between probes of two sectors at their own levers, and `near(q) = within(p, q, link.ball)`.
   - `Link::of`: `ball` is the least `to_segment(p, (a, b))` over every wedge, a far side's clearance of `p` (two levers per wedge); `reach` the farthest ray point.
   - `rest::slit`: a wedge's middle `a.mid(b)` placed against another sector.
   - `second_order::thorns`: `Cone::material_round(ray, rd)`, the horns' ray at their cycle's least arm read against the sectors at the sectors' own levers.
   With each departure known only within `[below, above]`, a distance read off such a position is linear in several independent levers, with coefficients of either sign: the picture with every ray at its bound from below and the picture with every ray at its bound from above do not bound it (its extremes lie at the mixed corners). `geom_brep::decide_at_lever` takes one lever, `decide_at_levers` two read together (below with below, above with above); neither covers these.
2. **Every one of these readings decides through `link::metric`** (`settle_as`, `sign_as`, `sign_over`, with a `Reading`: the slack over the tie, the charged first-order residue), whose docs call it the one door every verdict sign of the touch analysis comes through. `geom_brep::decide_at_lever_off` carries a gap but no slack and no charge. And a reader hands out a `Material` or a `TouchVerdict` out of a chain of decisions, not out of one margin.
3. **Readings already at one lever:** `rest::whole_nappes` and `rest::at_apex` (the least reach over every lobe's ends), `second_order::thorns`' polygon (the least reach over the cycle's horns), `second_order::cusp` (the lesser of its two departures). The face-tie fan's rim (`link::fan`, the edge and inside tangent fans and `FaceSector::cleared`) is a position sized from the face's cover, as the design says, not a departure.

## The generic reader's shape (the lane's plan, 2026-12-05)

The readers' primitives, as each picture supplies them (points: as today; directions: from `Dir`):

| reader's act today | point picture | direction picture |
|---|---|---|
| `Cone::side`, a probe's side of a sector's plane | `n·(q − p)` | `Dir::side`, the probe's arm |
| `wedge_side`, `ahead` (drawn in to the ray's point) | `within(p, x, |r − p|)` | `Dir::turn`, `Dir::ahead`, the lesser arm |
| a probe along a chord (`c0.mid(c1)`, `ladder`, `crossing`'s `at(t)`) | `q + (w − q)·t` | the direction of `(1 − t)·f₀q̂ + t·f₁ŵ`, `f` the ends' far sides from below, at the wedge's far side along it |
| where an arc meets a plane (`on_plane`, `ray_meets`) | the chord's point at `oq/(oq − ow)` | the same chord's point, the offsets the far points' from below in metres; refused unless the two are decided of opposite sign |
| `crossing`'s widened stretch `zero/(zero + ow)` | `ow` in metres | `ow` in metres, the far point's from below |
| `ArcReach` references (centroid `(a − p) + (b − p)`, bisector) | carried to `q`'s distance, or out to the ray's reach | the same two, carried to the probe's extent, or out at the greater of that and the wedge's shorter ray's: both reaches, as a point's, since a reference has an extent of its own |
| `ArcReach::clears_as` (the segment's clearance of `p`) | `to_segment` | `to_segment` of the two far points, at each bound |
| `Link::of`'s `ball` and `reach`; `rest::near` | as today | none: a tangent link confirms nothing "inside the ball", every reading already at its arm |

So the readers take a `Picture` (two impls: `Points`, `Directions`), and `Sector`'s wedges, `Cone`'s probes and `Link`'s cuts hold the picture's element type. `second_order` reads the tied ray's cut through the same `Dir` (its `reach` and `along` go: a horn cycle's ray reads at the least extent of its horns' ends, `Dir::lesser_of`). The census feeds `Dir::of_departure` at a corner and a face's reach from the point, from below and from above, for an edge's or an inside face's half or whole plane (refusing where there is no bound from below).

Order of the work: (1) the `Picture` trait and `Sector`/`Cone` generic over it, `Points` only, every verdict on the base unchanged (the suite and a per-verdict differential); (2) `Directions` and the census feed, `second_order` with it, the seam deleted; (3) the rows the suite cannot tell apart (an ellipse from its minor axis's end, a corner of reaches 1e3 apart with a third direction read against the short one, the two cubes); (4) the measurements of the acceptance.

## Open points (filed with the arm ruling, 2026-12-05; not built)

Each is a row of its own, so it outlives this one: `the-far-points-segment-is-a-faces-far-side-only-where-the-face-is-convex-at-the-corner`, `a-reflex-corners-turned-rays-read-at-the-lesser-bound`, `two-cuts-ordered-against-each-other-are-read-at-the-wedges-far-side`.

## Closed

Merged as PR 8333 on 2026-12-18 at 21:03:43Z (merge `ed3388a7af`), after
a concurrent pair's review, two dual delta reads and three fix passes; its
second-reviewer row is `docs/second-reviewer-log/rows/PR-8333.md`. What it
left: `the-booleans-cones-take-the-direction-picture` and the rest of the
departure-records programme on its parent row; PR 8972's decision 2
(`a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs`)
and `the-crossing-note-clears-on-a-stretch-that-misses-the-face`, both
opened on this merge; and U9 of the re-posing census
(`a-spans-projection-is-read-from-its-own-start-and-charges-nothing`),
dispatched on it.

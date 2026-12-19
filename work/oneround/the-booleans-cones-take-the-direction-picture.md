---
id: the-booleans-cones-take-the-direction-picture
kind: unit
title: The Boolean's gathered cones take the direction picture: its four sites hand the cone departures at both bounds
status: closed
opened: 2026-12-05
priority: P1
cost: H
branch: oneround/boolean-cones
pr: 9597
closed: 2026-12-19
---


The second half of the link's departure unit, cut from `the-links-cone-takes-the-departure-record` at the seam its lane named on 2026-12-05 (the orchestrator's ruling of that day, `work/oneround/log.md`). That unit makes the cone's readers generic over the picture and moves the census tangent link onto the picture of directions; the Boolean's `link::Cone::gathered` stays on the picture of points through the same readers, its verdicts unchanged. This unit moves it.

**What it builds.**

- **The Boolean's four sites feed the picture of directions**: `boolean::sectors::fans`, `boolean::sectors::line_fans`, `boolean::vtxfac::cone_classes` and `boolean::recl::resolve_edge_edge` hand the cone unit directions with their reaches at both bounds, never `BoundSupport::point` (a curved bound's tangent at its extent from below, a bisector at its arm, a line cone's opposite ray mirroring either). A line edge's far vertex is a departure with an exact reach; a bisector, a cut or a probe drawn in a wedge reads the wedge's far side along it, minted by the wedge (`Dir::drawn`, `geom_brep::LeverBounds::far_side`), as the census tangent link's do.
- **`BoundSupport::Conic` carries the edge's reach at both bounds**, minted where it is minted today, `star::Departure::support`, which holds the reach. Part B's readers (`bound_side`, the tie's witness) go on reading the bound from below off the same variant until part B converts them; `BoolSector`'s fields and their fixture sites do not move. The `Conic` change is this unit's, struck from part B's row (`the-bound-side-reading-takes-the-departure-record`).
- **Every production `Conic` is minted through `Departure::support`**, checked and said; any other route takes the reach there too. The `BoolSector`s `boolean/insert.rs` and `boolean/fate.rs` build with `BoundSupport::Extent` and `straight_bisector` are listed with what each length is, and what is not geometry is filed.
- **The tie stays as it is here** (`metric::Reading::tied`, twice the cone's tie as the slack): its two acts are their own unit after this one (`a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`). That this is sound without them (twice the tie over-charges, never under) is a claim this unit's review tests.
- **`reads_given`'s given sides** are the bound-side reading's at the bound's own reach: the Boolean's cone cannot be read at one lever.

**What the first unit leaves standing for it, by name:** `metric::Reading.own` (a point read where it is, not drawn in to a ray's point), which only the Boolean's cone sets and a cone of directions' readings ignore, to be read or retired when its cone moves; `link::Cone::gathered` and `link::Fan` on the picture of points (`Fan::rays` as `Point3`); `BoundSupport::point` as the gathered cone's feed; `BoundSupport::Conic { extent, .. }` holding the bound from below alone; `vtxfac::cone_classes`' `reach.point(p, dir)` for the bounds it reads against the cone.

**Acceptance.** No site of either cone reads one bound; the two-cubes body (two unit cubes touching at a corner, one with an edge of 1e-6 at that corner, a 1e-3 rad tilt between two other faces, ε 1e-9) is a row under both lever functions; `BoundSupport::point` feeds no cone; `Cone::gathered` holds no point drawn from a lever; the lever gates fall and rise nowhere. Measured verdict by verdict (`Material`, `SideCode`) against its base on f64 and `Interval` at 1e-9 and 1e-12 (the suite also at 1e-6), decision counts by reader, under both lever functions (the lesser of the two operands'; the least of the whole cone). `vtxfac::cone_classes`' `SideCode::On` is a published label (`EdgePieceClass`, read by editor-core as `class != Out`) and `recl` takes `On(k)` only where the bound-side reading gave Zero, so a move shows as a label flip or a refusal: both kinds reported. **A class of valid bodies that newly refuses goes to Ev on the PR before it lands** (PR 7140).

**Tier:** dual review (H: every touch analysis of the Boolean reads the gathered cone, and its labels are published to editor-core). Dispatched 2026-12-18 from main `c4c32f6860`; the lane first reads the row against today's tree (it dates from 2026-12-05).

## Closed

PR 9597 merged to main on 2026-12-19 (`e579735040`), on head `ab7af971e5`: the second-reviewer row, after fix pass 2 at `0be097f20d`. Two newly refusing classes are disclosed and pinned under PR 8299's word: an edge within about 1e-9 rad of a curved bound's tangent, and an arc past half a turn within an ε window of its tangent.

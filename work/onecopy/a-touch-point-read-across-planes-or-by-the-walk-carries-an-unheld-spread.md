---
id: a-touch-point-read-across-planes-or-by-the-walk-carries-an-unheld-spread
kind: issue
title: A touch point read across planes or by the walk carries an unheld spread
status: closed
opened: 2026-11-10
priority: P1
cost: H
closed: 2026-12-24
pr: 10371
branch: onecopy/walk-touch-spread
---

Found by the review of PR 6768 (`onecopy/touch-point-spread`), which holds the **coplanar** touches to the band (`work/onecopy/touch-point-spread.md`). Two more paths report a touch's one point, and nothing holds how far two readings of it can lie apart.

- **Across planes**: `crates/geom-brep/src/curve_pair/pose.rs` (~`:1450`, `:1466`), a `Pose::Tangent` placed by `Polish::closest`.
  - The polish's reach `m₋ ≈ 2(σ_w + e)/(s + √D)` (module docs, "The gap's lower bound") bounds where a pair within the band's escalation `e` can lie. It is no measure of where the reported pair stands: it is at least `e`, ten times the zero, whatever the pair, so holding it would refuse every meeting. (This row first asked for that.)
  - What a reading stands off is the closest pair of the spans, by the slack `σ_w` over the angle.
- **The walk**: `crates/geom-brep/src/curve_pair/walk.rs` (`floor`, `:349`). Its polished spline pairs near `geom_core::bisect::tangency_floor` (of `1/κ`) report one point of a stretch the floor stops subdividing, with no spread carried.

Readers that read the curves' tangents at the point rest on it: `ring_path::spline_crossings` (`crates/topo/src/ring_path.rs:1734`, which reads only walk touches and is the most direct victim), census pass 5′ `Declared::confine` (`census.rs:1307` → `cones_meet`/`corners_meet`) and the census's shared-interior witness probe (`census.rs:12355`). The boolean's curved pierce `held_on` is sound without a held spread: C5's stretch rule folds any vertex within the band of the arc into the same stretch (PR 6570's reader audit, 2026-11-16).

**Measurement method** (PR 6768's): a temporary log at each site of the spread the path can certify (here `m₋`, and the walk's floor stretch), beside the band's zero, over geom-brep, topo, sweep and editor-core's `ci` profile at default ε and 1e-12, counted per test. Then decide what escalates, and pin a case that reaches it inside the admission rule.

**Done when**: each path bounds how far its point lies from the closest pair of the spans, and holds twice that to the band (`EdgePairPose::TouchSpread`), escalating in the gap and refusing where nothing bounds it, and pins show a held and an escalating case at an admitted scale.

Not in scope: re-deciding crossing or side-ness from tangents at the point, which is layer 2: `work/ovoid/a-touchs-crossing-or-side-is-re-decided-from-tangents-at-its-one-point.md`.

## Closed (PR 10371)

Built on PR 10332's `MeetingKind::Undecided`. The derivation is in `crates/geom-brep/src/curve_pair/pose.rs`, "Where the closest pair is", and the pins are `curve_pair/placed_rows.rs`.

- **The walk** holds its meetings at no proved angle (`walk::placed`, on every way out of the meeting by `Found::placed`). A touch's arc proves no closest pair, so a touch of two splines across planes refuses, where two readings of it were answered up to `11` zeros apart.
- **A meeting not held is still a meeting.** `MeetRefusal::unplaced` says that it is there, and `found` lists only placed ones. A reader of contact (the loft's stacking door, check 9) reads both, and a reader of places (the census) reads `found` alone and pushes the refusal where it is empty.
- **Across planes**, only the touch of the other's plane is held. It is a crossing of the curves, and its bound passes the zero where the other is a thin ellipse met near its sharp vertex.
- **The curvature about a pair** is the smaller of two bounds, one from the carrier's least speed and one from the speed at the parameter (`PairWalkRead::SpeedNear`). With the first alone, the hold refused wide crossings on any spline that stops or nearly stops somewhere, a least speed proved but small included.
- **Left**: `a-crossing-read-beside-its-root-lies-past-the-band-from-it` (crossings at a proved angle), `a-slanted-pairs-meeting-at-no-proved-angle-is-not-held` and `a-crossing-at-a-splines-crease-refuses-on-its-spread`.

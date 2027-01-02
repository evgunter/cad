---
id: the-cone-ruled-ssi-tangency-gate-reads-the-region-and-marches-the-domain
kind: issue
title: ssi::cone_ruled_ssi gates on the section's tangency over the caller's region, then marches the whole domain, which the region need not hold
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P3
cost: E
branch: ssi/region-bounds-the-search
---

Filed by the tangent-ruling-clear lane's fix pass (PR 10545), which found this reader of the verdict list while it named the readers its change reaches.

## What

`crates/geom-brep/src/ssi.rs` `cone_ruled_ssi` (~4051) is the generic door's test vehicle for a cone pair, and only tests call it (`tests/cone_pair_section.rs` ~2522-2755). It decides the pose over the caller's `region`. For a cylinder or cone partner, it then gates on `cone_ruled(pose).tangency()` (~4082): a tangency refuses as `SsiError::PairTangent`, and past the gate `implicit_pair_r3` marches the whole `domain` (~4352).

Since PR 10545, a ruling touch stands among the section's verdicts only where the region reaches it (`PairSection::decided`; the cone arm's `held`). So a touch inside the domain but outside the region no longer refuses at the gate, and the march runs over the slab that holds it. Before that PR the gate refused every touch the sweep found, wherever it stood. The tests pass a ball of radius 5 about the origin and a cube of half-width 5 about it (`region()`, `domain()`), so the cube's corners stand outside the ball. No test puts a touch there: the probes over every `pair_section` and tangency row are green (PR 10545's body).

## Done when

The gate reads the touches over a ball holding the march's domain (for instance `ExtentBall::of_box` of the slab, with the pose decided over it), or the march runs over the region the gate read. A row puts a touch in the domain's corner, outside the region, and pins the refusal.

## Closed, 2026-12-26

`cone_ruled_ssi` is deleted. Only tests called it, and only for its
refusals, which the section value's own rows read. The carry marches a
cone pair in the region its pose was decided over.

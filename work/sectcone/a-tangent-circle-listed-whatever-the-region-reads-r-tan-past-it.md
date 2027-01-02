---
id: a-tangent-circle-listed-whatever-the-region-reads-r-tan-past-it
kind: issue
title: A tangent circle an arm lists whatever the region reads R-tan where the region does not reach it
status: closed
opened: 2026-12-24
priority: P2
cost: E
branch: sectcone/tangent-circle-clear
pr: 10843
closed: 2026-12-27
---


Filed by the tangent-ruling-clear lane (`sectcone/tangent-ruling-clear`), the remainder of `a-tangent-ruling-clear-of-the-region-keeps-its-tangency`.

## What

That item's arms list their tangent locus over the region, and now keep the tangency only where the region reaches it (`PairSection::decided`). Some arms list a tangent circle (or a loop through a tangent node) whatever the region, with its tangency among the verdicts:

- a sphere or a torus on a cone's axis, through its door: `crates/geom-brep/src/pair_section/door_value.rs`, `coaxial` (~157), lists every circle, the tangent one with `ClassCarrier::Tangent` (~215), and reads the partner's ball, never the region ("Every circle lies on the bounded side, so all are listed whatever the region", the module docs);
- plane × torus: `crates/geom-brep/src/pair_section/plane_torus.rs` (~527, `PlaneTorusSection::TangentCircle`), and the torus pairs' tangent parallels (`torus.rs` ~577): the torus arms read no region at all (SECTTORUS ground);
- cone × torus apart and tangent: `crates/geom-brep/src/pair_section/cone_torus.rs`, `cone_torus` (~501, `KtStance::Apart(TorusGap::Tangent { .. })`), lists `torus::tangent_component` (`torus.rs` ~547) whatever the region, `pose.tangency()` among the verdicts (~507);
- cylinder × sphere, read over the sphere's own ball and never the region: `crates/geom-brep/src/pair_section.rs`, `cylinder_sphere` (~2122). The coaxial sphere whose radius is the wall's lists its one tangent circle (`CsStance::Coaxial`, `Sign::Zero`, ~2156, `ClassCarrier::Tangent`), and the off-axis sphere through the far ruling lists its figure-eight loop with no carrier (`(Sign::Positive, Some(Sign::Zero))`, ~2206-2219, `NoCarrier::Tangent`); both keep `pose.tangency()` (`WallReach`, `FarReach`) among the verdicts (~2225).

The guard (`crates/topo/src/boolean/section_cert.rs`, `of_pair_section`, ~1755) reads a tangency beside a listed loop that is neither crossed nor cut as R-tan, so a pair whose tangent circle lies past every face the operation holds refuses as tangent where it cannot meet inside the region. A touch point listed whatever the region (cylinder × sphere, plane or sphere × sphere, and a cone × sphere's closed-form touch, `cones.rs` ~1071) is read as a `Touch`, which clears where its point is out of a face and the pair is not evented, so it is not this row.

## Done when

Each such arm lists a tangent circle the region is decided clear of nowhere and drops its tangency with it, as the ruling arms do, or the guard reads it as apart; a row pins each arm, both operand orders, at ε 1e-6, 1e-9 and 1e-12. The door's reading of its bounded side's ball for its rows stays as it is; only the listing reads the region.

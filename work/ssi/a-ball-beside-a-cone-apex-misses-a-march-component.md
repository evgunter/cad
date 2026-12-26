---
id: a-ball-beside-a-cone-apex-misses-a-march-component
kind: issue
title: a small ball whose circle passes 1e-6 from a cone's apex trips march_cone_ruled's coverage assertion
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Found by TESSLANE's near-pole unit (branch `tesslane/near-pole-circle`), on its way to a mesh row; outside its fence.

**Pose.** A cone of base radius 1.2 and half angle 30° about `y` (apex `(0, 1.2/tan 30°, 0)`), and a ball of radius 0.05 centred `0.05 + d` from the apex down a meridian turned 0.7 about `y` off the seam, so the two meet in a circle passing about `d` from the apex. `topo::boolean::union(cone, ball)` builds at `d` = 1e-2 … 1e-5. At `d = 1e-6` it panics in the debug-assertions build (`cargo nextest run --release -p mesh`, whose profile keeps them on):

```
panicked at crates/geom-brep/src/ssi.rs:3742:9:
the ruling angle's cells Err([4.804547669906882, 4.804571638356693]) hold meetings inside the ball
the march ends at and in no found branch's tube: the count missed a component, or a tube is not its branch's
```

That is `ssi::march_cone_ruled`'s coverage check (DESIGN's error taxonomy, row 5). A release build without debug assertions would not check it, so the boolean may return a section missing a component near the apex.

**Reproduce.** `mesh`'s `chords::tests::near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks` builds the pose; change its `count(1e-5)` to `count(1e-6)`.

**Not measured.** Whether the missed cells hold a real branch (a second arc near the apex) or the tube's width near the apex is under-read; and at which `d` it starts.

**At ε 10⁻⁶, nearer and farther** (PR 8331's ε rows, 2026-12-05; `mesh`'s `chords::tests::near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks`, its cone and ball at `d` from the apex): the union refuses `GermSectionUnbuilt { a_kind: Cone, b_kind: Sphere, why: Carry(March(TubeStraddles { verdict: Zero(.. margin 0.0 ..), band: { zero: 1e-6, escalate: 1e-5 }, boxes: 164 })) }` at `d` of 10⁻², 10⁻³ and 10⁻⁴, builds at 3·10⁻², 2·10⁻² and 5·10⁻³, and refuses `VertexNearConeAxis` at 10⁻⁵ (inside the band, the expected answer). At ε 10⁻⁹ and 10⁻¹² every one of those builds. A straddle decided at a margin of exactly 0.0 at 10⁻² is far outside any distance the band reads; the row stands down at ε 10⁻⁶ pinned to that refusal at `d = 10⁻²`.

**At ε 10⁻⁶, measured again** (TESSLANE, 2026-12-15, main at `14916f859e`, opt-2 test build): the union builds and meshes at `d = 10⁻²`; it refuses `GermSectionUnbuilt { .. why: Carry(March(Escalated { decision: ClosureReturn, .. predicate: Some("ssi_closure_return") })) }` at 10⁻³ and 10⁻⁴ (margins 6.1·10⁻⁶ and −5.7·10⁻⁶), `VertexNearConeAxis` at 10⁻⁵, and `Escalated { decision: Coincidence(VertexOnCurvedFace, Moot), .. }` at 10⁻⁶. The `TubeStraddles` refusal above no longer appears at any of these. At the default ε, `d = 10⁻⁶` still panics in `march_cone_ruled`'s coverage check (`crates/geom-brep/src/ssi.rs`, about line 3785). The mesh row now reads `d = 10⁻²` at ε 10⁻⁶ and pins `d = 10⁻⁵` to `VertexNearConeAxis`.

**Stale since PR 9518** (2026-12-17): those `ClosureReturn` escalations read how far a sample fell from the seed, and no such margin decides a return any more. The return is now read where the trace crosses the plane through its seed (`ssi::march`'s `meeting`), and escalates only where another strand passes the seed within the band. What the poses at 10⁻³ and 10⁻⁴ do now is not re-measured.

**2026-12-24 (tracker clean-up): banded P2.** A real pose at the default epsilon panics, or in a release build may lose a component of the section, but only with the circle 1e-6 from the apex.

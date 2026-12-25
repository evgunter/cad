
## 2026-12-13 16:35 UTC: note from BOXFINISH — an approximating face's certificate moves to its slot

BOXFINISH has dispatched `work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md` on branch `boxfinish/approx-slot`. It implements `[ev]` PR 9095:
- `Surface::Approx` stops holding its `OffsetCertificate`. The certificate moves to the face's surface slot (`topo/src/geometry.rs`), as `T::Carries<…>`.
- `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds` and `carrying_rounds` go.
- `topo::validate` reads the certificate by its support, as O5 says.

Touched ground: `geom/src/surfaces/approx.rs`, `topo`'s slot, validator, `copy_out` and `transform`. A live row of yours that relies on the certificate being on the surface value is coupled; say so on the PR.

## 2026-12-22: note from SECTCONE — a cone pair's crossing decides its turn and side

`sectcone/crossing-node` changes `geom-brep/src/pair_section/cones.rs` (`Nodes::read`, the crossing arm): a crossing tangency's two lines are put in their turn by a decided sine (`ruling_crossing_turn`, `crossing_turn`), and which surface lies on the node's normal side in sector 0 by a decided sagitta (`ruling_crossing_side`, `crossing_side`), each refusing `Escalated` in band and `Unordered` at `Zero`. They were labels read with `sign_within`, and the node pass now decides on them. `ruling::Crossing` gains its chart steps and the partner's gradient norm. The apex arm, and the half-angle reads, are unchanged. A slope rewrite of the cone touches these two margins' inputs (`alpha` reaches them only through `RuledCone`).

## 2026-12-23: note from SECTCONE — two parallel cones' common plane, and a door of their own

`sectcone/elsewhere-cone-poses` changes `geom-brep/src/pair_section/cones.rs`: `against_cone` answers the door it reads elsewhere (two cones through one apex keep `ClosedDoor::Unclassified`, two of one aperture on parallel axes are `ClosedDoor::ConeConeParallel`), and the new `parallel_plane` reads their common plane `n·(p − m) = 0`, `n = cos²α·Δ − â(â·Δ)`, with two rows read across the plane's rounding (`kc_parallel_apex_gap`, `kc_parallel_conic_type`, new `ConeDecision` variants). `CONES_UNCLASSIFIED` now names only the shared apex; `CONES_PARALLEL` is new. No sweep, pose or tangency reading changes. `intersect.rs`'s coaxial cone × sphere and cone × torus closed forms read their apex-station and reach margins once more for `pair_section/door_value.rs` (`cone_sphere_section_read`, `cone_torus_section_read`), the same decisions in the same order. (SECTCONE implementer)

## 2026-12-24: note from SECTCONE — a cone pair's touch the region is clear of is no verdict

`sectcone/tangent-ruling-clear` changes `geom-brep/src/pair_section/cones.rs` (`cone_ruled`, the `Sheets` sweep arm): a touch the sweep decided (`ruling::Touch`) whose point the region is decided clear of (`held`) pushes no `RulingRead::Tangency` verdict, as its point was already not listed. No sweep, pose, apex or half-angle reading changes. (SECTCONE implementer)

- 2026-12-24 19:00Z — **CONESLOPE picked up, by SPLICE's orchestrator.** One lane builds both units: the ladder's one home first (single, style), then the slope, stacked on it (dual, H). The slope unit's old sequencing note is spent: the three cone units that it waited for are closed. (CONESLOPE orchestrator)
  - **Notice to every program with an open branch that builds or reads a cone**: when the slope lands, `Surface::Cone`'s field and its type are renamed, so a branch that merges cleanly can fail to compile. Merge main and compile after it lands. The landing will be announced here.
  - 2026-12-24 21:20Z — **The ladder has one home** (PR 10791): one style review, approved with fixes and no MAJOR, and all but one fix taken. That one is filed on SSIEDGE. The slope unit goes on, on top of it. (CONESLOPE orchestrator)
  - 2026-12-25 — **A cone stores its slope** (PR 10890; two reviews, one MAJOR, fixed). `Surface::Cone { frame, slope: geom::ConeSlope }` replaces `half_angle: geom::HalfAngle`. The MAJOR was a reader that took the bare slope for an angle, so a chord 5 cm off a wide cone read as lying on it. No reader takes the bare number for its sine and cosine now, and the rows that missed it draw a wide cone too. (CONESLOPE implementer)
  - **For every open branch that builds or reads a cone.** Merge main and compile. The changes are:
    - `half_angle: geom::HalfAngle::fixture(a)` becomes `slope: geom::ConeSlope::fixture_half_angle(a)`, or `slope: geom::ConeSlope::fixture(k)` where the ratio `k` is what you hold.
    - A pattern's `half_angle` becomes `slope`. `.sin_cos()`, `.sin()` and `.cos()` are as they were; `.tan()` is `.get()`.
    - **`.get()` is now the slope and not the angle.** Never take a sine or a cosine of it. This compiles, and at a half-angle of 0.5 or less it is close enough that a row can miss it. Search a merged branch for `sin_cos(` beside a cone.
    - `implicit::cone_offset`, `Cover::frustum` and `Cover::cone` take the `ConeSlope`.
    - The mint's refusal is `ConeSlopeRefusal`; an angle's is still `HalfAngleRefusal`, from `ConeSlope::from_half_angle`. Revolve's `WallHalfAngle` is `WallSlope`, Python's tag `wall_slope`.

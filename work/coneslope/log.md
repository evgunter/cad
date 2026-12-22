
## 2026-12-13 16:35 UTC: note from BOXFINISH — an approximating face's certificate moves to its slot

BOXFINISH has dispatched `work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md` on branch `boxfinish/approx-slot`. It implements `[ev]` PR 9095:
- `Surface::Approx` stops holding its `OffsetCertificate`. The certificate moves to the face's surface slot (`topo/src/geometry.rs`), as `T::Carries<…>`.
- `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds` and `carrying_rounds` go.
- `topo::validate` reads the certificate by its support, as O5 says.

Touched ground: `geom/src/surfaces/approx.rs`, `topo`'s slot, validator, `copy_out` and `transform`. A live row of yours that relies on the certificate being on the surface value is coupled; say so on the PR.

## 2026-12-22: note from SECTCONE — a cone pair's crossing decides its turn and side

`sectcone/crossing-node` changes `geom-brep/src/pair_section/cones.rs` (`Nodes::read`, the crossing arm): a crossing tangency's two lines are put in their turn by a decided sine (`ruling_crossing_turn`, `crossing_turn`), and which surface lies on the node's normal side in sector 0 by a decided sagitta (`ruling_crossing_side`, `crossing_side`), each refusing `Escalated` in band and `Unordered` at `Zero`. They were labels read with `sign_within`, and the node pass now decides on them. `ruling::Crossing` gains its chart steps and the partner's gradient norm. The apex arm, and the half-angle reads, are unchanged. A slope rewrite of the cone touches these two margins' inputs (`alpha` reaches them only through `RuledCone`).

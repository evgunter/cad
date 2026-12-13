
## 2026-12-13 16:35 UTC: note from BOXFINISH — an approximating face's certificate moves to its slot

BOXFINISH has dispatched `work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md` on branch `boxfinish/approx-slot`. It implements `[ev]` PR 9095:
- `Surface::Approx` stops holding its `OffsetCertificate`. The certificate moves to the face's surface slot (`topo/src/geometry.rs`), as `T::Carries<…>`.
- `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds` and `carrying_rounds` go.
- `topo::validate` reads the certificate by its support, as O5 says.

Touched ground: `geom/src/surfaces/approx.rs`, `topo`'s slot, validator, `copy_out` and `transform`. A live row of yours that relies on the certificate being on the surface value is coupled; say so on the PR.

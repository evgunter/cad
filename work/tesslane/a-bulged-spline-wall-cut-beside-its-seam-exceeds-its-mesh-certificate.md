---
id: a-bulged-spline-wall-cut-beside-its-seam-exceeds-its-mesh-certificate
kind: issue
title: A bulged closed spline wall cut 1e-3 beside its seam builds and does not mesh to 0.02: its certificate bound is 0.345
status: open
opened: 2026-12-26
priority: P2
---

Found by SECTARMS's drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`, on main at `9c4e2be5cbd`.

The solid is `topo::test_support::barrel_solid(&barrel(1.0, 0.0), (0.0, 0.5),
tol)`, the seam at y = 0 on the +x side; `topo::subtract` of the half space
through (0, 1e-3, 0.5) with normal +y. The cut runs beside the seam, so one
face keeps a strip about 1e-3 wide past it. The body builds with the right
volume at 1e-6, 1e-9 and 1.37e-12. `mesh::tessellate(&body, 0.02, tol)`:

`CertificateExceeded { face, bound: 0.3450362952623865, requested: 0.02 }`,

the same bound at 1e-6 and 1e-9. The wall parted at (0.05, 0.95) does the
same. The straight wall (`straight_barrel()`), cut alike, meshes.

Done when the body meshes to 0.02.

---
id: an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support
kind: issue
title: an approximating face's certificate sits on its slot and the finish reads it by its support
status: closed
opened: 2026-12-13
priority: P1
cost: H
refs: [9095]
branch: boxfinish/approx-slot
closed: 2026-12-14
pr: 9197
---


## The finding

An approximating surface (`Surface::Approx`, `geom/src/surfaces/approx.rs`)
holds its `OffsetCertificate` as a private field. Three things follow
from the certificate living in a geometry value.

- **The finish does not do what OFFSET-DESIGN O5 says.** O5 (rewritten
  by PR 7182 on Ev's ruling) reads a certificate by its support, "per
  face as per edge". `topo::validate`'s approximating-face arm calls
  `OffsetFitLane::recertify` on every call with no comparison first,
  and its comment states the rule PR 7182 replaced ("recomputed … on
  EVERY call, and the stored certificate is not read"). The unit that
  built PR 7182's rule (`work/sect/a-certificate-is-read-by-its-support`,
  closed, PR 7193) covered edges and loci.
- **A surface cannot cross scalars as itself.** The inherent
  `ApproxSurface::map_scalar` carries the certificate to another
  scalar, where nobody earned it; the copy-out drops it and needs a
  second type (`SurfaceImage`) for this one variant, and earns it again
  in a special arm (`copy_out`'s `approx_earned`).
- **A carry is dressed as a certification.** `topo::transform::map_approx`
  moves a face by `ApproxSurface::certify(spec, |_, _, _| Ok(certificate))`,
  a constant certifier. `OffsetCertificate::rounds` and
  `carrying_rounds` exist to stamp a count through the copy-out; the
  count is not a function of the support.

## The final state (both designers, `[ev]` PR 9095)

- `Surface` is geometry in every variant: an approximating surface is
  its description, fit and window.
- The certificate sits on the face's surface slot (`topo/src/geometry.rs`),
  `T::Carries<…>`, so it is empty at a dual by type.
- The slot's cases are private. Three constructors: one certifies (the
  spec and a certifier in), one carries a slot under an isometry, one
  takes a plain surface and refuses the approximating kind.
- The finish reads the slot's certificate where the face's support is
  bit-identical and derives it where a door replaced the surface. A
  gather reads each member's.
- `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds`
  and `carrying_rounds` go; `copy_out`'s `approx_earned` stays as the
  base's earning.

## Notes for the build

- The carry under an isometry inherits the rounding-scale under-claim
  filed in
  `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`.
- Doors that put an approximating surface on a slot today:
  `topo::replace_face`'s offset mint, `topo::copy_out`'s `approx_earned`,
  `topo::transform::map_approx`. Not traced by either designer: every
  door that copies a `Surface` from an operand's slot into a new body
  (Boolean face moves, the `⊔` graft, Euler face inserts).
- Ground: `geom/src/surfaces/approx.rs` is coneslope's and onecopy's;
  the validator and the slot are topo's. Notes go on their logs at
  dispatch.
- Ev approved the ratified wording of DESIGN `[surfaces]` and O2 in
  `[ev]` PR 9095 (2026-12-13, "sounds good!").

## Closed (2026-12-14, PR 9197)

**How a slot is written and read.**
- An approximating face's certificate sits on its `SurfaceSlot` beside the support it was derived on. The finish reads it where the slot's surface is that support (`Arc::ptr_eq`) at the classification's band, and derives it everywhere else.
- A slot is written three ways: `plain` (which refuses Approx), `certify` (the kernel's `OffsetFitLane`, with the closure form `pub(crate) certify_by`), and `carried`.
- `carried` keeps the image Arc where the map leaves every stored number bit-identical (`ApproxSurface::same_values`), so a carry by the identity reads, as O5 says.
- A test stages a stale certificate only through `SurfaceSlot::stale_for_tests`. Forged certificates come only from `forged_for_tests`, which is `cfg(test | test-support)`.

**What the type now enforces.**
- The certified case holds `Arc<ApproxSurface>`, and its `Surface` is a private cache.
- The offset mint hands back a `Described` (plain | approx, never pending), so no reader has an impossible arm.
- An exact offset of an approximating surface is refused as `ApproxNesting`.

**What was deleted.** `SurfaceImage`, `ApproxSurface::map_scalar`, `rounds`/`carrying_rounds`, the certificate's own classification, and `CertifiedOffset` outside test-support.

**Left, and filed:** `NurbsCurve3::same_content` compares by value, while `Surface::same_content_by` compares by address: one name, two meanings across curve and surface (`work/boxfinish/same-content-means-by-value-on-a-curve-and-by-address-on-a-surface.md`).

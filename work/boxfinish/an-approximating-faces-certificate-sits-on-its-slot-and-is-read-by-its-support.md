---
id: an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support
kind: issue
title: an approximating face's certificate sits on its slot and the finish reads it by its support
status: dispatched
opened: 2026-12-13
priority: P1
cost: H
refs: [9095]
branch: boxfinish/approx-slot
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

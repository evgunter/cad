---
id: a-marched-sections-edge-on-a-cone-is-proved-again
kind: issue
title: An edge cut from a marched section on a cone is proved again, since the march's limb 2 reads the double cone and the edge's one nappe
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Left by the build of
`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`,
and disclosed at O5 (`crates/geom-brep/README.md`).

A march proves limb 2 against a cone's quadratic form, which is zero on
both nappes. The edge door proves it against the one nappe the edge's face
lies on (`crate::within_band`), which is the nearer claim: a carrier can
lie within the band of the double cone, close to the apex, and not of the
nappe. So `LocusCertificate::covers`
(`crates/geom-brep/src/locus_certificate.rs`, `reads_both_nappes`) answers
no for a search's certificate whose pair holds a cone, and each chord of
such a component is proved at its door over its own span. An edge that a
door proved on its nappe is read by its split children and copies like
any other.

It costs time, and a chord can stop where the march did not, at a limit
of the kernel.

**The fix proposed**: the carry knows which nappe each component lies on
(`SectionComponent`), so it can ask limb 2 of that nappe once, over the
whole component, and hold a certificate that says so. Then the exception
goes.

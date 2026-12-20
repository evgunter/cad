---
id: a-filleted-boxs-contact-edge-escalates-its-tangent-hull-over-a-box-of-width
kind: issue
title: A box filleted on its four vertical edges refuses at Sym<Interval> over a box of width: its contact edge's TangentHull escalates
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [a-faces-loop-reads-each-joint-off-the-body]
---

Filed by FACELOOP U1 (`faceloop/joint-off-the-body`), whose lane rows
read a filleted box's top at every lane and could not read it at this
one.

**The witness.** A box `w × h × d` (`2 × 1.5 × 1`, each a free length
of tolerance `Uniform ±1e-9`), extruded from a `Rectangle`, with its
four vertical edges (`RoleSeg::LateralEdge`) filleted at `0.2`
(`crates/editor-core/tests/a_faces_loop_reads_each_joint_off_the_body.rs`,
`a_filleted_box`). It builds at `f64`, at `Interval` and in the door's
replay (`coincide::with_replay_session`, `Sym<f64>`, every variable a
symbol). At `Sym<Interval>` over the analyzed box
(`analysis::analyzed_box`, the box the bore pin
`a_bore_taken_alone_is_smooth_at_its_seams_interval` reads over), the
fillet node refuses:

```
Blend { verb: Fillet, error: Op { site: "surgery contact edge",
  source: DescriptionUncertified { edge: Keyed(EdgeKey(37v1)),
    error: Escalated { check: TangentHull, sample: 4294967295,
      cause: Indeterminate { margin: MarginDiag(Enclosure {
        lo: -2.0000011671814674e-9, ... }) ... } } } } }
```

With the fillet radius a free length too (same tolerance) the margin is
`[-8.0e-9, 8.0e-9]`. So the contact edge's tangency certificate
(`geom_brep::CertCheck::TangentHull`, "the touch's between-samples
bound", `crates/geom-brep/src/certify.rs`) reads an enclosure about as
wide as the box over a tangency that holds at every point of it: the
wall and the blend share their normal along the contact by
construction. It refuses at the blend's surgery, before any at-rest
check. Not diagnosed: whether the hull loses the box's dependencies or
is levered so it cannot shrink below the box's width.

**Neighbours, not this.** `a_fillets_spine_token_reads_alike_at_every_scalar`
pins the lantern's fillet over a box on its radius refusing at the same
site on another check (`pcurve_map_residual`). Neither row covers a
planar wall's contact.

**What a fix has to supply**: the contact edge certified over the box
(its tangency read where it is an identity, or its hull's enclosure
kept to the box's own width under the tolerance), or a typed reason
the box lane cannot fillet; then FACELOOP's filleted-box row reads the
top over the box too.

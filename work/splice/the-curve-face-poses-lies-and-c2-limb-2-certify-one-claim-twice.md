---
id: the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice
kind: issue
title: curve_face::pose's Lies rungs and C2 limb 2 (pcurve_cache::limb2_offset_sup) are two independent instruments for one claim, a carrier lying within the band of an analytic surface
status: closed
opened: 2026-11-29
priority: P1
cost: M
refs: [a-torus-meridian-rims-span-bound-is-wider-than-the-band, a-villarceau-circle-lying-on-a-torus-is-unsettled]
branch: splice/pose-lies-reads-limb2
pr: 7923
closed: 2026-12-02
---


Filed by the TANG orchestrator from the two designers on `a-torus-meridian-rims-span-bound-is-wider-than-the-band` (2026-11-29), who both read the code and agree on this.

## Finding

Two readers answer "every point of this carrier over the span is within the band of this analytic surface", and neither calls the other (nothing under `crates/geom-brep/src/curve_face/` reads `pcurve_cache::limb2_offset_sup` or `analytic_edge_limbs`):

- `geom_brep::curve_face::pose`'s `Pose::Lies` is a set of closed-form rungs per kind pair (the coaxial constant residual; the meridian rung `meridian_deviation`, PR 4343; the plane offset; the constant composite). Where no rung fits it can only rule `Lies` out from sampled residuals (`not_lies`), never answer it, so a Villarceau circle escalates (`work/germ/a-villarceau-circle-lying-on-a-torus-is-unsettled.md`) and an ellipse can never be decided to lie on a surface.
- C2 limb 2 (`crates/geom-brep/README.md`; `pcurve_cache::limb2_offset_sup`) is the general reader: the surface's implicit composed with the carrier, enclosed as one composite, converted to metres per span by a lever. A designer's probe (rings 5 and 1.1, tube 0.06, f64) had it certify a torus meridian against torus, sphere and cylinder, a Villarceau circle against its bitangent plane, and a coaxial control, and rule out a meridian lifted 1e-7.

Two implementations of one logic (P1, `work/README.md` Priority). The designers' coherent end state: the pose's general `Lies` reads limb 2 (or the shared composite), with its closed-form rungs kept only as fast paths where they are better conditioned (the meridian rung in lengths holds on thin rings at ε 1e-12, where limb 2 refuses `KernelLimit`). That would also settle the Villarceau row.

## Measured (2026-11-30, `splice/pose-lies-reads-limb2`, on main a06abe3f3)

Evidence: `crates/geom-brep/src/curve_face/lies_limb2_probe.rs` (ignored rows; its header has the run command). Limb 2 is read at the carrier locus, the double cone, as a pose is a carrier reading.

- **The Villarceau escalation reproduces.** A Villarceau circle reads `InBand(NotLies)` from `pose` at every ring tried (R/r = 5/0.06, 1.1/0.06, 2/0.7, 1/0.3, from 2e-5 m to 450 m, placed up to 1.5 km out), at f64 and Interval. Limb 2 certifies it except where the ring is thin or large at ε 1e-12: there it refuses `KernelLimit` at f64 and `Stalled` at Interval. The designers' probe reproduces too: the meridian against torus, sphere and cylinder, the Villarceau circle against its bitangent plane and the coaxial latitude clear, and a meridian lifted 1e-7 (or 100ε) is the measured miss.
- **Rungs better conditioned than limb 2** (the rung answers `Lies` at ε 1e-12; limb 2 refuses):
  - the torus coaxial constant: R 5, r 0.06; R 200, r 60; and at a 1 km placement;
  - the torus meridian: R 5, r 0.06; R 200, r 60;
  - the first-harmonic coaxial constant: a tilted great circle on a 200 m sphere, and both circles on a 450 m sphere;
  - the plane × conic offset: a 450 m circle placed at (500, −500, 500), at Interval.
- **Rungs with no such row:** the line-in-plane offset, the cylinder ruling's offset and the cone generator's reach. Limb 2 answers wherever they do. Limb 2 is better than the rungs on several rows (it answers, the rung refuses): the cone generator's lead at Interval on 200–450 m cones, the cone and cylinder rims' noise meters on large or far rims, and the meridian rung on a unit ring placed at (600, −400, 300) at 1e-12.
- **Cost.** Limb 2's miss on an ordinary circle or ellipse crossing a torus takes 10–20 ms. The pose that rules `Lies` out by `not_lies` takes 20–40 µs, about 500× less. Limb 2 clears a lying conic in 0.4–12 ms (f64), and refuses a thin ring at 1e-12 in up to 0.95 s.
- **Where the build stops.** `pose` is `T: Decide`, and limb 2 needs a certifying scalar (`Bounds + CertifiedEnclosure`). The pose runs at `Dual64`: `topo::split` on a `Replay<Dual64>` (`crates/topo/tests/split_operand_gate.rs`) reaches `reduce` and then `curve_face::pose`. A dual does not certify (DL1, `geom_core::CertifiedEnclosure`; `AtRestPolicy for Dual` names no certifying door). Tightening `pose`'s bound ripples through 77 files and into topo's `AtRestPolicy` generics, and breaks the dual replay. So how the pose reaches limb 2 at a scalar that cannot certify is a contract choice, and it is not taken here.

## Closed (2026-12-02, PR 7923)

Built to Ev's ruling on PR 7898. `geom_brep::within_band::read` is the one within-band reader. Its stages run in this order: closed forms, each one `*_as` function shared with the pose; a measured miss at five points, which proves only *off*; then limb 2. It answers `BandReading::{Within, Off}` or `BandRefusal::{Gap, Limit}`, with no `T`.

Every `Lies` comes from the reader: `not_lies`/`PoseRung::NotLies` and slit's Villarceau certificate are gone. A kernel limit is `PoseRefusal::KernelLimit`, never `InBand`. The edge certificate's limbs and the tangent witness read the same reader.

Every scalar reaches it through the sealed `ScalarLanes` trait, whose one method is typed at the value channel. A dual forwards to its base, and a row shows the same answer and decision trail at `Dual64` and `f64`.

**The kept closed forms**, each pinned by rows that go red without it, and with SHELL's thin-torus conditioning row as the gate for retiring them:
- sphere-first;
- coaxial;
- meridian;
- plane × conic;
- the quadric Lane arm, which five 1e-12 box and reach rows need because limb 2 refuses `KernelLimit` on a cylinder's circular edge.

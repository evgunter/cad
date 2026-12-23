---
id: every-smooth-seam-at-a-fit-refuses
kind: issue
title: Every smooth seam at a fit refuses, since its allowance is the whole zero threshold
status: open
opened: 2026-12-23
priority: P2
cost: M
---

A seam whose faces meet smoothly refuses where either face's point was read off a fit: `classify_seam` (`crates/geom-brep/src/dihedral.rs`) answers `SeamEscalation::SmoothAtAFit`. Three describers end on it:
- the split's section boundary (`crates/topo/src/splitting/finish.rs`);
- the boolean's seam (`crates/topo/src/boolean/ops.rs`);
- the coplanar merge (`crates/topo/src/merge_faces.rs`, `EdgeDescribeFailure::SmoothAtAFit`).

Before PR 9245 these read `Smooth`, at the fit's point as if the model stated it.

**The refusal is right under the present pad.** A fit's allowance is the whole zero threshold of the band (`FitAllowance::of`), the bound its check decided the envelope within. A smooth verdict every admitted fit shares needs the wedge's margin within the zero threshold less that pad, which is nothing (`FitAllowance::admits_zero`).

**The pad can be far wider than the fit.** The row's certificate records its own envelope, and one PR 9245's second reviewer measured was 1.2e-13 against a zero threshold of 1e-9.

The questions:
- What would let such a seam be read? The candidate is the stored row's certified envelope as the pad, in place of the threshold it was decided within. DL5.2 asks a reader to carry "what its check bounded", so say which of the two that is, and whether reading the envelope makes the answer depend on which admitted fit was drawn.
- Does any body we build meet one: a smooth seam with a fitted boundary on a spline face? None is known to. If none does, the row's priority falls.

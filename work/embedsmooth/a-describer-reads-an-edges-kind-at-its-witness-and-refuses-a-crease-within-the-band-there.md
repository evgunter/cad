---
id: a-describer-reads-an-edges-kind-at-its-witness-and-refuses-a-crease-within-the-band-there
kind: issue
title: An edge describer reads crease or smooth at one witness point, so a crease whose faces are within the band there is refused
status: open
opened: 2026-12-24
priority: P1
cost: M
---


**What happens.** Two describers read an edge's dihedral at one witness
point, its middle, and choose there between an `Intersection` and a
smooth description: the one the boolean and the coplanar merge share
(`crates/topo/src/boolean/ops.rs`, at `crate::pcurves::seam_reading`), and
the split's (`describe_section_boundary`,
`crates/topo/src/splitting/finish.rs`). Where the witness reads smooth they
then ask the whole edge, and a crease there is refused with no stations:
`MixedSeam`, `KeptBoundaryMixed`, `SmoothJoinRefuted`.

Since C7's rule of PR 9884 is built, the whole edge can be a crease whose
middle is within the band: two unit cylinders 1.18e-8 rad apart, a quarter
turn from their tangent point, are decided apart only over the last part
of it. Tier 3 passes such an edge and its `Intersection` certifies; these
describers refuse to write it. Where the middle reads in band they
escalate, before they ask the edge.

**What it is not.** No answer is wrong: every such edge was refused before
too, as mixed. No body that needs it is known.

**What closes it.** The describers ask the whole edge first
(`geom_brep::must_carry_over_edge`), and a crease takes the
`Intersection` description whatever its witness reads. Red to write: that
pair, described by each of the two.

**Beside it.** An `Intersection` names its curve by the pair and one point of
it, the edge's middle (`CurveSelector::Witness`). Where that point lies in a
stretch within the band the two surfaces are within ε of each other there, and
no check of the certificate asks whether another branch of the pair passes as
near. Read from the code; no pair of surfaces with two such branches was
tried.

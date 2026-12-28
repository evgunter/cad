---
id: a-cut-edges-carrier-is-not-known-to-lie-on-the-wall-it-was-cut-from
kind: issue
title: Over a box an edge cut from a moved plane and a moved round wall is not shown to lie on the wall, though it was made as their section
status: open
opened: 2026-12-28
priority: P1
cost: M
---

**What happens.** Where a flat face and a round one both move, or a round tool's radius does, the edge between them is their section, taken afresh:
a ruling `foot + w·√(r² - g²) + t·a` (`plane_cylinder_ruled_read`, `crates/geom-brep/src/intersect.rs`). While the edge is described, limb 2 asks
how far that carrier stands off the cylinder (`rung3_incidence`, `crates/geom-brep/src/edge_nurbs.rs`), and asks the wall's residual of it to be
zero as an identity (`limb2_enclosure_as`, `free_residual`). It is zero, and that is not proved. The number left is `[0, 2w]` over a box of half-width
`w`, so past the band the edge refuses: `CertifyError::AnalyticRung3`, "limb 2 (the carrier's distance, bounded over the edge) against the cylinder
is undecided over this input". Every member answers that its carrier lies there.

**Measured (2026-12-28, ε 1e-9):**

| | the residual's symbolic form |
|---|---|
| a prism with a shallow round pocket, every face moved in by 0.03 m ± 1e-7 (`offset_surfaces_together`) | `(A² - B²)/2r` with `B = -A`, each square frozen as an unknown of its own. Not by the term budget. That a coefficient ran past `COEFF_BITS` (256) is a reading of the forms and was not traced |
| a cube with two crossing round notches, shelled by 0.04 m ± 1e-7, or a notch's radius moving by that | a chain of selects, minima and maxima. Not proved by the drive's retry at 1024 bits either |

The second refuses in the cut itself where the notch's radius moves (`BooleanError`, the join's edge), and in the shell where the wall does, once
the moved corners are found (`a-moved-corner-on-a-round-wall-is-never-found-over-a-box`).

**Waved through** in a probe (`boxfinish/probe-table-roots-corner-gaps` at `8457da782fc`, `TRUST`), that prism and one with slanted sides build at ±1e-7 with nothing open.

**The rule: the carrier of an edge cut from a wall lies on it by how it was made.** So nothing has to be shown about its residual. The certificate can ask
instead whether the carrier is the pair's own section: the same construction on the same operands, to a shift along the line. That is an identity
between two short expressions, or a fact carried from where the section is taken. `image_is_on` (`topo::Tier3Facts::on_surface`) does not serve as it
stands: it is asked of a finished body, and proves the same residual.

**Done** when the shallow prism builds over ±1e-7 with the members' record, and a carrier moved off the wall by ten ε still refuses.

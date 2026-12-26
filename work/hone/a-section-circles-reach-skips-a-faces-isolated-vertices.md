---
id: a-section-circles-reach-skips-a-faces-isolated-vertices
kind: issue
title: Whether a section circle reaches a plane face's boundary is asked of its edges and never of an isolated vertex
status: open
opened: 2026-12-24
priority: P3
---

Found by a review of PR 10503. `face_boundary_meets`
(`crates/topo/src/boolean/ops.rs`) asks which members of a plane face's
boundary a section circle may reach, and skips every member that is not an
edge. Its marker says so: `loop-discard: unaudited`.

A lone vertex on the circle is then not reported as reached. What the caller
does next with such a circle was not traced, so it is not known whether a body
comes out wrong or is refused later.

**Done** when the lone vertex is read, or the comment names the reading that
answers for it.

## Read 2026-12-26 (nothing run)

- What the caller does next, traced in `ops.rs` `sphere_extent_scan`: with no edge reached, it asks `contfp` for one witness point of the circle (`foot + u_ref·rho`). `In` with a `SectionRefusal::Loop` holder makes a cut-in of the sphere face; `Out` drops the circle. So a lone vertex is read only if it is that witness (`contfp` answers `OnVertex`, which ends as `ClassificationInvariant`), and is missed anywhere else on the circle.
- Whether a face can bring one: the doc of `extent_scan_refusal`, same file, says the scan's operands are at rest, past the operand gate, whose tier 2 refuses a lone-vertex loop (`ValidationError::ScaffoldingEmptyLoop`), so meeting one there is a kernel bug. The same doc names the exceptions: two test-support doors that run the scan on ungated bodies (`boolean_through_the_join`, `no_crossings_certificates`).
- So a wrong body from a public door is unlikely. The gate itself was not traced here, only what that doc states.
- Next step: replace the `loop-discard: unaudited` marker in `face_boundary_meets` with one naming the gate's tier 2 as the reading that answers, which is this row's second way to be done. The marker is still unaudited, so the row stays open.

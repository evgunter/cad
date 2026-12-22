---
id: a-straddles-refusal-text-offers-a-box-and-names-the-face
kind: issue
title: A straddle's refusal text offers a parameter box it may not have, and names the face, not the edge
status: open
opened: 2026-12-14
priority: P3
---



Filed by the SCALAR unit that places a kept crossing along a leg with its reach (`work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`), 2026-12-14. MEASURED on its worked example (`crates/topo/src/ruled_region_rows.rs`, `a_straddles_refusal_reads_as_a_point_too_close_to_the_boundary`): a spline edge crossing a ruling's plane at a sine of `10⁻³` at `f64`, a corner `5e-6` past the candidate, the leg's end read at `−1.5e-5` and `+2.5e-5` (`geom_core::solved::decide_reaching_signed`, `geom_core::k_stats::straddle`).

- **The escalation's own ending offers a parameter box.** `Indeterminate::ending` (`crates/geom-core/src/predicate.rs`, `ending_with`, lever from `Indeterminate::reading`) renders `Recourse: subdivide the parameter box for a tighter enclosure, or …`. The diagnostic's `Display` carries the same. At `f64` there is no parameter box: the straddle is two rounded readings of one quantity, and no enclosure narrows. Any `f64` straddle renders it.
- **The summary says "undecided at this ε".** `PointInSolidError::summary` for `Escalated` (`crates/topo/src/solid_contain.rs`) reads "escalated in band … — undecided at this ε". A straddle's bounds are each decided; what is undecided is which bound is the meeting's, which a tighter ε does not settle where the reach is the edge's own float step.
- **The refusal names the face, not the edge.** `PointInSolidError::Escalated { face, diag }` (via `RegionRefusal::of_face`) names the curved face whose region walk refused; the edge whose crossing's reach straddled is not carried.

At rest the tree reads it as a point too close to the boundary (`validate::close_to_boundary`: "whether a point lies inside a face, on its boundary, or outside it is undecided at this tolerance" / "Recourse: move the point clearly inside or outside the face", `Refusal::InBand`), which the row above pins.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

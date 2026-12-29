---
id: chords-carrier-gate-re-spells-check-direction
kind: issue
title: The B-spline chord count's C¹ gate re-spells the rule KnotVector::c1 carries
status: open
opened: 2026-10-11
priority: P4
cost: E
---


Found by the `degree-1-partial-has-four-spellings` sweep (ENCL).

`crates/mesh/src/chords.rs` `nurbs_chord_count` (`:223`–`:247`) gates a
B-spline carrier with its own copy of the C¹ rule
`crates/geom-brep/src/patch_bound.rs` `check_direction` also spells:
degree 1 admitted only without interior knots (here answered as one
exact chord), degree ≥ 2 only with interior multiplicity ≤ p − 1. The
two agree today; `offset_fit`'s copy was folded onto `check_direction`
by `degree-1-partial-has-four-spellings`, and this is the one left.

Disposition: read the rule from its geom-core home,
`KnotVector::c1` → `Result<(), geom_core::spline::C1Break>`, mapping
`C1Break::Degree1Crease` and `C1Break::Crease` onto
`TessellateError::UnsupportedCurve` with this site's notes. Keep the
degree-1 single-chord answer as its own arm before the gate.
`patch_bound::check_direction` maps the same method onto its errors, so
the curve and patch gates read one rule.

**2026-12-24 (tracker clean-up): banded P4.** Two short copies of one rule that agree today.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.

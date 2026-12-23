---
id: a-side-decided-zero-still-refuses-by-its-sign-budget
kind: issue
title: A side decided Zero still refuses SideSignBudget when its sign is not resolved
status: open
priority: P3
opened: 2026-12-15
cost: E
---


`read_section` (`crates/geom-brep/src/ssi/section.rs:706-730`) reads a
side's sign whenever the side is `On`, decided Zero included, and
refuses `SsiError::SideSignBudget` when the sign is not resolved within
`SIDE_SIGN_HALVINGS`. PR 9337's ruling is that a side decided Zero is
never read by its sign. Since PR 9418 the boundary pass reads a Zero
side's sign only as a proof of emptiness (`clears` over its strip,
`Pass::side_region`), so an unresolved sign there proves nothing and
need not refuse: on a Zero side, `side_of_plane: None` (no clear proof;
the side is then read by its covers) would answer instead of the
refusal. This is a resource wall, typed, and no row met it; it is the
one sign read on a Zero side that can still refuse.

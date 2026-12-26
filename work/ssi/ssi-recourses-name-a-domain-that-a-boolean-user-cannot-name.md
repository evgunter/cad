---
id: ssi-recourses-name-a-domain-that-a-boolean-user-cannot-name
kind: issue
title: Seven SSI recourses send the user to a domain, a slab or a feature extent, which a user of a Boolean cannot name
status: open
opened: 2026-12-26
priority: P3
cost: E
---

In `crates/geom-brep/src/ssi.rs` these recourses name a knob of the SSI
door's caller, and a user of a Boolean has none of them:

- `TRACE_UNRESOLVED_RECOURSE` and `OPEN_END`: a slab.
- `SHORT_TRACE`: a domain that holds more of the intersection.
- `EXHAUSTIVENESS_RECOURSE` and `CELL_BUDGET_RECOURSE`: a floor scale, a
  domain, a feature extent. (`SsiError::as_section` already replaces the
  second one's words for a reader of a section.)
- `STEP_BUDGET_IDEALIZED_RECOURSE` and `TUBE_EXTENT`: a feature extent.

Two of them also name a move of the geometry; the rest leave that user
nothing. Read them again when the search's region is no longer the
caller's (`ssi/region-bounds-the-search`), since that decides which knobs
are left. Which of them a Boolean can reach was not measured.

Found by PR 11490, which re-worded the curvature-held step budget's and
the scale levers for this reason.

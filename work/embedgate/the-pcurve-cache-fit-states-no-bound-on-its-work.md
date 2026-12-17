---
id: the-pcurve-cache-fit-states-no-bound-on-its-work
kind: issue
title: The pcurve cache's fit refinement states no fixed bound on its work
status: open
opened: 2026-12-17
priority: P3
---


## What

DESIGN.md (PR 9475, Ev-approved 2026-12-17) now says: *a kernel question
that refines until it resolves states one fixed bound on its work, in one
unit, and its refusal reads that bound; the unit is the question's own,
named on its design page. Caps on what it holds or how fine it reads may
stand beside that bound; none of them is its bound on work.*

The pcurve cache's fit (filed on EMBEDGATE until an owning program picks it up) refines until it resolves and does not yet state such a bound: name
its unit on its design page, give it one fixed constant, and make its
refusal read that constant. Done as this code is next touched, not as a
sweep (Ev, PR 9475 thread). The gate's own bound is EMBEDGATE's
`Budgets.max_decisions` row.

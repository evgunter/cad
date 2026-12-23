---
id: the-stored-extent-doors-names-still-say-reach
kind: issue
title: The stored-extent door's names still say reach, where it asks the scaled box
status: open
priority: P4
cost: C
opened: 2026-12-23
---

Filed by ONEROUND's admission-floor unit (PR 9580), on both of its first
delta reviews (Δ6 of one, Style 2 of the other). The door first asked each
stored length against the run's rounding reach; Ev then approved asking
each stored point, with its radii, against the session box scaled by the
reach over its diagonal. That bound is `E·R/D`, `2√3` times under the
reach, and `eps_admitting_extent`'s own row exists because reading one for
the other is off by exactly that. The names kept the first design's word:

- `geom_brep::session_box`: `stored_past_reach`, `PastReach`,
  `SESSION_BOX_STORED_REACH` (the predicate's string,
  `session_box_stored_reach`), `STORED_REACH_RECOURSE`;
- `topo::session_box`: `faces_past_reach`;
- `CertifyError::PastRoundingReach` and
  `ValidationError::PastRoundingReach`, whose words say none of it to a
  person;
- the rows `…_asks_the_reach_after_the_box` and
  `…_carried_past_the_reach_…`, and `far_anchor_past_reach`;
- the geom-core README's heading "Stored lengths", which asks points with
  their radii and not lengths.

`AnalyticRung3Refusal::PastReach` and `PAST_REACH_RECOURSE` are another
door, which does read the reach, and keep their names.

## What would close it

One mechanical change: "extent" and "the scaled box" for "reach" in the
names above. No verdict moves.

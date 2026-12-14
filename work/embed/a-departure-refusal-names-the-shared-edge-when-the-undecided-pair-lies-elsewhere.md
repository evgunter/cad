---
id: a-departure-refusal-names-the-shared-edge-when-the-undecided-pair-lies-elsewhere
kind: issue
title: A Departure refusal says the faces touch through the shared edge when the undecided pair lies elsewhere
status: open
opened: 2026-12-13
priority: P3
cost: E
---

`Uncertified { a, b, shared, arm }` renders as "face … and face …
touch through {shared}, and the {arm} certificate did not discharge
them" (`crates/topo/src/clearance.rs:1003-1013` on main). It names the
shared edge whatever the cells are that did not certify. On PR 8359's
branch, the routed tongue rows refused at pair depth 40 with that text,
though the pair left undecided need not hold the edge, and two
designers read it as possibly far from it. A reader is then pointed at
the wrong place.

All three designers of the routed-crossing fork named it
(`analysis/design-fork/embed-what-stops-a-routed-walk-on-a-crossing`,
each `For the orchestrator` section). Under the conviction
proposed on PR 9184, a transversal crossing stops being refused this
way. The refusals that remain (a one-sided touch, a crossing no
deeper than the band, a valid body not yet certified) still carry
the text.

Done when: a refusal of an undecided pair names where that pair lies
(the two cells, or a point of them) beside the faces and what they
share, and a row pins the text for a pair away from the shared edge.

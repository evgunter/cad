---
id: placement-hold-predates-the-door-rule
kind: issue
title: the placement editor withholds a change whose solve fails, a value-dependent gate written before [recipe.doors]
status: open
opened: 2026-12-13
priority: P3
cost: M
design: true
refs: [9035]
---


## Finding

Found by the designers weighing Ev's D3 comment on PR 9035
(2026-12-13). The placement editor withholds a change whose copy would
not stand (`DocSession::bundle_judged` solves a scratch copy;
`Refusal::PlacementFails`). The README's placement text says "a copy
that would not stand … is not written". That text is agent-written,
from PRs 6300 and 6578 (commits d8db48f235, 06d13ab8ec), neither with an
Ev comment, and both predate DESIGN `[recipe.doors]` (PR 7075: a door
refuses only what no values make valid). On PR 9035 the profile editor's
equivalent hold was withdrawn under that rule. By the same rule a
placement change should land and show its failure, but a failed
placement has no picture of its own yet. One designer leans yes
(unsure). Ask Ev with its own designers once a failed placement can be
drawn.

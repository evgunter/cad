# TANG model-compare draws (2026-11-30)

Protocol at origin/main: 599d631e5e (docs/MODEL-COMPARE-PROTOCOL.md).

## Outage note (rule 12)
Fable usage was out from the start of TANG's 2026-11-29 sitting (about 16:10 UTC) until 2026-11-30 00:15 UTC (Ev, in chat: run everything on Opus, dual Opus where indicated, and record no experiment results). Every TANG unit dispatched in that window ran on Opus 5.5, with no draws, and records NO row:
- capped tube (PR 7865);
- turned lens (PR 7863);
- strut cover (`tang/strut-cover-cylinders`);
- elbow (PR 7870);
- edge join (PR 7875);
- cusps re-read (PR 7864);
- limb-2 tangent witness (PR 7880).
They stay on Opus as work in flight, reviews included. The Opus designer pairs of that window weighed no `[ev]` fork, so there are no design-fork rows.

## Draws
| date | unit | letter | tier | arm | byte | model |
|---|---|---|---|---|---|---|
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2b (the sweep's node split and tag; the node pass's claim and mint) | M | dual (sequential, rule 2's M) | implementer | 141 | Fable |

Order note: the byte was drawn a moment before the letter and tier were committed here. Both were fixed beforehand, from the row's own unit table (U2b M) and the tier rule (a valence-4 topology change is dual). The draw is used as drawn, not redrawn.
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2b | M | dual (sequential) | first reviewer (head 107497914b) | 141 | Fable |
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2b | M | dual (sequential) | second reviewer (review 1 raised a MAJOR; fix-pass head 05b5dc81b8) | — (the other model, rule 2) | Opus |
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2c (rims) | M | dual (sequential) | implementer | 127 | Fable |
| 2026-11-30 | a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported | M | single FULL | implementer | 161 | Fable |
| 2026-11-30 | a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported | M | single FULL | reviewer (head da6b5d8225) | 41 | Fable |
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2c (rims) | M | dual (sequential) | first reviewer (head 0a45235058) | 58 | Opus |
| 2026-11-30 | pinch-carrying-machinery-valence-4 U2c (rims) | M | dual (sequential) | second reviewer (review 1 raised a MAJOR; fix-pass head 426a0250b3) | — (the other model, rule 2) | Fable |
| 2026-11-30 | a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce (circle build step 1) | M | dual (sequential) | implementer | 122 | Opus |

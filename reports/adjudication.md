# PR 10043: the adjudication (orchestrator, 2026-12-23 11:39Z)

Verdict given: NOT-MERGEABLE-AS-IS. 1 MAJOR, 5 MINOR, 2 NOTE.

| # | Raised as | Ruling | Why |
|---|---|---|---|
| 1. two arcs within ε beside a shallow crossing validate | MAJOR, DEMONSTRATED | ACCEPTED, MAJOR | A regression against main: the mean width refused these, and the sign alone validates them. The fixture is on `scalar/review-profile-width` @ `e2de4e969` |
| 2. a definite `NonSimple` became an escalation | MINOR, DEMONSTRATED | ACCEPTED, MINOR | Goes away if the guard is asked only of a loop of two arcs |
| 3. loops 10 to 15ε thin end a Boolean as a defect | MINOR, DEMONSTRATED | ACCEPTED, MINOR, to the tracker | The site is the ring run's winding, unit 2 of the design on `[ev]` PR 10034. Not this PR's to fix, but the body and the row must say that a valid profile now reaches it |
| 4. a 15ε square, partly revolved, refuses in words that do not help | MINOR, DEMONSTRATED | ACCEPTED as a NOTE, to the row | |
| 5. `SliverLoop`'s third recourse is false | MINOR, BY-INSPECTION | ACCEPTED, MINOR | |
| 6. prose that finding 1 makes untrue | MINOR, BY-INSPECTION | ACCEPTED, MINOR | |
| 7. the quarter-turn step needs K > 5 | NOTE, BY-INSPECTION | ACCEPTED, NOTE | Goes away with the simpler rule, or is stated and pinned |
| 8. other moves not listed | NOTE, DEMONSTRATED | ACCEPTED, NOTE | |

Style: accepted, except the rename of `SliverLoop` (declined: an area of exactly zero is still a sliver in the numbers stored, and the tag is public).

The dispatcher's brief had claim 2 and claim 10 wrong, and both were falsified by running.

Served version: `claude-fable-5-2` (`get_session` `last_served_model`). Dispatched 11:05Z, reported 11:36Z (31 minutes). Tokens: 71,340 out, 9,843,152 cache read, 185,813 cache write; $7.80.

## The re-read, at `eac59250bc6` (2026-12-23 13:34Z)

Asked 13:17Z, reported 13:33Z (16 minutes). Verdict: APPROVE-WITH-FIXES. All eight first findings closed as ruled.

| # | Raised as | Ruling |
|---|---|---|
| N1. two of the three corner readings have no row | MINOR, DEMONSTRATED (mutant green) | ACCEPTED, MINOR; row taken |
| N2. the reading across has no row on a hole | MINOR, DEMONSTRATED (mutant green) | ACCEPTED, MINOR; row taken |
| N3. the module doc still states the pair's rule | NOTE, BY-INSPECTION | ACCEPTED, NOTE |
| N4. the fuzz holds a loop of three to 1ε | NOTE, BY-INSPECTION | ACCEPTED, NOTE |
| N5. 309 of 12,000 shallow triangles refuse at `f64` and validate at `Interval` | NOTE, DEMONSTRATED, main's own | ACCEPTED, to the tracker |

Style: `arcs_lie_along`'s silent answers accepted; the recourse of `LoopOrientation` declined (its kind never offers a tolerance).

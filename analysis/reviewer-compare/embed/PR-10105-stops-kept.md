# PR 10105: a near run's start is kept beside its edge (`embed/a-stops-start-is-kept`)

- Tier SINGLE, STYLE, letter S, logged in the unit's row before the draw (no bracket moves).
- Byte drawn 2026-12-23T14:05:31Z: **190** → reviewer = **Opus**.
- Frozen head `15c2ed428ca28c547fdabf38beed4d946fd33be3`. Brief `briefs/review-stops-kept.md` @ c33ea504c3b on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVGnEwUXh58bu9CjQEA (Opus). The session measured other things before and after this unit, so its tokens are missing for the row.
- First and only reviewer: session_018u3gVH7W4QgpogxopwsoKg, dispatched 2026-12-23T14:05:51Z.

## The review

- Reported 2026-12-23T14:19:56Z. Served by Opus 5.6. Tokens: in 46, out 28,546, cache write 171,123, cache read 4,079,478.
- **APPROVE-WITH-FIXES: 0 MAJOR / 4 MINOR / 3 NOTE**, 13 style findings. Report: `PR-10105-R1.md`. It executed: the base's inline start against the kept one over 3,800 cuts, nine mutants, two traces, costs.
- Rubric: 4 / 3 / 3.

| finding | adjudication |
|---|---|
| 1 the equality row compares a function with itself (DEMONSTRATED) | TAKEN |
| 2 the same edge still read whole again in places nobody names (DEMONSTRATED) | TAKEN in code: `read_to_face` and `clear_of_boundary` take the kept start; what cannot is filed |
| 3 the body's "now asked before" is no change | TAKEN, by the orchestrator |
| 4 the set's half has no row (DEMONSTRATED) | TAKEN |
| NOTE the title overstates | TAKEN, by the orchestrator |
| NOTE the table cannot be taken again from this head | no change: the landing of the rest ask takes it again |
| style 1, 2, 3, 4: three edge types, two spellings of one edge, the carrier twice, an order kept by hand | TAKEN as one change: one lazy edge in `geom-brep` that owns carrier, span and start, and the runs take it |
| style 5 to 12 | TAKEN, most of them by the same change |
| style 13: the pieces are copied | ARGUED DOWN: 1 µs of a run's 40, by its own measurement |

- Spec deviations: reported none; not reported, `read_to_face` left out with no record.
- Fix pass dispatched about 2026-12-23T14:22Z (Opus, a fresh session).

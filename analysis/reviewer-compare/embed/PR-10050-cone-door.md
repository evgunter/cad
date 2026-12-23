# PR 10050: a line edge beside a ruling leg (`embed/cone-door-two-rulings`)

- Tier DUAL, SEQUENTIAL, FULL, letter M, logged in the unit's row before the draw (a crossing taken for none is a silent wrong side, on a short argument).
- Byte drawn 2026-12-23T11:24:09Z: **113** → first reviewer = **Fable**.
- Frozen head `b602e7f00bb6b4baeafebebb723c872e650ab658`. Brief `briefs/review-cone-door.md` @ f344cd0d39e on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVFySqwTPZD8NPhgX7v (its third unit, so its token figures span units). Served by Opus 5.6. Its local gate on the head was still running at the dispatch.
- First reviewer: session_018u3gVGJDwzRbbAnY8kpFEY, dispatched 2026-12-23T11:24:27Z.

## The review

- Reported 2026-12-23T12:14:43Z. Served by Fable 5.2. Tokens: in 95, out 68,969, cache write 215,435, cache read 9,927,269.
- **APPROVE-WITH-FIXES: 0 MAJOR / 4 MINOR / 4 NOTE**, 11 style findings. No MAJOR, so it is the unit's only review. Report: `PR-10050-R1.md`. It executed: 361,982 door calls against the old door and the closed form, nine mutants, five probes.
- Rubric: 4 / 3 / 3.

| finding | adjudication |
|---|---|
| M1 a claimed red that no row shows (DEMONSTRATED) | TAKEN |
| M2 the PR body on the tipped cones (DEMONSTRATED) | TAKEN, by the orchestrator |
| M3 the predicate's text in four places | TAKEN |
| M4 the square edge at Interval | TAKEN |
| N1 no gate on the head | TAKEN: the fix pass runs it whole |
| N2 a debug panic near the apex | DUPLICATE of a CPAIR row |
| N3, N4 what the door's rows can see, and the band by hand | TAKEN with S1, S8 |
| S1, S2, S3, S4, S5, S7, S8, S9, S10, S11 | TAKEN |
| S6 the plane's point thrown away | ARGUED DOWN: both points lie on the leg's plane by construction |

- Spec deviations, reported by the author: none; found by the review: the PR body's claim (the orchestrator wrote it), one claimed red.
- Implementer figures: missing. The session had two earlier units.
- Fix pass dispatched after this commit.
- Merged about 2026-12-23T14:38Z. Fix pass reported 14:13:23Z: in 81, out 58,913, cache write 278,289, cache read 10,665,731. Row on main.

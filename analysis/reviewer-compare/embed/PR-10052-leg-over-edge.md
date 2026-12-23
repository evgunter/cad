# PR 10052: a leg read across an edge's plane (`embed/leg-over-edge`)

- Tier DUAL, SEQUENTIAL, FULL, letter M, logged in the unit's row before the draw.
- Byte drawn 2026-12-23T11:26:20Z: **161** → first reviewer = **Fable**.
- Frozen head `ce464fdff0137ff374734678440d31fd9e497770`. Brief `briefs/review-leg-over-edge.md` @ 9352f1c3cb7 on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVH2YerRgqJdzfFNavY (Opus), dispatched 2026-12-23T09:30:37Z. Its full suite and its comparison with main were still running at the dispatch.
- First reviewer: session_018u3gVHqMz83q1vijvLiXtF, dispatched 2026-12-23T11:26:44Z.
- 2026-12-23, about 11:32Z: the reviewer was asked to compare main's `section_on` (PR 9953, merged after the freeze) under claim 5. An addition, nothing narrowed.

## The review

- Reported 2026-12-23T12:28:50Z. Served by Fable 5.2. Tokens: in 109, out 98,613, cache write 260,166, cache read 13,547,992 (an addendum on claim 5 included, 12:29:42Z, by reading only).
- **APPROVE-WITH-FIXES: 0 MAJOR / 4 MINOR / 4 NOTE on the unit**, 16 style findings. Report: `PR-10052-R1.md`. It also raised one MAJOR on main (DEMONSTRATED: a parallel leg by the crest reads a spline edge off its torus on the wrong side), and says itself that it is not this PR's. The unit files that shape as a row, as unseen. So no MAJOR was raised on the unit, and the second review does not run.
- It executed: about 330,000 readings on the head against main, two bound samplings, nine mutants, a door-level spline probe.
- Rubric: 4 / 3 / 3.

| finding | adjudication |
|---|---|
| three surviving mutants, one pose class in the rows (DEMONSTRATED) | TAKEN |
| the PR body's empty Checks | TAKEN, by the orchestrator |
| the cpair row out of date | TAKEN, by a unit of its own |
| `OnSurface::section` removed unsaid | TAKEN, in the body |
| style: `along`, the pose class, `offer`'s premise, the Interval lane, `beside`, the floors, two `off_surface`, the second start check, the fixtures, `NoTorus`, the parallel's own plane, the sheet, `abs`, `toward` | TAKEN |
| style: the file's length | ARGUED DOWN: no seam proposed, and the unit adds one arm |

- Spec deviations, reported by the author: two filed rows; not reported: the removed `pub fn`, the body's empty Checks (the orchestrator's).
- Fix pass dispatched after this commit.

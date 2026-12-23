# PR 10102: an edge along a round face's axis (`embed/rest-on-the-axis`)

- Tier SINGLE, FULL, letter M, logged in the unit's row before the draw (a floor too high is a silent wrong verdict on main).
- Byte drawn 2026-12-23T13:56:01Z: **169** → reviewer = **Fable**.
- Frozen head `c903b6d59a8d1d78207df8fb7e5edcc81c5d98f2`. Brief `briefs/review-rest-on-the-axis.md` @ f5b83b2a3f9 on `embed/w3-briefs`. Protocol a1a39cc344c.
- Implementer: session_018u3gVF2Y79QnntTrQkhU9R (Opus), dispatched 2026-12-23T11:40:40Z, reported 2026-12-23T13:55:04Z.

## The review

- Reported 2026-12-23T15:09:34Z. Served by Fable 5.2. Tokens: in 137, out 76,004, cache write 207,307, cache read 14,010,812.
- **APPROVE-WITH-FIXES: 0 MAJOR / 5 MINOR / 5 NOTE**, 12 style findings. Report: `PR-10102-R1.md`. It executed: 5,000 fuzz cases and 300 against a cloud, 8,000 stretches at chart points, an off/on comparison of 14,069 readings, 18 mutants, the cone wedge on a scratch merge.
- Rubric: 4 / 4 / 3.

| finding | adjudication |
|---|---|
| m1 three arms and the arcs' gain are needed by no row (DEMONSTRATED by mutants) | TAKEN: an arm shows what it gains, or it goes |
| m2 the body's eight mutants are defined nowhere | TAKEN |
| m3 the spindle's reading is the circle's distance and not the sheet's (DEMONSTRATED, 0.9165) | TAKEN |
| m4 a stale line on the module page | TAKEN |
| m5 no hosted test has run | TAKEN, by the orchestrator: the landing lists its runs |
| n1, n2 a greater floor could split a run or move a stall | TAKEN as a check on the slow rows; no change unless seen |
| n3 the axis is unit to rounding | no change: every sibling floor shares it, and the scale is far under the compare's |
| n4, S5 a non-finite result is not clamped | TAKEN |
| n5, S10 no body on the branch reads it | no change: the rest ask's landing wires the row |
| S1, S2 three spellings of a distance, three variant lists | TAKEN |
| S3 the oracle shares the formula | TAKEN: truth off the chart |
| S4, S6, S7, S8 | TAKEN |
| S9 the cost figure has no register | ARGUED DOWN: nothing computes with it; the body says how it was taken |
| S11, S12 | no change asked |

- Spec deviations: reported, the body under test is on another branch; not reported, m1, m2, m3.
- After the reviewed head the author pushed `16796061149b` (a boundary row against the surface's own points, and the tracker row), told to the fix pass and not to the reviewer.
- Fix pass dispatched 2026-12-23T15:10:08Z (Opus, a fresh session).
- Fix pass reported 2026-12-23T20:40:10Z at `05d40adc47`, tokens 136 / 95,463 / 329,710 / 20,456,253.

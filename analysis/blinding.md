# Design fork: what an operation reads about two solids at one point

- Program BOXFINISH. Protocol e4f7f90fbdb. Drawn 2026-12-27T04:44Z.
- Bytes: 180 (86 or more: two designers), 141 (odd: Fable is A, Opus is B).
- Brief: `probe/briefs/design/what-a-point-holds.md` on `boxfinish/briefs`.
- First reports are added here before any reconciliation.

## First reports (delivered about 04:51Z and 04:53Z, before any reconciliation)

| | A | B |
|---|---|---|
| Answer | A solid at a point is its link, held by point, its faces' arcs between real edges, never cut; two solids are asked how their links overlay; only that is recorded | The same, with the arcs taken "in turn" round the point, one answer on the record for each pair of cells |
| Argument | a table: the crossing rays follow from the two real bounds' sides and the turn's class | the same table, found apart; a circle of directions is crossed upward once and downward once |
| Confidence | likely (sure of the table for plane faces) | likely (sure for sides and crossings; unsure of the minting step) |
| Framing rejected | in part: "which rule places the cut" is the wrong thing to want | in part: the false corner is made by the reduction, and gathering by point is not enough |
| Ratified text challenged | y (`topo::star`'s row in DESIGN) | y (the same row; one rule added to ERROR-DESIGN E6) |

First reports' tokens as the harness gives them: A 143,882; B 348,778.

## Round 2

Dispatched 04:55Z to both, each shown the other's first report: `probe/briefs/design/what-a-point-holds-round-2.md` on
`boxfinish/briefs` at b528aa13ed3 (the seven points that the reports leave open or say differently).

**Round 2, B in** (05:01Z 2026-12-27): `B-2.md` as delivered; the harness reported 319,988 tokens and 942 s for the round. A is still out.

**Round 2, A in** (05:03Z 2026-12-27): `A-2.md` as delivered. Neither had seen the other's round 2.

**Agreed after round 2.** `[ev]` PR 11819 opened 05:08Z 2026-12-27; harness tokens for round 2: A 214,016, B 319,988. The decision and the steps: `probe/briefs/design/what-a-point-holds-decision.md` on `boxfinish/briefs`. The mapping goes into the row once Ev has answered.

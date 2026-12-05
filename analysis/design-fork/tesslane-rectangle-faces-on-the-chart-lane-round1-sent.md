# Round 1: a correction to the problem statement, checked by the orchestrator

The statement said: "8 whose outer loop does not close in the chart ... the curved lane closes it through the pole or the period". That was the measuring lane's reading and it is wrong. From `measure/rectangle-lanes/data/mesh-suite.jsonl.gz`, face rows the chart lane refuses, across the three δ, split on whether the curved lane meshed the same face (`off.ok`):

| chart-lane refusal | curved lane refuses too | curved lane meshes |
|---|---|---|
| `DomainUnread { OuterOpen }` | 47 | 1 |
| `DomainUnread { Gap }` | 24 | 6 |
| `TrimLoopOrientation` | 0 | 6 |

`mesh-suite.md` section 3's heading ("where the curved lane meshed") covers faces the curved lane refuses as well. A second measurement is running and is not in hand: cone faces with the lattice arm's rows off and the correction on; ruled rectangles sent to `Trim::Walked` where `trimmed::walkable` admits them; the least pole column count; which refused faces belong to bodies valid at rest.

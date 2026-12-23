Designer A, late result: today's code on my round-two poses (cylinder rim, slope 2e-2, eps 1e-12, measured). It does not change my round-three answer.

| pose | today | row rule (my prototype) |
|---|---|---|
| node end on the partner, far end +0.5 eps | refuses, `TubeNotOneArc` undecided, 115 s | certifies, 8 s |
| same, far end -0.5 eps | refuses, `TubeNotOneArc` undecided, 613 s | certifies, 9 s |
| whole row +0.9 eps off | certifies, 8 s | certifies, 18 s |
| whole row -0.9 eps off | refuses, `TubeNotOneArc` undecided, 1208 s | certifies, 19 s |
| two node ends, +0.9 / -0.9 eps | `Escalated TransversalityTube`, 60 s | same, 62 s |
| two node ends, +0.1 / -0.1 eps | `Escalated TransversalityTube`, 62 s | same, 73 s |

- The uniform +/-0.9 eps pair is the sign fork again, beside a node: + certifies, - refuses after 20 minutes.
- The tilted row refuses today at both signs, so a drift below eps along the row is enough to lose the edge.
- The two-node tilted rows escalate under both, so that is neither caused nor cured by the rule. I have not traced it; B's two-node rows at 1e-9 certify, so it may be tolerance- or fixture-specific.

# The per-decision probe, fix pass (head 3ece61850, before the merge of 5e2916dfd)

Every both-bounds decision on this unit's ground decided twice by an instrumented copy (never merged; `/home/user/sd-probe`'s diff): at the head's lever, with its gap, and at the merge base's lever at that site with no gap. The base's lever: at a sector rung (`rung`, `one`), the star's old lever (`Departure::support().lever()`, the shorter of the two at a corner); at the cut's corner reading (`cut`), the pair's reaches unplaced (the base had no placement); at a wedge (`wedge`: tier 3, the split's cone corners, the census), the side's own reach, and at the census's cone at an edge the whole edge's reach from `p0` on a line or from `q` on a curve, no gap. Five crates (`topo`, `geom-brep`, `sweep`, `editor-core`, `step-import`), `ci` profile, `--test-threads 2`. Lines from concurrent test processes interleave in the log (the logger's write is not atomic); the malformed ones are dropped and counted.

## ε = 1e-9

decisions: 804833 moved: 45 malformed lines dropped: 12214
by site: {'rung': 298937, 'one': 13763, 'cut': 52386, 'wedge': 439747}
| site | predicate | base → head | count |
|---|---|---|---|
| wedge | `pm_census_overlap_corner_turn` | Zero → Refused | 30 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Zero | 7 |
| rung | `sector_gap_row` | Positive → Refused | 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Refused | 1 |
| wedge | `pm_census_overlap_corner_before_arriving` | Negative → Refused | 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Positive → Refused | 1 |
| wedge | `pm_census_overlap_corner_before_arriving` | Positive → Refused | 1 |
| cut | `bool_fate_corner_after_leaving` | Negative → Refused | 1 |
| rung | `bool_sector_within` | Positive → Zero | 1 |
| rung | `bool_sector_within` | Positive → Refused | 1 |

## ε = 1e-12

decisions: 797044 moved: 49 malformed lines dropped: 16662
by site: {'rung': 296224, 'one': 13797, 'cut': 51892, 'wedge': 435131}
| site | predicate | base → head | count |
|---|---|---|---|
| wedge | `pm_census_overlap_corner_turn` | Zero → Refused | 33 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Zero | 8 |
| rung | `sector_gap_row` | Positive → Refused | 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Negative → Refused | 1 |
| wedge | `pm_census_overlap_corner_before_arriving` | Negative → Refused | 1 |
| wedge | `pm_census_overlap_corner_after_leaving` | Positive → Refused | 1 |
| wedge | `pm_census_overlap_corner_before_arriving` | Positive → Refused | 1 |
| cut | `bool_fate_corner_after_leaving` | Negative → Refused | 1 |
| rung | `bool_sector_within` | Positive → Zero | 1 |
| rung | `bool_sector_within` | Positive → Refused | 1 |

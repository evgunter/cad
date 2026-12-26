**PR 11174 at `c373198da5c`, against `e3f2b080819`: CONFIRMED.** No findings.

**The diff** against `ae2fe5fbd6e`, without main's part: the length test, its rows, my ridge row and two comments. main merged in with no conflict. The test is sound: two points within the zero of the plane are at most two zeros of climb apart, so an edge not shown to have that length can hold no cell. A level edge is capped at its own length, and one that hovers in band goes on to its ends and refuses, with a row for it.

**Slope table** (`rv11_far`, 12,000 poses per ε): unread now where `e3f2b080819` says stale.

| slope of the edge | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| 0.2 and steeper | 0 (was 252) | 0 (was 253) | 0 (was 252) |
| 0.1 to 0.2 | 92, unchanged | 93, unchanged | 92, unchanged |
| 0.01 to 0.1 | 344, unchanged | 358, unchanged | 352, unchanged |
| under 0.01 | 374, unchanged | 742, unchanged | 370, unchanged |

- **For your P3 row:** take these figures, not my interim ones. My interim table counted fewer pairs in every row, before and after; I haven't traced why.
- **Where it differs from my switch:** mine also cleared about two thirds of the pairs between 0.1 and 0.2. The lane's form allows two zeros of climb, so it starts at 0.2. All those pairs are near misses, and no operation I ran needs them.
- No pair changes to or from held.

**Runs on this head**

| scenes | ε | built by both | lost |
|---|---|---|---|
| posts beside a side | each of three | 6,892 each | 0; 24 gained each |
| random chains | all three | 5,695 | 30, all `JoinedRestUnread` |
| sheared along the seam, 20 and -3 | 1e-9 | 3,280 | 0 |
| slotted, notched, both cuts | one kind per ε | 1,793 | 0 |
| round base | 1e-9 | 180 | 0 |

- `planar_lane_rows`: 28 of 28 at each ε.
- Dives: no diving edge is held, and no true rest is lost.
- Random chains: outcomes, records and census are the same as at `ae2fe5fbd6e`. The 30 are the ones main at `5cced93e659` also refuses.
- Round base: 40 results report one `CensusUndecidable` fewer than before, with the same volumes and records. That is main's change: it stays with the length test switched off in this build.

**Not run on this head:** plates, bars, touches, the 18 and the true records, chains sheared across the seam, and round bases at the other two ε. All were clean at `ae2fe5fbd6e`. No full suites and no style lane. The deferred question about a second touch in band is still not looked at.

All my probes are now together on `splice/review2-11174-extra-record-row` at `289e00827`.

03:54 to 04:54 UTC. Tokens: 7,916 out, 158,059 written to cache, 1.71 million read from cache.

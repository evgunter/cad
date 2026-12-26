**PR 11174 at `ae2fe5fbd6e`, against `e3f2b080819`: CONFIRMED.** This does not cover the lane's coming length test. I'll read that diff and rerun the slope table, the posts and the rows on it.

No operation that `e3f2b080819` builds is lost to this PR, at any of the three ε. Volumes agree wherever both build.

**1. Ordinary chains**

| scenes | ε | built by both | lost |
|---|---|---|---|
| sheared along the seam, 20 and -3 | 1e-9 | 3,280 | 0 |
| the same, fewer orders | 1e-6, 1.37e-12 | 1,616 each | 0 |
| sheared across, nine sines | 1e-9 | 2,397 | 0 |
| random scenes | all three | 5,695 | 30, all main's |
| one more operation after them | 1e-9 | 580 | 0 |
| slotted, notched, both cuts | all three | 2,991 | 0 |
| posts and ridges beside a side | each of three | 6,892 each | 0; 24 gained each |
| bars | each of three | 507 to 526 | 0; 49 to 58 gained |

- The 30 are `JoinedRestUnread`, which main at `5cced93e659` gives too.
- Of the posts, 1e-6 was only complete with the length test on. Without it, 4,182 were compared and none lost.
- My interim said about 7,100 posts at 1e-9. The right figure is 6,892.

**2. Dives, true rests, plates**
- 6,000 dive poses at 1e-9 and 1e-6, 3,277 at 1.37e-12: no diving edge is held.
- No true rest that `e3f2b080819` holds is lost. Some true rests are stale on both commits: edges that rest at one end and lift off over the face.
- Plates: none lost, 8, 8 and 16 gained.
- The 18 and the true records: my probes pass at three ε.

**3. Cuts along the whole edge:** as in my earlier messages, with the table in the interim. The poses still unread are for your P3 row.

**4. No silent loss:** records and census match on every result except in the random scenes and in 24 orders of one slotted scene. In all of those, main at `5cced93e659` gives exactly what the head gives: the census reports `CensusUnsupported` where `e3f2b080819` reports nothing. I didn't look into why.

**With the length test on (my form):** posts at 1e-6, dives, touches, plates and bars lose nothing and hold nothing new. The slotted scenes and the chains were run without it.

**Not run:**
- Scenes with a round base are close to untested. The boolean refuses most of them itself on both commits: of 48 orders at 1e-9, both build 32, and I did not go on.
- My row `a_ridge_whose_side_goes_away_unites_right_or_is_refused_by_its_record` is not in the head, and I didn't run it there.
- No full suites and no style lane. The deferred question about a second touch in band is not looked at.

`planar_lane_rows`: 27 of 27 at each ε. Probes are pushed on `splice/review2-11174-extra-record-row` at `55c9bad2d`, with the new `rv12_post.rs`.

Started 22:41 UTC, reported 01:38 UTC. Tokens from my transcript: 60,517 out, 174,742 written to cache, 17.3 million read from cache.

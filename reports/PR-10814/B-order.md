# Reviewer B — `ray_order` at e91abdc8244, ahead of the fixed head

**The wrong order is real, and it shows on bodies in my own survey too. It is the only step in `ray_order` that I can find wrong.** I built my survey before opening `review/10814-r2`. After that I read only its commit list and the row that you named.

**A correction to my earlier reports.** I said that the order is never contradictory or wrong at f64 (029e326, claim 2c), and that any true claims order rightly (9e9046a, 0 of 2.3 million). Neither holds. My claims were true of the *angles*, so touching rays never stood the other way round from their directions. My body survey drew sides near one line or anywhere, and almost never put a third side sixty degrees from two that touch. "Has any answer moved" was right, and was no evidence that the answers were.

## The survey of `Pairs`
Standalone, seconds to run: `review-probes/ray-order-model` on `review/10814-X-merge`.
- Rays stand in clusters 0 to 50° wide, centres mostly 30, 60, 120, 150 or 180° from one another.
- Two rays of one cluster are said by the material (`Beside`, `Along`, or unread). Any two others are said by directions, as `Leaving::of` says them: exactly as at f64, or boxed with `Wide`, `Unread` and either `Round`.
- Truth is the order in the material.

About 4 million draws for each of three rays and four, before discards, at e91abdc8244:

| cluster width | wrong, 4 rays (f64 / boxed) | wrong, 3 rays (f64 / boxed) |
|---|---|---|
| 0 (none reversed) | 0 / 0 | 0 / 0 |
| 0.5° | 41 / 13 | 73 / 20 |
| 8° | 257 / 94 | 501 / 200 |
| 20° | 295 / 124 | 597 / 204 |
| 50° | 574 / 266 | 1,269 / 497 |

So it needs no tight bend: half a degree is enough.

## Anything besides that step?
**None found.** With that one step replaced, 5 million draws at each of two seeds give **0 wrong** in every row, clusters across 60, 120 and 180° included. At f64, with no unread claims, nothing was left unread either.

The trial is `trial.patch` beside the model. It is for the author to weigh, not a tested fix. For a ray by the first (sector 1 or 3) and one further round (sector 2) with a `Beside` sign between them:
- the far one is `Round(Some)` on the **same** side as the near one: keep the sign. The two may touch across sixty degrees, and then only the sign knows their order;
- otherwise: order them by sector.

**Taking the sector always looks tempting and I believe is wrong**: it would misorder two rays that touch, one at 58° and one at 62° from the first. I argued that by hand and did not run it. It is a case worth a row.

**What the model leaves out:**
- ties that are not transitive (thin gaps that add up past the band), so the loosening in `agree` is not tested by it;
- a ray whose direction lies between those of two touching rays without touching either. I take that as impossible while an angle is only proved well past a touch's.

## On bodies
My corner survey with sides at sixths of a turn (`X_SIXTHS=1`), at e91abdc8244, 9,000 draws each:

| ε, least radius | wrong readings | right |
|---|---|---|
| 1e-9, 1e5 ε | 11 | 12,579 |
| 1e-6, 120 ε | 7 | 11,960 |
| 1e-9, 15 ε | 9 | 11,794 |

- Both ways: some kisses read shared, some overlaps read apart.
- In every pose printed, only one order of the two faces is wrong. **So asking both orders is a cheap alarm for this fault**: 36 draws of 27,000 disagreed with themselves, more than my reference could score.
- One without a tight bend, ε 1e-9: corner (7.0e-5, κ −10.73) to (−2.58e-5, κ 0), against corner (−1.0471976, κ −1.46) to (−1.0472372, κ 2.03). Want apart; `cones_meet` says apart one way and shared the other.

## Verdict on e91abdc8244
**NOT-MERGEABLE-AS-IS**, in place of my last. This is a silent wrong answer both ways at f64, which is what the PR is for, and the red row stands beside it.

## Ready for the fixed head
The model takes a new `ray_order.rs` in seconds. The body survey, the boxes and the 48-seed comparison need one build. Beyond those I would look at the fix's own cases: touching pairs across 60° on either side, the same as rays 2 and 3 and not only ray 0, and 
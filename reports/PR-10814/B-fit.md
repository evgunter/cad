# Reviewer B — PR 10814 at a140bd01488

(Your message had `a140bd01482`; no such commit exists. This is the branch's head.)

## Verdict: APPROVE-WITH-FIXES
**I could not break the rule.** No wrong answer in the model or on bodies. The price is refusals, and one kind is not fair to charge: **plain straight-edged corners, with no touch anywhere, that e91abdc answered.** The model says it can be had back at no risk.

## Findings

**1. MAJOR, for its reach and not for a wrong answer. DEMONSTRATED, sure. Straight corners near sixty degrees now refuse.** `ray_order.rs`, `Leave::ways`.
- Two faces with straight edges alone, angles in steps of 15° and 5°, turned at random, read by `cones_meet`: **58 of 15,114 readings unread, against 0 at e91abdc8244.** None wrong at either.
- Examples, degrees from one edge: corners 0..60 and 135..285; 0..60 and 240..300; 0..75 and 75..300; 0..165 and 240..300. All are plainly apart.
- On a grid of every 5°, exact directions: 1,740 of 362,952 pairs of corners refuse, 870 of them pairs that share nothing. So do 126 of 5,112 rays asked against one corner (`holds`).
- Cause: `Round(Some)` is given 60 to 180° and `Round(None)` 120 to 240°, and then thirty degrees more. At f64 the reading says more than that: a side is proved by a sine past a half, so 60 to 150°, and no side leaves 150 to 210°. The wide spans are needed only over a box.
- **Trial, in the model only:** with 60..150 and 150..210 as the spans before the slack, the grid refuses 0 of both, and 1.3 million scored f64 readings with clusters up to 29° give 0 wrong and 0 unread. It would need the reader to say which of the two spans it proved, since a box can prove only the wide one. I did not try it over boxes.

**2. NOTE. DEMONSTRATED. What else is newly refused** (section 2 below) is mostly edges that touch or nearly do, and I think it is the rule's honest cost.

## 1. The rule
- **Is thirty degrees a true bound?** As stated, with the gap at the point and the depth each within ζ: yes. For a line and a circle `1 − cos φ = κ(z + d) ≤ 1/8`, so φ ≤ 28.96°; a kiss of two equal bends gives 28.7°. The doc's "a slope of at most a half" is the same thing.
- **The band's slack does exceed it.** Two vertices each up to ε off their curves make `z` about 2ε, and then φ is about 36°. **It does no harm**: the model stays at 0 wrong with clusters of 33, 36, 41, 50 and up to 80°. Each pair's span is loose enough that the slack is not what holds. On bodies, vertices stored up to 0.95ε from either curve, radii from 33ε, 18,000 draws at ε 1e-9 and 1.37e-12: 0 wrong. The doc could say that this case is covered, and by what.
- **Chained touches.** By hand: bends that are slow pair by pair bound the sum, so a chain of three turns at most 40.5° and one of four 49.6°. The ends of such a chain are 3 to 5ε deep in each other, so they read `Unread`, whose span holds that.
- **Too much?** It cannot agree on a wrong answer while the true order stands, since every standing order must agree. So only a dropped true order could do harm.
- **Is the fit exact?** Yes, by reading: difference constraints in whole twelfths, closed after each one, so a real solution is never rejected. The bounds count as allowed, which admits more and never less.
- Model, 0 wrong: about 5.8 million scored readings at 0 to 50° and 2.2 million at 55 to 80°, f64 and boxed, three rays and four. It leaves out ties that are not transitive.

## 2. Bodies
| Survey at sixths of a turn, 27,000 draws | e91abdc8244 | now |
|---|---|---|
| wrong readings | 27 | **0** |
| draws where the two face orders disagree | 36 | **0** |
| unread, of those scored | 1,724 | 1,594 |

**Newly refused**, answer by answer over 16,000 draws (31,976 readings), half of them or more by touches:

| | readings |
|---|---|
| same | 31,606 |
| answer, now refused | 270 |
| refused, now answered | 93 |
| answer changed | 7, none of the scored ones wrong now |

Of the 270:
- 26 have an edge too tight for `bend_slowly`;
- 103 were right by my reference, 2 were wrong, and 165 it does not score, being in the band's gap;
- of the 95 slow ones that were right, 45 have a pair near 60 or 120°, and most of the rest are three or four edges within a degree of each other. I believe those refuse because an unread pair may now be a tie although a third edge stands between the two. I read that in the code and did not trace it on each.

## 3. Boxes: held
50,000 boxes near the bounds, ε 1e-9 and 1.37e-12: **0 denied**. Refused at w 0.001, 0.02, 0.05, 0.1, 0.15, 0.2: 24, 25, 27, 51, 79 and 91%. At e91abdc8244: 23, 24, 26, 51, 79 and 91%.

## 4. The 48 seeds
Not one wrong answer. Counts moved: 38 readings that were right are now unread, and 81 more that my reference does not score. I compared counts there; the answer-by-answer run is the one in section 2.

## 5. The merge, `half_angle.rs`: right
By reading. The first walk's open readings are held back. They go on the record on the path that refuses because a piece lies on the arc, and are dropped only where every refused piece is *proved* off it, so the answer does not rest on them. If the second walk refuses, it records its own. A first walk that answers leaves nothing, as on main. `far_pass_rows.rs` asks both halves: an answer has no escalation beside it, and a refusal has one. I did not run that row on this head.

## 6. The sixty-degree row: yes, red on the old order
`a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing`, put on e91abdc8244's own code, fails its one assertion. It passes here.

## What else I ran
`arc_interiors`, `ray_order`, the overlap rows and on-vertex, at ε 1e-9, 1e-6 and 1.37e-12: 63 of 63 at each, so the row that the first merge broke is green again.

Probes: `review/10814-X-fit`, with the model and the grid under `review-probes/`.

## Not checked
The slow rows on this head, geom-brep's rows, sweep, the rest of the second merge, clippy, gates, docs, 
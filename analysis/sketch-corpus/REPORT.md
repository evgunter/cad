# Real sketches with constraints: how they order

Numbers and their limits. No recommendation.

| | Onshape (main) | FreeCAD library (second) |
|---|---|---|
| source | SketchGraphs **raw** shard 038 of 128, public documents of 2015–2020 | FreeCAD-library at `398e28462`, 1,100 of 2,891 files at random |
| licence | copyright stays with each author (Onshape terms 1.g.ii); read here, nothing redistributed | assets CC-BY-3.0 |
| drawn | 12,334 sketches, at most 2 a document | 1,574, at most 3 a file |
| taken for the verdicts | 6,000: 5,532 after exact copies are dropped | 1,574: 540 designs after resized copies are dropped |
| trivial, set aside | 39.3% (one rectangle 18.3, all imported 12.4, one curve 6.2, two circles 1.5, points 0.9) | 28.1% |
| not readable by the model | 12.1% (spline, ellipse or conic 4.5, others 7.6) | 6.1% |
| too slow or over 700 unknowns | 78 (1.4%) | 14 (2.6%) |
| **analysed, not trivial** | **2,613** | **341** |

"Trivial" percentages are of the sketches after copies are dropped. The filtered `t16` splits were not used: they leave out large sketches and several kinds. Fusion 360 Gallery was not reached: `fusion-360-gallery-dataset.s3.us-west-2.amazonaws.com` answers 403 AccessDenied (the bucket itself, not our proxy).

## The rules
| | |
|---|---|
| **a** | pin one point, line or circle at a time from pieces already placed. A shared value must be known first |
| **a½** | the same, and half of a known width is known (midpoint, mirror) |
| **a+** | a½, and a step may carry an equated value (equal, midpoint, mirror, pattern radius) that a later relation fixes |
| **b** | a½, and rigid clusters merge: two shared pieces, three sharing in pairs, or a known direction and two relations |
| **b+** | b, carrying as in a+ |

*Two tangent arcs of equal, undimensioned radius, one on each of two known rails:* under a, a½ and b neither arc can be placed, since each needs the radius. Under a+ and b+ both centres are placed in terms of the radius r, and the tangency between the arcs then fixes r. If one arc alone has three relations to placed pieces, every rule places it, and the other arc then has a known radius.

## 1. Share that orders whole, % (Onshape, by number of entities)
| entities | n | a | a½ | a+ | **b** | b+ |
|---|---|---|---|---|---|---|
| *fully constrained sketches* | | | | | | |
| 2–5 | 267 | 88.8 | 92.5 | 96.3 | 97.8 | 99.6 |
| 6–10 | 439 | 59.7 | 70.4 | 85.6 | 96.6 | 99.5 |
| 11–20 | 256 | 41.0 | 54.7 | 79.3 | 94.5 | 98.8 |
| 21–50 | 105 | 37.1 | 47.6 | 71.4 | 85.7 | 100 |
| 51+ | 28 | 35.7 | 39.3 | 53.6 | 85.7 | 96.4 |
| **all** | 1,095 | **59.6** | 69.1 | 84.6 | **95.1** | **99.4** |
| *only the part that is fully fixed* | | | | | | |
| all sketches that have one | 2,553 | 60.1 | 66.0 | 76.2 | 94.7 | 98.2 |
| of these, under-constrained | 1,458 | 60.5 | 63.7 | 69.9 | 94.4 | 97.3 |
| *whole sketch, a free freedom takes its drawn value* | 2,613 | 68.6 | 75.5 | 86.8 | 95.1 | 98.8 |

FreeCAD, one sketch for each design:

| | n | a | a½ | a+ | **b** | b+ |
|---|---|---|---|---|---|---|
| fully constrained | 283 | 29.7 | 36.7 | 59.4 | **79.9** | 95.4 |
| — 2–5 / 6–10 / 11–20 entities | 76/131/67 | 54/27/10 | 64/34/15 | 74/57/52 | 87/86/64 | 96/96/93 |
| the fixed part | 341 | 30.5 | 36.4 | 56.3 | 81.5 | 95.9 |
| whole, free freedoms at drawn values | 341 | 33.7 | 40.5 | 61.6 | 82.1 | 96.2 |

Sampling error at 95%: about ±1.3 points on 95.1, ±2.9 on 59.6, ±4.7 on 79.9. Values carried (b+, sketches that order): Onshape none 87%, one 8%, two 3%, three or more 2%. FreeCAD none 83%, one 15%.

**What remains, and its size** (largest block that needs a simultaneous solve, % of all analysed):

| | ordered | single pieces only* | 2–4 pieces | 5–8 | 9–16 | 17+ | unknowns ≤4 / 5–8 / 9–16 / 17+ |
|---|---|---|---|---|---|---|---|
| Onshape a | 68.6 | 6.6 | 18.0 | 4.7 | 1.3 | 0.5 | 15.4 / 6.0 / 2.3 / 0.8 |
| Onshape b | 95.1 | 0.3 | 1.6 | 1.9 | 0.4 | 0.4 | 0.9 / 2.0 / 0.9 / 0.5 |
| FreeCAD a | 33.7 | 20.5 | 14.1 | 16.1 | 12.3 | 2.6 | 12.3 / 16.1 / 10.3 / 6.5 |
| FreeCAD b | 82.1 | 0 | 2.4 | 5.9 | 7.3 | 2.1 | 1.5 / 4.7 / 6.5 / 5.0 |

\* It would order if the two coordinates of a point could be fixed in separate steps. A block here counts points and lines, so a segment is up to three pieces.

**After eliminating what is linear in the unknowns**, the nonlinear unknowns left in the largest block:

| % of all analysed | ordered | 0 left | 1 | 2 | 3–4 | 5–8 | 9+ |
|---|---|---|---|---|---|---|---|
| Onshape a | 68.6 | 12.6 | 10.3 | 3.1 | 2.7 | 1.6 | 0.8 |
| Onshape b | 95.1 | 0.7 | 0.3 | 0.9 | 1.2 | 0.9 | 0.7 |
| FreeCAD a | 33.7 | 35.8 | 6.7 | 7.9 | 4.7 | 5.9 | 4.7 |
| FreeCAD b | 82.1 | 0 | 0 | 5.9 | 3.5 | 4.4 | 3.8 |

**What fails b** (fully constrained). Onshape: 54 sketches. 47 of them order once values are carried (41 carry one value); those I read were equal spacings with a known total, polygons sized across the flats, and groups centred by an equal gap. 7 fail every rule (0.6%). I read 6 of the 7: 865 (a fillet onto a line whose slope depends on it) and 5724 (a right-angled figure turned until its corners meet fixed lines) look truly simultaneous, and the other 4 I did not settle. FreeCAD: 13 of 283 fail every rule. Of the 7 read, 90, 263 and 298 look truly simultaneous (fillets on a line of unknown angle), 755 is a regular hexagon by equal chords (a gap in my rules), and 3 chains of tangent arcs I did not settle. So with carrying allowed, what still needs a simultaneous solve is at most 0.6% and 4.6% here, and an unknown part of that is my rules.
**Unseen draws.** I found and closed gaps in the rules while looking at the same 6,000 draws. On 1,000 Onshape draws not looked at (430 analysed, 176 fully constrained), fully constrained gives a 53.4, a½ 62.5, a+ 80.7, b 94.9, b+ 99.4; fully fixed 40.9%, redundant 52.3%. FreeCAD has no such check.

## 2. Constraint state (numerical rank at the recorded position)
| Onshape, entities | n | fully fixed | 1–2 free | 3–5 | 6+ | has redundant relations | median number, of those |
|---|---|---|---|---|---|---|---|
| 2–5 | 634 | 42.1 | 30.1 | 18.9 | 8.8 | 32.6 | 1 |
| 6–10 | 944 | 46.5 | 24.6 | 14.2 | 14.7 | 50.1 | 2 |
| 11–20 | 630 | 40.6 | 23.2 | 13.5 | 22.7 | 61.6 | 3 |
| 21–50 | 341 | 30.8 | 22.9 | 14.4 | 32.0 | 75.4 | 6 |
| 51+ | 64 | 43.8 | 18.8 | 6.2 | 31.2 | 85.9 | 12 |
| **all** | 2,613 | **41.9** | 25.2 | 15.0 | 17.9 | **52.8** | 2 |
| **FreeCAD, all** | 341 | **83.0** | 8.8 | 4.1 | 4.1 | **39.0** | 2 |

Redundant but consistent, by count (Onshape): none 47%, one 13%, two 15%, 3–4 10%, 5–8 6%, 9+ 9%. Without mirror, pattern, offset and projection (n = 1,695) 43.2% still have some: mostly a second parallel, perpendicular or point-on-line. Fully fixed with nothing redundant: 18.1% Onshape, 53.7% FreeCAD.

## 3. Kinds and sizes (whole draws: 12,334 and 1,574)
| % of relations / % of sketches | Onshape | | FreeCAD |
|---|---|---|---|
| coincident | 45.4 / 87 | coincident | 28.5 / 86 |
| mirror | 7.5 / 9 | tangent | 10.3 / 35 |
| horizontal, vertical | 11.3 / 64, 39 | horizontal, vertical | 19.7 / 78, 67 |
| distance, length | 9.7 / 44, 34 | distance x, y | 15.5 / 69, 75 |
| parallel, perpendicular | 8.5 / 41, 44 | equal | 8.6 / 45 |
| projected | 3.4 / 9 | point on object | 7.7 / 46 |
| tangent | 3.2 / 14 | symmetric | 4.1 / 31 |
| midpoint; equal | 2.8 / 28; 1.6 / 11 | radius, diameter | 4.3 / 48, 11 |
| diameter, radius | 3.1 / 32, 9 | angle | 0.6 / 7 |
| offset; angle | 1.0 / 5; 0.4 / 5 | parallel, perpendicular | 0.3 / 2, 2 |

| | median | 75% | 90% | 99% | largest |
|---|---|---|---|---|---|
| Onshape entities; relations | 5; 12 | 10; 25 | 23; 53 | 142; 232 | 2,349; 2,387 |
| FreeCAD entities; relations | 7; 20 | 9; 26 | 16; 36 | 50; 98 | 135; 399 |

- Holding a spline, ellipse or conic: 4.9% Onshape, 0.3% FreeCAD.
- **Relations that equate with no value given** (equal, midpoint, mirror or symmetric, offset pair, pattern): in 57% of the analysed Onshape sketches (median 1, 75% 3, 90% 9; by size 31, 55, 71, 84, 88%) and 66% of FreeCAD's (median 2, 90% 6).
- 30.6% of Onshape's relations were left by a tool (mirror, fillet, use, pattern, trim), and not placed by hand.

## 4. Two-root steps, in the sketches that b orders whole
| | Onshape (2,484) | FreeCAD (280) |
|---|---|---|
| sketches with any | 69% | 85% |
| per sketch: median, 90%, max | 2, 8, 52 | 4, 11, 23 |
| which side of a line (distance, gap or tangency) | 57% of the steps | 83% |
| which way along a line (a length) | 27% | 10% |
| which crossing of a line or circle with a circle | 13% | 6% |
| which tangent line, or a circle by three relations | 3% | 1% |
| **every** two-root step is a side of a line | 35% of the sketches that have one | 65% |

- About 55% (Onshape) and 71% (FreeCAD) of the "side of a line" choices come from a size, and the rest from a tangency, an equality or a halving (fully constrained sketches only: 697 and 227).
- Onshape records a side on 99% of its distances that touch a line of the sketch (10,759 of 10,825), and no inside or outside on any of its 10,096 tangencies. FreeCAD's x and y distances are signed by the order of their points.
- Cluster merges are not counted. They occur in 53% and 57% of the sketches, and each can hide a mirror-image choice, so these counts are **low**.

## 5. What limits these numbers
"Ordered" says that steps exist, and not that they pick the right root. The directions below are my judgement except where a number is given.

| limit | pushes |
|---|---|
| Public Onshape documents are full of learners' and abandoned work | under-constrained share **up**, size **down**, ordered share probably **up** |
| Onshape adds relations while drawing, and its tools add more | redundancy **up**, ordered share **up** (more to pin from) |
| An external reference does not say vertex or edge. On 220 sketches: read as vertices where I assume an edge, full 41% (from 38); all as edges, 30%. Fully constrained a 63 / 49, b 92.3 / 92.5 (from 59, 92.8) | full share ±8, a ±7, **b under 1** |
| FreeCAD's library is parts made to be reused | full share **up**. Families of one design differ: counting every size, b is 75.2 and b+ 81.4 of 747 |
| FreeCAD's polygon tool says "regular" only by equal chords. I name the rotation; without that b is 79.2 for 79.9 (72.8 for 75.2 counting every size) | b up slightly |
| Too slow or large (78 Onshape). Of 16 slow ones rerun with more time, b ordered the fixed part of 11 (5 of those have no fixed part) | b **up**. If all 78 failed, whole-sketch b would be 92.3 |
| Splines, text and relations I could not read (12%) are left out | probably ordered share **up** |
| The recorded position can be a double root, where rank calls a fixed piece free (in 2% of sketches) | full share **down** slightly |
| b still lacks some inferences, and free freedoms are chosen greedily | b, and the "whole" rows, are **lower** bounds for closed form |

## 6. Checks
- 13 small sketches worked out by hand agree on freedoms, redundancy and rules a, a+, b, b+ (`fixtures.py`). They include K3,3 of nine lengths, which stays one block of 8 unknowns. One hand answer (the slot) and one fixture (the tangent chain) were wrong at first and were corrected.
- 23,474 dimensions and directions in Onshape were compared with the recorded geometry before use: 28 did not match. 25 are distances between circles; the 24 whose circles are not concentric are of a kind that the model refuses.
- Rules against rank, and against a push along each claimed freedom with a Newton return (`check.py`). Onshape, 2,643 sketches: b pinned 13,334 points and lines. Rank agrees on 12,997, and calls 337 free, of which 332 did not move (double roots). In all 21 pinned pieces moved, in 3 sketches (0.1%), which are in doubt. FreeCAD, 1,018 sketches: 1 in doubt.
- The rules use the drawn coordinates only to test for parallel or coincident pieces, to test that three relations on a circle are independent, and to find which pieces are fixed (null space). The ordering itself is on the graph.

Rerun: `extract_onshape.py` or `freecad.py`, then `run.py` in slices, `summary.py`, `census.py`, `check.py`, `sides.py`, each with `python3 -I` and numpy, scipy and zstandard. Slices of 500 take 2–4 minutes on a busy machine. Here "a½" is `ah`.

# Round 3: Q survives, stated per wall

## Recommendation

**Q, with its sentence written per wall and not per hollow** (`likely`). I withdraw P. A wall's inner side follows its moved face to the hollow's edge with the opened face's moved copy, `t` below it, and goes straight out from there along the opened face's normals; where the moved face leads outward it is followed all the way. Each wall is ended by itself, as in round 1.

I tried to break Q on the seven points. It bends at four places, all of them in how the rule is written, and none in what it gives on ordinary parts.

## 1. The three properties together: PR 10989's argument was wrong

Q has all three (`sure`, on sections worked by hand; I ran none of the other designer's scripts).

| Varied | Q gives | Jump |
|---|---|---|
| upright side, plain box | rim `t` wide, in the opened face | |
| round, crease going to smooth, r > t | side straight down from where the moved round is `t` deep; at tangency that is the round's edge, as square today | none |
| 45° chamfer, leg L | L ≤ 0.586t: rim from L to `t`, inside straight. Above: rim 0.414t wide, side `t` high, then the moved chamfer | none at 0, none at 0.586t |
| chamfer at angle β to the opened face | rim `t·tan(β/2)` wide: `t` at 90° (the box), 0.414t at 45°, nothing at 0 (a kept strip of the top: the side stands at the edge) | none at either end |
| side leaning in by a | rim `t(1 − sin a)/cos a`: 0.92t at 5°, 0.77t at 15°, 0.41t at 45° | none at a = 0 |
| corner of two walls, any leans | both rims in one plane; the inner outline turns one corner | no step |

**Where the argument failed.** PR 10989 said "two walls' ends agree at every corner only if they stop equally far below the opened face... a flat rim on a box makes that distance zero, and a smooth edge makes it `t`". It took a wall's end to be one surface, reached at one depth. Q's end has two parts: a rim at depth zero and a side that starts at depth `t`. On the box the side has no height of its own (it is the moved face); at a smooth edge the rim has no width. Both numbers hold at once. My round-2 claim that the chip or a refusal is forced made the same mistake: I fixed "a slanted wall is `t` thick up to an end square to itself" and did not ask whether that should hold. What Q gives up is that thickness, in the last `t` of a wall that leans in.

## 2. The definition on sets: the per-hollow sentence fails in three places

"The hollow at depth `t` taken straight out, together with what the moved faces leave above it" is not the right sentence (`likely`).

- **A kept strip of the top, coplanar with the opened face.** The hollow's ceiling under the strip is hollow at depth `t` too. Taken straight out it removes the strip's wall. The prism must stand on the hollow's *copy of the opened face*, bounded by the moved edge.
- **A corner where one wall leans in (a) and its neighbour leans out (b).** The two regions joined leave a block of wall in the corner of the mouth, about `t·tan b` by `t·tan a` in plan: a jog in the rim's outline. At 5° and 5° it is 0.087t by 0.087t. Per wall there is none: the hollow is what lies past every wall's own inner side.
- **A tray no deeper than `2t`.** No hollow at depth `t`, so nothing is taken out, and the result is flat's or nothing. Per wall the side still stands on the line where the two moved surfaces meet, and stops on the floor's wall. Otherwise Q refuses as mitred does, and the opening at 2t jumps to a refusal.

Per wall, the rest holds. At a re-entrant edge walls are what lies in both, each with its end, as the page says. A pocket or a void under the opening is ended by the clearance refusals that exist. A boss standing in the opened face ends in that face's plane facing down, which is flat's result and the page's. A region above depth `t` that is not over the hollow (a flange thinner than `2t`) is what flat makes there.

## 3. An opened face that is not flat

The side is what the opened face's normals sweep along the hollow's edge. Over a flat opened face that is a straight extrusion of any edge: a plane, a cylinder, an elliptic cylinder, or a spline swept straight. Over a cylinder or a sphere it is the family `square_end.rs` has: a plane along a ruling, a plane, cylinder or cone along a circle about the axis. Along any other edge of a curved opened face no kind states it, and Q refuses. That is the class of today's elliptic-edge refusal, moved from the kept face to the opened one. A flat opened face, the common case, never refuses for this; today's square does, along an ellipse. Where a wall leans in over part of an edge and out over the rest, the side ends on a conic through the two upright points. (`likely`; not checked against the kernel's surface kinds beyond the page.)

## 4. Two opened faces that share an edge

Per wall: a wall has an end at each opened face, and is what lies behind both. At 90° an upright wall is flat's. At other angles the two sides of one wall meet in a line that runs out from the hollow's corner. The block within `t` of both opened faces belongs to no kept wall and is hollow. I did not work an L of opened faces on numbers; per wall I see no new case, and per hollow the two prisms overlap without harm. (`unsure`)

## 5. How thin, where, and who minds

Only a wall that leans in is thinner, only in its last `t`. Square to its face at the rim: `t/(1 + sin a)`.

| Lean in | Q, at the rim | P | flat |
|---|---|---|---|
| 5° | 0.92t, rim level | `t`, rim dips 0.09t, steps at corners | `t`, rim level and 1.004t wide |
| 15° | 0.79t | `t`, dips 0.26t | `t`, rim 1.04t wide |
| 45° | 0.59t | `t`, dips 0.71t | `t`, rim 1.41t wide |
| smooth | as P | as Q | refuses |

Behind a 45° chamfer of leg 0.3t to 0.59t it thins from `t` to 0.59t, which is what shelling first and chamfering afterwards gives. A person minds 0.59t at the lip of a 45° shoulder. For that part flat is the mode, and it is clean there. Nobody minds 8% at a 5° draft.

## 6. Shelled again, and filleted

- **Rims** are one plane, so the mouth corner that stops today's square from shelling again (four planes at a step) is gone.
- **A new vertex of four faces** stands `t` below the rim where two walls that lean in *differently* meet: two sides and two moved faces. Moved in again by d, the two bends shift by `d·tan(a/2)` each, so the vertex parts into a short edge. Equal leans, or one wall upright or outward, have three faces there. Better than P, not free.
- **The bend** is a convex crease of angle a. At a lean near nothing it is a face `t` high almost in the plane of its neighbour, which needs the same band rule as today's "a square end no length from the flat one is the flat one".
- **Filleting the mouth** meets planar loops at 90° inside. Easier than P's dipped rims.

## 7. Flat and mitred beside Q

- **Flat is still needed, for less.** It now differs only at a wall that leans in, where it alone keeps `t` to the rim with no bend. The lid-height reason for it is gone, since Q's rim is at the drawn height too.
- **Mitred** stands on the same line `t` below and cuts back to the body's edge, where Q goes straight out. It keeps its one use, panels that fit.
- **What no mode then gives** is a wall `t` thick ended square to itself. That is a sheet's end, and Ev placed it with thickening a surface (PR 10989, last comment).

## Breaking P

P refuses the everyday small chamfer in a band, or every small break. A 1.2t chamfer still builds an end 0.9t proud, which is the body Ev called odd. It keeps the corner steps, the refusal at three ends of different heights, and a cup that will not shell again. Its one gain is the full wall at a narrowing mouth, which flat also gives wherever the rim is not too wide.

## What moved me, and what would move me back

- **Moved:** the two-part end is a fact about the argument in PR 10989, not about Ev's comment. I had named "straight up from the hollow" in round 2 and dropped it for the bend at walls that lean out. Following the moved face there removes that, and I had not tried it.
- **Back to P:** if a wall `t` thick up to its end matters at a narrowing mouth more than a level rim, or if curved opened faces refuse far more than I expect.

## Where we may still differ

**The sentence: Q is a rule for each wall's end, not for the hollow.** The two give different bodies at a kept strip of the top, at a corner of an inward and an outward lean, and at a shallow tray.

> **Square**: square to the opened face. A wall's inner side follows its moved face to the edge that the hollow has between it and the opened face's moved copy, and from there goes straight out along the opened face's normals. Where the moved face leads outward it is followed all the way. Every rim lies in the opened face. Each wall is ended by itself.

**Needs first:** a closed hollow where the wall uses a face up (the row PR 12367 files). Without it Q refuses every small chamfer and round, as today.

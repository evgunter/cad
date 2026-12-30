# Round 3: Q with its definition mended, against P

## Recommendation

**Q, stated for each wall and not as one set** (*likely*). My round-2 sentence, "whatever lies straight out from the hollow at depth `t`", breaks in three places and has to go. My "never under t/2" also understated the thinning (item 5). The mended form:

> **Square**: a wall ends square to the opened face. Where it leans in over the opening, its inner side follows the moved face to where that is `t` below the opened one, and goes straight out from there. Any other wall follows its moved face to the opened one.

*Leans in* is one reading along the edge: the outward normals of the wall and of the opened face have a positive product. PR 10930 already reads it to tell its two ends apart. At zero the two ends are one, so it is no threshold. Angles below: `a` is how far a wall leans in from upright. Figures: `round3.py`, `straight.py`, `corner2.py`; sections of flat faces unless said.

## Breaking Q

**1. The three properties do hold together, for creases that turn outward** (*sure*). PR 10989's argument gives each wall *one* strip, from the edge to a place on the moved face. For ends to agree at a corner, those places must be equally deep. A box's flat rim then forces depth 0, and a smooth edge forces `t`. In Q the end has two parts, a level rim and a straight side. The place is `t` deep for every wall that leans in, and on a box the straight side lies in the moved face, so the rim is still flat. **The argument fails at "one strip".** The other report's version fails at "stands below a rim": in Q the chamfer's end *is* the rim.

| limit | Q |
|---|---|
| crease to smooth | rim width `t(1 − sin a)/cos a`: 0.41t at 45°, 0.09t at 80°, then 0. The straight side stays `t` deep |
| 45° chamfer, leg to 0 | the box |
| leg to large | from 0.59t up the inner side jogs in by the leg less 0.59t, `t` below the rim. At 1.2t it is the chamfer's own end |
| chamfer's angle to the opened face's | the smooth end, at the chamfer's edge |
| chamfer's angle to the side's | the side's own end |
| two at one corner | goes to the unchamfered corner for three pairs of leans, with no step |

Depth `t` is not a free choice: a smooth edge needs `t`, and level corners need one depth for all.

**2. As one set it is not well defined** (*sure*).
- **A kept face that rises from the opened one** (a boss, a plateau, the wall of a pocket whose floor is opened). Columns that run on up to the opened face's plane eat the kept wall: at a 5° rise it is 0.04t thick at 0.5t from the edge. Columns that stop under the opened face leave a skirt `t` long hanging below an upright boss. *Mended:* the wall ends in the opened plane for a width `t·tan(g/2)` at a rise of `g`, then goes straight in. At 90° this is flat's end and P's. **It leaves a sharp edge of angle `g` where P leaves a square one: P is better here.**
- **A tray between `t` and `2t` deep** has no hollow at depth `t`. Read as a set, a side 20° in would have a rim of 1.06t at a depth of 1.5t, and 0.70t just past 2t. *Mended:* the moved face is read, not the hollow. The side stops at the floor's wall.
- **A piece of hollow above depth `t` with none below it** (over a void, over a narrow wedge) is what the moved faces leave there, as in flat and in P.
- **A pocket, or a boss in the middle**, is walls like any other. A boss cut off from the rest is a second solid in every mode.

**3. An opened face that is not flat.** The side runs along the opened face's normals.

| opened face | edge that turns with it, or runs along it | any other edge |
|---|---|---|
| plane | plane, cylinder | the straight sweep of a curve: an elliptic cylinder, or a spline |
| cylinder | plane | no kind; refuses |
| sphere, cone | cone | no kind; refuses |

P has the first column too. On a *plane*, which is most openings, Q has a surface at every edge, where P refuses an elliptic one. Q's inner edge there can still be a marched curve. (*likely*; kinds read, not run)

**4. Two opened faces that share an edge.** Each side plane bounds the wall, and at 60°, 90° and 135° they meet at one point of the moved face, `t` below both. With unequal leans (15° and 5°, at 90°) they reach the shared edge at 0.77t and 0.95t, so the nearer one takes the corner and the rim's outline has one extra corner. No step. P's two strips meet in one line there, which is neater. At a *re-entrant* shared edge (an L) Q's sides must run on until they meet, as the page says of ends today. Without that a step of 0.27t is left at 15°.

**5. Thinness.** Least distance from the inner side to the wall's own face, at the rim:

| lean in | Q | P | flat | P's dip / its reach past the edge | width of flat's rim |
|---|---|---|---|---|---|
| 5° | 0.91t | t | t | 0.09t / 1.00t | 1.00t |
| 20° | 0.66t | t | t | 0.34t / 0.94t | 1.06t |
| 45° | 0.29t | t | t | 0.71t / 0.71t | 1.41t |
| 60° | 0.13t | t | t | 0.87t / 0.50t | 2.00t |

It is `t(1 − sin a)` at the rim and grows to `t` at depth `t`. **Q uses exactly as much material as P:** what P hangs over the opening and what Q puts under the rim are congruent triangles. At a drafted mouth (1° to 5°) nobody minds Q. At 45° someone who needs strength at the lip minds, and has flat. Someone who puts a lid on minds P's dip.

**6. Again, and with fillets.** Q adds one face and one bend to each wall that leans in; the bend's angle is the lean.
- **Shelling again.** Where a wall that leans in meets an upright or outward one, Q has three planes at each corner of the mouth, which move. Where two lean in unequally it has four through one point, which part when moved, so Q refuses there as P does. P has four wherever two ends differ. The all-rounded block refuses in both.
- **Filleting.** Q's rim lies in one plane, with no steps for the fillet to cross. The rim's width bounds the radius: 0.92t at 5°, 0.41t at 45°. P gives the full `t` but runs into its steps.
- **Small faces.** Q's are the jog of a chamfer just over 0.59t, and the side at a very small lean, where the band has to call it flat or refuse, as it does for P's strip.

**7. The other modes.** *Flat* differs from Q only at a wall that leans in: full thickness, no bend, a wider rim, and a refusal at smooth edges. Keep it, for strength at a lip. *Mitred* shares Q's place `t` deep and cuts back to the edge. It alone makes pieces fit together.

## Breaking P

- **Its narrow refusal takes in every edge-break at a mouth that leans in**, by that report's own table. A 1° draft with a chamfer of 0.1t refuses over a sliver 0.002t high. Narrowing mouths with broken rims are ordinary, and they are the parts square was made for.
- **Its line is not monotone.** At an upright side a leg of 0.2t opens, 0.5t refuses, 1.2t opens.
- **Its wide refusal** turns down any round smaller than the wall.
- **The point stays where it does not refuse:** a chamfer of 1.2t reaches 0.91t past the side's inner face, as a point below the opening.
- **It keeps** the dip, the steps, and the face carried on to an opening it does not touch. Q needs a carried-on moved face only where a wall stops short of depth `t`.
- **In its favour:** full thickness everywhere, square edges beside a rising face, neater corners between two openings, and it is what Ev agreed to.

## Where I stand

- **Q over P: *likely*.** For creases that turn outward and one opened face, Q has no jump, no step, and no refusal that comes from its definition. P has all three.
- **What moved me this round:** Q is weaker than I said. It is a rule for each wall, with a sign to read, and not one set. It is thinner than I said, and it is worse beside a rising face. None of that brings back the chip or P's refusals.
- **What would change my mind:** Ev saying that full thickness at the lip is what *square* is for; or a count over real parts in which walls that lean in by more than about 20° are common and broken rims on them are not.
- **The sentence on which the difference turns:** *where a wall leans in over the opening, is a level rim at the height that was drawn worth a wall that thins over its last `t`?*

**For Ev:** show Q, P with the wide refusal, and P with the narrow one. Draw a 5° mouth, a 45° mouth, a chamfer of 0.5t and one of 1.2t. Say plainly that PR 10989's "nobody can have all three" was wrong, and why. If Ev wants both, Q can be a fourth mode beside today's *square*, at the price of one more choice.

**Not checked:** nothing was run in the kernel. Curved walls, item 3's kinds at general edges, and item 6 are reasoned, not built.

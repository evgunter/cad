## For Ev

**Position now: no sentence. I withdraw the one I proposed in round 3.** Written out, the apices' offset does two different things to one reading, and each is already covered by a sentence of "Float rounding" as it stands. The other report is right that the offset is a term of the margin; it is not right that this is all of it. Confidence: the algebra below is sure; that the two sentences cover it as written is likely (I read the first as a requirement, the stricter reading).

**The reading, written out.** A ray leaves apex `q` along unit `u` and runs to reach `r` from `q`. Its point at length `s` is `q + s·u`.

- *Ray against a plane through `p`, unit normal `n`, `|q − p| ≤ g`.*
  - Truth: the sign of `D(s*) = s*·(n·u) + n·(q − p)`, at `s*`, the length along the ray where the part both run ends.
  - The code decides `l·(n·u)`, at `l = r_lo` and `l = r_hi`.
  - `g` enters the **margin**: the added term `n·(q − p)`, at most `g`, factor 1, the same at every length.
  - `g` does not enter the arm while the ray's own reach is the lesser extent: `s* = r`, measured along the ray from its own apex, where it was read.
  - If the plane's sector has the lesser extent `A`, read at `p`: the ray leaves that part at `s*` within `[A − g, A + g]` (the triangle inequality). Then `g` enters the **arm** too: its bounds widen by `g`.
- *Ray on `q1` (`u1`, `r1`) against a ray on `q2` (`u2`, `r2`), in a plane of normal `m`, with `w = m × u2`.*
  - Truth: the sign of `s*·(w·u1) + w·(q1 − q2)`.
  - The code decides `l·(w·u1)`, `l` the lesser of the two reaches at each bound.
  - Margin: `w·(q1 − q2)`, at most `|q1 − q2|`, factor 1. That distance is at most twice the tie when each apex is within the tie of `p`.
  - Arm: `s*` is measured from `q1`. Where `r1` is the lesser, `s* = r1` and nothing widens. Where `r2` is the lesser, it was read at `q2`, and from `q1` it is known only within `|q1 − q2|`: its bounds widen by that distance.

So `g` enters both, as two acts on two terms. The margin act is always there. The arm act is there only for an extent used at an apex other than the one it was read at; a ray's own reach never widens.

**(a) Which is which.**

- `Reading::tied` is the margin act: a slack in metres, the lever untouched.
- `EdgeReach::placed_at` is the arm act: the other reach re-read at this apex, its bounds widened by the distance. It also carries the gap into the decision, so its door (`decide_at_lever_off`) does the margin act as well.
- They are not two rules for one act. They are two acts. The margin act has two homes (`metric`'s slack, the both-bounds door's gap); that is one act written twice, and it is the unit's to make one. Today's link needs only the margin act: its rays are points, and both the direction and the length of `r − p` are taken from `p`. Under the agreed state a ray keeps its direction and reach as read at its own apex, so the arm act becomes owed wherever the lesser extent is the other apex's.

**(b) Do the existing sentences license it as written? Yes, both.**

- "Any point is sound provided the datum and its lever are read at the same one" covers the arm act, and requires it: a reach used at another apex must be re-read there, and widening by the distance is that re-read, from below and from above.
- "A length that is the reading itself (a residual, an offset, a stand-off) is the margin" covers the margin act: `n·(q − p)` is an offset in the reading.

**(c) No sentence.** My round-3 sentence said those two things in one breath; it added nothing the text lacks. The sentence proposed in round 2 named a constant ("twice that tie") that belongs to one site's derivation. What is owed instead is in the unit's code and docs, not ratified text: the charge is the distance between the two apices compared (at most twice the tie), derived for directions (today's "twice" was derived from drawing a point in to a ray's real point, which a cone of directions does not have); and a reach used at another apex goes through `placed_at`.

## For the orchestrator

- **What moved me.** The other report's classification of the offset as a margin term is correct for the term it looked at, and it is the term `Reading::tied` handles. Writing `s*` out is what shows the second act; "whatever the arm" in that report is true of the added term and not of where the common run ends.
- **Size of the arm act, so nobody over-builds it.** Widening changes the reading by at most `g·|n·u|`, never more than `g`. It matters only where the reach is itself near the tie (an edge about as short as the tolerance). Folding it into the margin as a second `g` is also sound and looser; `placed_at` exists and is exact about it (it floors the lower bound at zero), so I would use it and not fold.
- **Where the two homes of the margin act differ:** `metric::settle_as` leaves a Zero to the band; `decide_at_lever_off` holds the Zero to `m ± gap` as well. Which the link's cones want is the unit's to state; the row `two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units` collects such doors and does not yet name this pair.
- **Not settled, inherited:** for a curved edge the charge bounds the tangent rays, not the edge (part B's row). `D(s)` above is exact for a line and first order for a curve.
- **A choice the unit has that I did not weigh:** with unit directions the offset `n·(q − p)` is computable exactly, so the cone could add it to the reading and charge nothing. `Reading`'s doc gives the reason it is a slack today (a definite sign must hold over every point within the tie, since the two keys were decided one point). I would keep the slack.

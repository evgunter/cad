# Round 2: how far a closing crease's end may concede (designer A)

**I change my recommendation to B's rule, for a different reason than B gives, and with a different question for Ev.** My rule ("concede only where the faces close within ε of the vertex, along the edge") should be dropped, and so should a third rule I tried.

Terms. **Margin** m(t): sine of the faces' angle at point t times the lever arm; a distance. **In band**: |m| ≤ ε; **decided**: |m| ≥ Kε, K = 10. **Adverse**: against the crease's sign. **Closing place**: where the margin is zero on the edge's curve, extended if need be. **Conceded**: not held against the crease.

## 1. What moved me

**The argument that settles it is in neither report: my rule decides a sign inside the band.** Edges (i) and (ii) start at −0.9ε and +0.9ε. The kernel reads both as Zero. A rule that refuses one and accepts the other has read a sign the band says it does not have. (**sure**)

My rule hid this by reading a place instead of a value. But a closing place is known only to ε/rate, and at 1e-6 rad that is 1 mm. "Within ε of the vertex" is therefore stable under moves of ε only where the rate is about 1 per unit length. An edge starting *exactly* at the tangent point passes my rule, and a body within ε of it fails. So the fixed angle I meant to avoid comes back.

| argument | does it move me? |
|---|---|
| B: a length bound is a fixed angle | Not as written: my rule passes exact closings at every angle. Yes once the place's own uncertainty is counted, as above. |
| B: restriction; cutting off the worst part must not lose the crease | Yes. Edge (iii) decides it. |
| B: two edges with the same m(t) must not differ by which factor made it small | Yes. It removes the apex special case. |
| B: bound only the adverse part | Yes. An in-band value on the crease's own side contradicts nothing. |
| B: "Ev has ruled on this geometry" (PR 4335) | Partly. It rules that no decision reads the length. Its cells share a vertex by topology and it is about their distance; it never considered a sign that is adverse beside the vertex. |
| B: the borrowed rule bounds distance *across* the separator | Yes. C7's "within ε of the vertex" is agent wording and misstates it. |
| Mine: a move within the band can put a turn inside a (iii)- or (iv)-type edge | Withdrawn. It is equally true of an edge that starts exactly at its closing, which I accepted. |
| Mine: cutting an edge at an interior dip gives two creases of an edge refused whole | Stands, but does not decide this. See "Left over". |

B's report does not say that its rule keeps edge (i) a **convex** crease over 0.9 mm where the stored surfaces lean the other way. Ev should be told that.

## 2. What a crease claims along the edge

**That the faces are nowhere more than ε on the wrong side of it, and decidedly on the right side somewhere.** It is not a claim about the sign at every point beyond ε of the vertex. (**sure** that the pointwise reading fails; **likely** that Ev will read it so)

- Ev, PR 4335: "i think i only care about the minimum (signed?) distance being definite?", and any scheme should be "consistent with not caring about distances < eps elsewhere". A signed distance is exactly this reading; a sign at each point is what Ev called "misformulated".
- Ev, PR 9727: both rules there "follow directly from 'geometry has to be correct to within epsilon'", and the trouble was "specific ways of achieving that … made into rules". A distance *along* the edge to the closing place is such a rule.
- `[tolerance.epsilon]`: a reading is right "where what it decides is true of the geometry to within ε". Move the faces of (i) by 0.9ε and it is a strict crease, so the claim is true to within ε.
- **Against:** 9727's body says a crease is correct "only if every body within ε of this one has that edge too". Read point by point, that fails near the end of *every* crease that closes, the 90° mitre included. It can only be meant of the whole edge, by its greatest parting, and so read it agrees. That sentence is agent-written.

## 3. The four edges (ε = 1e-9)

"Main" is measured. "Mine" is measured for (i), (ii) and (iv), derived for (iii). "B" is measured on B's prototype for (iii) and (iv), and derived for (i) and (ii), where B's concession is main's.

| edge | main | mine | B | right |
|---|---|---|---|---|
| (i) 1e-6 rad cylinders from 0.9 mm before the tangent point | crease, convex | mixed | crease, convex | **crease** |
| (ii) the same from 0.9 mm after | crease | unread | crease | **crease** |
| (iii) 1e-3 rad over (1e-6, 1) | in band | unread | crease | **crease** |
| (iv) 3.3e-7 rad over (1e-3, 1) | mixed | mixed | crease | **crease today** |

- **(i)** The adverse value is 0.9ε, so no reader can tell it from zero; the rest of the edge is decided. Trusting the sign gets the lean wrong over 0.9 mm by under 1e-9 m. Starting more than 1 mm before, the adverse value passes ε and the edge is no crease: unread to 10 mm, mixed beyond (derived). That is the usual three-way answer.
- **(ii)** The sign is right everywhere. My verdict was simply wrong.
- **(iii)** The sign is right everywhere and all 7 stations are transverse. Refusing it is the worst result of either rule, and it is mine.
- **(iv)** The sign is right everywhere, and the margin reaches about 1.6e-7. Once 9727's meter is built this is a **tangency** along its whole length (hand computed), so P3's test should then be re-pinned at a steeper angle. (iii) stays a crease under that meter.

**What consumers do with the sign (read in the code, not run):**
- **The blend** (`blend/battery.rs`: `resolve_link`, `ball_side`, `signed`) picks one ball side for the whole edge from the convexity, so it is the consumer to fear. It cannot build on (i): `curved_arm` takes only circle and line edges with supports coaxial or co-ruled within the band, and (i) is an ellipse. Its accepted pairs have a constant angle, to within ε, along the edge.
- **The embedding check** (`injective.rs`, `held_to_turns`) refuses `TurnContradicted` where a face lies on the wrong side of a crease. At a shared edge it first requires the departure to part past the band (`parts`), so the adverse stretch of (i) gives no side to contradict. The worst case is a refusal, never a wrong acceptance.
- So I found no consumer that gets (i) wrong by more than ε. I did not audit every caller. (**likely**)

**The third rule I tried:** concede any own-side value, but refuse a sign change more than ε inside the edge. It fixes (ii) to (iv) and differs from B only on (i). It loses because it must tell −0.9ε from +0.9ε.

## 4. Recommendation

**B's rule.** At any end, concede the adverse part of the margin up to ε, as a distance between the faces. Decide the first order that is not zero with the crease's sign. Read no length and no closing place. A station whose margin is not decided there refutes nothing; a station decided *adverse* still refutes. `Closes`, the end reading's use of `Ruling::apex`, and `edge_touching` go.

C7's end sentence becomes:

> A crease's sign is a claim about distance: the faces are nowhere more than ε on the wrong side of it, and are decided on the right side along the edge. So where the margin (the dihedral's sine at its arm) is not decided at an end of the edge, that end is read one order down, as a side is read at its order of contact ([topology.tiers]): what the lower orders there carry against the crease's sign is conceded within ε, as a distance between the faces, and the first order not zero there is decided with the crease's sign. How far along the edge the margin stays undecided is a level set that no decision reads, and a station in that stretch refutes nothing unless it is decided against the crease. Today's means: orders one and two are read, and an end undecided at order two is unread.

**"Flat or folded": B is right, the sentence is false at an apex since 9695.** (**sure**) It says the faces "then close at that vertex", flat where the cosine is positive and "folded otherwise". At a cone's apex only the arm closes. A 90° edge has cosine zero, so C7 calls it folded and hands the vertex a tie that is not there. A cut-off end such as (iii) would be misdescribed the same way. Replace the opening with: "Where it is the angle that closes there, and not only its arm, the faces close at that vertex: flat …". This is a correction of fact and needs no ruling.

**The one question for Ev:**

> **Is a crease's sign a claim about distance (the faces are nowhere more than ε on the wrong side of it) and not a claim about every point of the edge?**

Tell Ev what each answer does. On yes, (i) is a convex crease although its first 0.9 mm lean the other way by under 1e-9 m, and an ordinary 1e-3 rad crease starting 1 µm from an apex is accepted. On no, (i) must be refused while (ii) is accepted, which means reading a sign inside ε. I would not write B's "as you ruled (PR 4335)" into the question: Ev did not rule on an adverse sign there. Cite it in the body for the length.

**Left over.** By the same principle a margin that dips into the band *between* the ends and returns on the same side is also a crease. Both rules still call it mixed, which refuses more than it must but asserts nothing false. The PR body should say so, so that a yes is not read as settling it unawares.

## Confidence and evidence

- No length bound, and no closing place read: **sure**. Any end, adverse part only: **sure** on principle, **likely** on B's prototype, which was tested only in part of `geom-brep`.
- Stations in the stretch refute nothing: **likely**; neither of us built it.
- No new probe was run this round: no claim turned on one. My round-1 test runs were of the dropped rule and are no evidence for B's.

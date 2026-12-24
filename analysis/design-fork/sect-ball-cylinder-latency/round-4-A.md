# Round 4, designer A: I hold, less firmly than in round 3. `likely`, close
**B's cost by the loop is right, and a fit alone does not answer it.** After the savings I named in round 3 (no search for the branch, each contact read once), a pipe loop costs about 2.3 × 10⁹ instructions, down from 3.6. Ten pins, 20 loops, are then about 47 × 10⁹: some 3 s on one thread, against perhaps 0.3–0.4 s at `Spiric`'s rate. All of it is subtraction and extrapolation; nobody has timed ten holes.
**Why I still hold.** (1) Loops are independent, unlike the spans of one loop, so they suit [determinism]'s indexed parallel map: under 1 s on four cores if the work divides well. My round-0 objection to threads was about one hole. (2) The fit is owed whatever we decide, and the kind can be added later with nothing undone, so ten holes can be timed before anything is settled. (3) `Spiric`'s 0.19 a loop is for flat cuts, with an exact image on the plane; nobody has a figure for two curved faces.
**What I give up.** "Never for speed alone" was too strong, and it contradicted my own condition for moving. C's "while the fit meets the mark" is the honest form, and I sign it.
**What would move me:** ten pins through a pipe, timed with those savings and with loops in parallel, still at a second or more on four cores, with the profile spread over per-span work. Then one kind for the class, as B has it.
- **What weighs on B's side, in B's terms:** many-holed parts are ordinary, each loop costs perhaps ten times more fitted, and that factor lies in the per-span work, which fixing readers does not remove.
- **The judgement of worth left between us:** whether a large factor in *time*, on parts that are still answered correctly, is worth a second method kept for good in each reader of curves. B says yes; I say only once the general route is shown to miss.

## One wording for C and me
> **A curve has a kind of its own where someone states it, or a reader takes from it, something that no spline within ε can give: a radius, an axis, a centre to mate to, an entity in a file. Time does not earn a kind while the general route meets the mark on ordinary parts.**

It drops C's clause on parameter boxes. A fit has a meaning there when the curve has a formula: knots chosen once, points taken from the formula at the scalar in use. B reached the same independently. C has not yet agreed to this wording.
## Exact text for C1
- **Opening**: "**C1 — An edge's description says which curve it is, and its carrier is a curve held within ε of it.** Where the pair has a formula for the curve, the formula is read at the intersection, at the scalar in use. It names the curve and gives a fit its points."
- **Kinds**: the rule above, then: "So line, circle and ellipse are kinds. Every other curve is a spline: exact where one can be, as for a parabola or a hyperbola, and otherwise fitted, as for a rod through a ball off its axis. `Spiric` is kept as today's means of meeting the mark on its pose, and not by this rule."
- **Size**: "**A fitted curve is as small as its certificate allows.** Its spans come from its shape and ε, never from the steps of the search that found it."
- **Beside "read at the intersection" and "gives a fit its points"**: "*Not yet*: a fit's points come from a march at `f64`, and its branch is proved by search", with a tracker row.

**For Ev:** the rule, yes or no, with B's ten-hole part as the worked example against it. I would ask after that part is timed.

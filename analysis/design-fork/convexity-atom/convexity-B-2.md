
# Round 1: designer-2 on the edge class

I hold on both points: three classes, read from what the finished body keeps. I moved on some reasons, and I correct one claim in each report. All of this is from reading; nothing was run.

## Facts checked

1. **"A cusp refuses `KnifeEdge`" (A's reason for five): false for a fillet** (sure).
   - The sweep README and `a_knife_edge_fillet_builds_where_its_ball_is_defined.rs` fillet cusps and slits to closed forms. A cusp loses material as a convex edge does, and a slit gains it as a concave one does.
   - `KnifeEdge` now has one cause, `NoRoom`: the radius does not fit.
   - The chamfer refuses both, as `ChamferArmUnsupported`.
2. **Which edges of a finished body keep no class: only `WedgeRung::Span`** (sure at `f64`). `wedge_reading` raises a finding for every other undecided, mixed or lamina verdict, so such a body never finishes. A's table lets any `InBand` reach the selector. On a finished body that is this one rung.
3. **Does the kept class ever know less than `edge_wedge`?** No, on the body that check 4 read: both go through one composition at the same reach. They can differ in two places:
   - **A moved body.** The kept class travels with it (`Tier3Facts::moved`). A fresh reading works on rounded coordinates and can fall into the band.
   - **A dual scalar.** Its finished body holds the base's (`OverBase::base`), which has the class. A fresh reading at the dual has no NURBS lane, so it answers undecided beside every spline face, where `f64` decides a crease (`a-duals-marks-leave-a-spline-beside-crease-unmarked-where-f64-marks-it`).
4. **Which bodies a selection reaches.** This was my open doubt, and it closes.
   - At `f64` and `Probe` a sweep's result is already finished (`leaf_as_finished`).
   - At `Interval` and the symbolic scalars it is an unfinished leaf, and tests do select there. `Held::finished(tol)` finishes it, or refuses with the findings. So no fallback to `edge_wedge` is needed.
   - Cost: a selection on such a leaf runs its finish, and the finish's decisions are logged there.

## Point 1: three classes or five. Not moved, but my argument is better now

- **A's strongest point:** with five, both groupings can be said; with three, "transverse creases only" cannot. True. The use A gave for it (what a fillet rounds) rests on fact 1 and falls. What is left is a chamfer that skips cusps, which nobody asks for, and there the chamfer refuses by name.
- **What decides it for me: the two designs fail differently.**
  - Five: an author asks for the convex edges, and a cusp is left out in silence, though the fillet would have rounded it as convex.
  - Three: the cusp is in, and a verb that cannot take it says so. `[loud-failure]` favours three.
- **Continuity.** Opening a cusp by a small angle makes it a convex crease. With five, the same query on nearly the same part loses or gains the edge there. With three it does not.
- **A's other point, that "convex" would then include a tangency:** true, and not answered by my first report. The answer is the definition: convex means less than a half turn of material, not "transverse". DESIGN's "a convex crease, a concave crease or a tangency" classifies *contact*. The selector's word is about *angle*, and the page should say so.
- **I withdraw "can be added later".** Going either way between three and five changes what `Convex` means. It is still cheap, since no recipe stores a query.

## Point 2: kept class or `edge_wedge`. Not moved, with one concession

- **A's argument:** one reading at one band, so the selection and the fillet cannot disagree. That is exact only if both call `edge_wedge` on the same body, as the blend does today. With the kept class, they can differ on a moved body near the band. **I concede that my report overlooked this.**
- **Why I still hold.** Agreement with the blend should come from both reading the kept fact, not from both deciding again. `[operations.local]` says the facts that a finish kept are "neither computed nor decided again". The kept class also makes a selection commute with a rigid motion exactly, which SELECT-DESIGN asks of every atom.
- **What follows:** the blend battery's fresh reading of a finished operand is the outlier. File a row for it to take the class from the body. It also records the margin, which is not kept, so this is separate work and does not block the atom.

## Current recommendation

**(1) Three classes, by the angle of material at the edge, and the atom takes a set of them.** (likely)

| Class | Angle of material | Includes |
|---|---|---|
| Convex | below a half turn, down to and including 0 | convex creases, cusps |
| Smooth | a half turn | tangent joins, and seams inside one analytic surface |
| Concave | above a half turn, up to and including a full turn | concave creases, slits |

- "Sharp" is {Convex, Concave}. It is exactly the edges that are not smooth, so exactly those a blend does not leave alone.
- One function in the kernel takes the kept `EdgeClass` to these three, and the blend's own cusp-to-convex, slit-to-concave mapping calls it.
- `EdgeClass` stays as it is. Kernel readers such as the embedding question need cusp and slit apart; an author does not.
- If Ev prefers five, everything else here stands. The guide must then say that "convex" leaves cusps out.

**(2) Read the class that the finished body keeps from check 4. The selector decides nothing.** (likely; sure that the fact is there and is carried through moves and gathers)

- **What the body-level query takes:** a finished body and an edge, never a bare `Body`. The finished-body trait needs a public read of the class, answered by the base at a dual. Today only `AtRestBody::geometric().facts().class(e)` is public. Construction state keeps `topo::edge_wedge`.
- **What it answers:** one of the three, or *not read*. Mixed, lamina and in-band readings cannot occur, because the argument's type excludes them (`[unrepresentable]`).
- **What "undecided" means:** one thing, that the kernel accepted this edge beside a spline face without reading its class. It is a limit of the kernel, not a margin in the band, so the refusal offers no tolerance as a way out. It names the edge and says to put a kind atom first.
- **When it refuses:** only where that edge is asked and the set is neither all three nor empty. No partial answer from the sample points.
- **When it goes away:** once Ev's ruling on PR 9374 lands (such an edge is refused at rest), every edge of a finished body has a class and the refusal is deleted. With `edge_wedge`, a selector would keep an undecided arm for good.
- **An unfinished leaf** at the box scalars is finished through `Held::finished(tol)`, and its findings are the refusal.
- **SELECT-DESIGN §1** gains, in place of a new `sel_*` site: an atom that asks what the kernel has already decided of the body reads that decision; only a comparison that the selection itself makes is a site of its own. A's wording says nearly the same, and either serves.

**If (2) goes to `edge_wedge` instead,** the author gets the same answers at `f64` on any body not near the band. The losses are the exact agreement under motion, the answers beside spline faces at a dual, and the type that rules out the impossible cases.

**For Ev:** one question, whether a description may say which way an edge turns. I would show the three-class table in the body, since it is the visible part. Point 2 is a means and needs no question, beyond the §1 sentence in the diff.

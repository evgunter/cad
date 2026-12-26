# Designer A: how a NURBS wall goes round the turn

## Recommendation

**A NURBS wall goes round the turn exactly as every other revolved wall does. Each run of the profile (a maximal chain of pieces on one carrier) gives one wall, at any angle.**
- A full turn closes that wall on one seam, in the profile's half-plane.
- A partial turn runs it from cap to cap with no edge between.
- An end on the axis is a pole, and in a full turn the seam ends there.

**The net is chosen to fit that wall, and never cuts it.** The circle of the turn is written so that it is C¹ by its knots all the way round. Such a net exists for every angle, so no reader needs a cut.

*Reason:* a cut must come from the author or from a break the surface cannot avoid. The breaks in the four-quarter form come only from writing the circle as rational quadratics.

Confidence: **sure** on one wall. **Likely** on the exact form of the net, which is today's means and not a question for Ev.

## Premise check

**1. This is mostly not an open question, and the statement omits the rulings that settle it.** I read each PR's thread.
- **PR 6014** (Ev, 2026-10-29, built by PR 7414). The revolve then built each curved wall as two half-turn faces. That was ruled out: a full revolve's curved wall is one band, and a pole is reached by the one wrap edge.
- **PR 10406** (Ev, 2026-12-24, "sounds good!"). A lofted arc is one wall however wide, "written with one more degree in place of the joints between its rational pieces" (`crates/sweep/README.md`, "Where a loft's walls are cut"). This is the same question for the loft, answered two days before the measurement.
- **The sweep README**, "Walls: one per run", already covers revolve without excepting any surface kind.

**2. The unit row misreads `[topology.conventions]`.** It says the clause "cuts a wall where its net is not C¹". The clause permits a cut where a reader would otherwise meet a break. It does not license choosing a net that has breaks. PR 5913, the source of the C¹ exception, assumed the quadratic form. PR 10406 has since removed that assumption for the loft.

**3. "The one full turn that works at every stage today is four quarter walls" is a fact about readers, not about the shape.** The one-wall refusals are missing readings on any closed spline wall, and those walls arrive anyway:
- from STEP;
- from extruding a one-piece closed spline outline, which the sweep README makes one closed wall.

**4. The measurement tried two one-wall nets and neither is the best one.** See "The net".

## Ratified text I would change

Only one place needs Ev: a clarification of `[topology.conventions]`, "A cut on a face", so this is not asked a third time. After "where a carrier is not C¹ by its knot structure", add the principle:

> A construction writes its surface without such a break wherever the surface allows it, so the kernel's choice of net never decides a body's faces.

It follows from `[intrinsic.contingent]` (nothing is decided on how a value was spelled). It reverses nothing after PR 10406. It does narrow PR 5913, whose thread accepted a lofted circle as four walls.

If Ev declines the sentence, the design stands on the existing rulings.

## Why one wall is right as a final state

- **Faces follow what the author wrote.** Under quarter walls the count follows the kernel's sub-arc limit, about 95.6° (`MAX_SUB_ARC`). *Example:* a spline outline turned 90° has one side wall. Edit the angle to 100° and it has two, with a new edge on the side and both rims split. A fillet on that rim now names half of it. Nothing the author wrote calls for this.
- **Changing a segment's kind keeps the faces.** An ellipse arc centred on the axis gives a `Spheroid`: one wall, one seam. Move its centre slightly off and it becomes NURBS. With one wall, the faces, edges and names are the same on both sides of that change. With four, the wall and each rim split.
- **Names need nothing new.** A revolved wall is named by its run (`Referent::Wall(PieceRun)`). Quarter walls would need `SubArc(q)` parts, which count positions along a cut the author never made. PR 10406 leaves those parts without a use in the loft for arcs.
- **Maximal faces hold.** Quarter walls are neighbouring pieces of one smooth surface. `[topology.conventions]` says such pairs merge, but the merge cannot compare their nets, so the body would rest in a form the principle forbids. The two-wall egg already shows it: its own export refuses with `NeighbourNetsUndecided`.

**What one wall still leaves possible:** `u` is not the angle. The point at a given `u` is exact, but equal steps of `u` are not equal turns, so a reader must not take `u` for an angle. Every rational form has this.

## The net

**Rule:** one function writes a circular arc of any angle as a rational row that is C¹ by its knots. The revolve, the loft's sections and any later sweep all call it. Two spellings of one arc would have to be kept in step by hand.

**Today's means, for the turn:**
- Up to the existing limit (about 95.6°): the ordinary rational quadratic, one span.
- Wider: `n` equal spans of `δ = θ/n`. Each is the quadratic arc, with weights `1, c, 1` and `c = cos(δ/2)`, multiplied top and bottom by `1 + 2(1 − c)·t(1 − t)`.
  - The factor moves no point and changes no parameter.
  - It makes the weighted net C¹ at every joint, so the joint is a triple knot at degree 4 and `crease_runs` is empty.
- The wall is this row times the meridian's row: points `(r·x, r·y, z)`, weights multiplied.
- In a full turn, the last column is the first column's stored points, never recomputed. A pole is one stored point.

**Arithmetic check for a full turn** (my script; the kernel was not run):

| form | degree | spans | max/min weight | weighted net C¹ across the seam |
|---|---|---|---|---|
| **equal spans, one quadratic factor** | 4 | 4 | **1.06** | **yes** |
| the same | 4 | 3 | 1.20 | yes |
| the same (the probe's `full1c`) | 4 | 2 | 3.0 | yes |
| linear factors (the loft's prototype) | 3 | 4 | 4.05 | no; the surface itself is C¹ there |
| one span (the probe's `full1q`) | 5 | 1 | 5.0 | no; the surface itself is C¹ there |

All lie on the circle to 1e-15.

- **For the quartic (likely):** no place round the turn is special, the weights are nearly constant, and it closes.
- **For the cubic:** one degree less, and the loft needs that. Its u-degree is `2n + 1` against a limit of about 7, and the quartic would make it `2n + 2`.
- **So the choice should be measured** in the kernel, on both forms at 4 spans. If the loft must keep the cubic, the one function takes the form as an argument with that reason stated. **Unsure** which wins on time.

The span count is decided over the angle's bracket. If the bracket straddles the limit, either count is exact, so take the larger. It no longer sets topology, so nothing refuses.

**A break along the meridian is different.** If the author's spline has a C⁰ knot, that is the outline's own break, and a latitude edge there is correct.

## Alternatives, each as a final state

1. **Quarter walls** (four in a full turn, `⌈θ/95.6°⌉` in a partial one).
   - *For:* every stage a quarter passes, it passes today. Lowest degree (2). No closed chart.
   - *Lost because:* faces follow a kernel constant, an angle or kind edit re-cuts the body, and it contradicts PRs 6014 and 10406. Its one real advantage is the present state of the readers.
2. **Two half walls** (cubic, weights 1, ⅓, ⅓, 1).
   - *For:* no C⁰ knot and no closed chart.
   - *Lost because:* it is the two-band form PR 6014 removed. The two faces share their whole boundary, which the kernel cannot tell from one face.
3. **A `Revolved` surface kind** that stores the axis and the meridian curve, with the true angle as `u`. This is the strongest alternative.
   - *For:* the period and the poles are fixed by the kind. No net is chosen at all. The meridian and axis are kept as written. It matches STEP's `SURFACE_OF_REVOLUTION`.
   - *Lost because:* it fails the rule for earning a kind in `[surfaces]` (a line meets it in no closed form), which Ev approved with the NURBS wall in PR 7289. Every surface-pair table would owe it a row that ends in the same numerical march. The closed-spline readings are owed regardless.
   - *Reversible:* one wall now leaves the same faces and names if this kind is ever added. Quarter walls would not.
4. **Quarter walls now, one wall later.** Not a coherent final state. Every selection and saved name on such a body would break at the switch.

## What the orchestrator needs in order to act

**Asking Ev.** The one-wall answer can proceed as an application of PRs 6014 and 10406. The only thing to ask is the clarifying sentence above.

**What builds when the door lands with one wall:**
- *Partial turns:* a quarter is as measured. Wider partial turns were not measured.
- *Full turn clear of the axis (the vase):* builds, and every level cut refuses.
- *Full turn with poles (the egg):* refuses at rest, so the door refuses typed, naming its row. It must not fall back to four walls.

**Tracker changes:**
- `a-closed-collapsed-side-has-no-turn-or-side-reading` (P2) becomes P1 and blocks `the-egg-and-the-elliptic-prism-meet-the-bar`. The row says this cause is "likely"; confirm it by a trace first.
- `every-driven-boolean-on-a-closed-spline-wall-refuses` (P1) also blocks that bar, for the level cut. It is absent from the bar's `blocked_on` today.
- In that row, the slab cut's `SectionInvariant` "reads as a defect and not a limit". It needs its own trace.
- "The open question" in the unit row should be replaced by the answer. "Every other full revolve mints one wall for each run of the profile" is the rule, not a contrast.
- `an-edge certificate` work: the rim's image (`Pcurve::IsoArc`) reads only rational-quadratic pieces. The loft's row already owes the wider form, so the revolve shares that work. Build the arc function once, with whichever lands first.

**Off the question:**
- **PR 6014's thread rejected rewriting imported conic nets as C¹ on two grounds:** the weights spread (about 16× for a full circle) and "a closed direction can't close". Both hold for linear factors and not for the quadratic factor above. Ev's choice there also rested on promotion, and on the file's own float-sized kinks, which still stand. This does not reopen it, but a row should record the fact.
- **A foreign full turn on double knots still imports as several walls** where a native one is one wall. That is PR 6014's ruling.
- **When `a-surface-of-revolution-is-refused-at-import` is built,** its NURBS case should call the revolve's own constructor.
- **`chart_cover/repeated.rs` always writes a C⁰ crease at a seam,** "as nothing says the wall is smooth". The quartic's equal end derivatives would let it be read there.
- **`crates/geom-brep/README.md` says "the kernel adds none"** without the two exceptions in `[topology.conventions]`.

**Not checked:** I ran nothing in the kernel. The quartic at 4 spans and the cubic at 4 spans have never been built as a wall of revolution. I took the measurement's results from its row. I did not trace why the one-wall egg refuses at rest.

**Confidence summary**
- One wall per run, full and partial: **sure**.
- PRs 6014 and 10406 already decide it: **sure** for the full turn, **likely** for a wide partial one. That case rests on the README's "one per run" and the loft's arc rule.
- A C¹ net exists for every angle, with the weights in the table: **sure** (algebra, checked numerically).
- Quartic over cubic: **unsure**, to be measured.
- No new surface kind: **likely**.

Scripts: `/tmp/claude-0/s/130945223317/scratchpad/fork-turn-A/arc.py` and `/tmp/claude-0/s/130945223317/scratchpad/fork-turn-A/more.py`.

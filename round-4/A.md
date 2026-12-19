(designer A, reach-lengths fork, round 4) I read both reviews whole, the PR body's top, and the round-3 reports. Facts 1 and 2 together move me off round 3's order. Fact 3 has a fix inside the existing clause.

**1. Naturalness and the order. Fact 1 changes both, and it is Ev's question. (likely)**
- **What moved me.** Round 3's argument was "precision alone tilts no wall". That is still true, but the conclusion drawn from it was wrong: the window ε/L < lean < r/R grows with r. At tank, silo and tower radii (10–500 m) the refused tapers are tenths of a millimetre to centimetres. Those are differences a person types (100 vs 100.0003) and that as-built or surveyed data carries, and they are double precision. A double-precision sketch does reach N1. The PR body's "sketches and double-precision CAD data never reach the class" is false at those sizes. I signed that answer and was wrong.
- **What moved me on the order.** Fact 2 removes the door-first argument. I wanted the door with the floor so that the README's promise would be true. On the PR's own instrument it is not true even with the door: admitted carriers read 33–47 u·D against 32. So the door now refuses natural tanks *and* still leaves the sentence unshown. It buys nothing that justifies the refusals.
- **Order I now recommend:**
  1. The floor lands without the door. The admission bullet's promise is scoped to the domain the family test draws over: stored points in the box, radii up to D (sentence under 2). Carriers outside that domain are read as on main, charged where main charges.
  2. The anchor unit, the cone unit and the arc unit, in that order.
  3. The door lands last as the backstop, with the criterion under 2, when no construction reaches it.
- **Question for Ev:** "A 100 m tank whose wall tapers 0.3 mm over 10 m (or a 500 m tower tapering 5 cm) has its cone's apex past this run's reach. Should the reach check land with the floor, so that the tank refuses, typed, until the cone is stored about its wall? Or should it land after the cone, carriers outside the box being read as main reads them until then?"
  - **Under "with the floor":** the tank refuses at the default ε until the cone unit lands, then builds.
  - **Under "after":** the tank builds as it does on main. Its wall readings carry its apex lever (about 3.3e6 m). The true error is about 2u·L ≈ 0.7ε, under a tenth of the band, but no test shows it. After the cone unit it builds, held by the test.
  - I lean "after".

**2. The door's criterion and the family test's domain in the final state. (likely)**
- **Final state.** The door asks the session box of every stored point (a centre, an axis point, an anchor, a spline's control net), and every radius against D. The family test draws over exactly that domain: points anywhere in the box, radii up to D. The door's domain and the test's domain are then one set, and neither depends on ε. ε enters only through ε_min (the floor over the headroom). The review's own figure supports this: radii at the reach with both points in the box read 23.65 u·D at worst, against 32, at the least ε, where R = D.
- **Why not keep the reach and fix it per carrier.** A reading's length is a property of a *pair*: two stored centres, one on each side, stand 2R apart. A per-carrier test against R cannot bound it. Bounding it by asking each length against R/3 adds a divisor that names nothing, and it widens fact 1's window threefold.
- **What this costs before the re-forms.** The box criterion refuses every carrier whose stored centre is outside the box, for example a 3 km road arc at the default ε. That is natural and ordinary geometry, so the box door can land only after the anchor, cone and arc units. That is a second reason for the order under 1.
- **The approved Stored-lengths sentence.** Its principle stands: what a carrier stores is bounded so that every posed reading fits the budget the test shows. "Asked against the reach", "each length alone" and "from the box's centre" are its current means, and they change (CLAUDE.md: a detail is the current means). But the set refused changes too, so Ev should see it. Draft: "Where the session box is asked of a piece, every point its carrier stores lies in the box, and every radius it stores is at most the box's diagonal: the domain the family test draws over. A carrier that cannot be held so is refused, typed, as a kernel limit."
- **Fact 1's window in the final state.** The window is closed: a cone stores no apex. In the interim under my order, nothing is refused, so there is no window. Under the reach door as built, the window stays as fact 1 measures it.
- **The rows calling the sites' own functions.** That is needed for the test to mean anything, and it does not change the criterion. The 33–47 figures were read on copies, so they should be re-read through the sites' functions over the new domain before the door lands.

**3. What the refusal says. (likely)**
- For N1 and N3, "move the carrier's points nearer, shorten its radii" is not a recourse: the apex or centre is where the geometry puts it, and moving it changes the body. So the refusal *would otherwise name no recourse at all*, which is the exception `[tolerance.recourse]` already allows.
- It is therefore typed as a kernel limit, not as invalid input (today it is `Err(Aborts)`). It reads: "the kernel does not yet hold a carrier whose {apex/centre} stands {L} m from its piece; this is a kernel limit, not an error in the body". Last, as a last resort, it names the tolerance that admits it.
- That is within the clause as ratified, so no text changes.
- In the final state the door is a backstop no construction reaches, so a hit there also says it "may indicate a kernel bug", as the clause asks.

**4. Other findings that bear on the final state.**
- **The canonical anchor and motion (unsure; this reopens round 3's anchor).** Review 1 n2 and review 2 #6 show that a move carries certificates and asks only faces. Under my box-centre anchor, a rigid motion moves the stored point off "nearest the box's centre", by up to D. So every motion must re-mint the anchor, which shifts each pcurve's parameter, or the stored point drifts out of the box.
  - A piece anchor moves with its piece and needs neither.
  - Round 3 weighed the bit-identity gate against B's corner lever. This motion fact is new, and it counts for B's piece anchor.
  - I would put the anchor back to the anchor unit's design with both facts, not settle it here.
- **Edge carriers after a motion, and splines and `Approx` listing nothing** (review 1 n2/n3, review 2 #6/#9). Under the final-state box door these are owed: a motion re-asks (or re-mints) every carrier, and a spline lists its control net.
- **Review 2 #7 and review 1 m2: the door reads the band it is handed.** Under a box criterion this goes away, since nothing at the door depends on ε. Under the interim reach door it is a live hole.
- **Review 1 m4: the reach halved against main.** It moves main's existing lever readers (`one_foot`'s `steep`, `certify`'s `settle_foot`, the least turn's pole), which BODY.md does not count. That belongs in the count to Ev, whatever the door does.
- **Review 1 n1's unclassed `AnalyticRung3 KernelLimit`** on a 1,267 km arc at the default ε: if it is new, it is a refusal outside N1–N3 and belongs in the count too.

**Agreements carried from round 3:** N3 is held about the arc, N1 is held in STEP's form, cut B of the *floor's promise* loses (what I propose above is scoping the promise, not dropping it), and the orchestrator's relay of "the refusal names the admitting ε" stands, corrected by 3.

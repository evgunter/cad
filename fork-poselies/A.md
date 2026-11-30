# Designer A — first report (For Ev verbatim; For the orchestrator summarised)

## For Ev

**Recommendation (likely).** One reader answers "this carrier, over this span, stays within the band of this analytic surface": C2 limb 2's reader, moved out of `pcurve_cache` under a name of its own. The pose's `Lies`, the edge certificate and the tangent witness all call it. It runs on the **value channel** at every scalar, so a dual body gets its base body's answer by construction. No dual is refused, and no certifying bound is put on `pose`.

**The question as asked is partly the wrong one. Three corrections.**

1. **"A dual cannot certify, so `pose` cannot reach limb 2" confuses two things.** `Pose::Lies` carries no number. It is a *selection* (which construction gets built), not a certificate the body holds. The dual rule (`crates/geom-core/README.md`, DL5.3) already says how a dual gets a selection: it "takes the one its base build took, on its value alone", through code that is reached by the value view and returns "a selection and nothing else, by its return type". The implementer tightened `pose`'s own bound to certifying scalars, which excludes a scalar at which `pose` has a meaning. That is why 77 files broke.
2. **"Keep the closed-form rungs in the pose because they are better conditioned" keeps the defect.** The four cases where a rung answers and limb 2 refuses (thin or large rings, far placements, at ε 1e-12) are the reader's known conditioning defect: `work/shell/the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding.md`, P1, with a fix shape. If the better readings stay in the pose, the pose says "this circle lies on the thin torus" while the edge certificate for that same edge refuses `KernelLimit`. A better reading belongs inside the reader, where every caller gets it.
3. **Today's cheap ruling-out (`not_lies`) is not uncertified.** It finds one carrier point whose distance from the surface is *decided* past the band. One such point disproves "every point is within the band". It is C2's limb 1 (the sampled residual) read as a refutation.

**The final state.**

- **The reader.** One function in geom-brep, bounded on certifying scalars with both bracket doors, so no dual can be passed to it. It takes carrier, span, surface, locus and band, and gives one of three answers:
  - *within*: the sup of the distance is certified inside the band;
  - *off*: a point or a part is certified past the band;
  - a typed refusal: the band's gap, or the kernel's limit.
- **Its readings, in order.**
  - The samples first (microseconds). They can only answer *off*.
  - Then any closed-form distance bound the kind pair has: the coaxial constant, the meridian deviation in lengths, the plane offset.
  - Then the composite and its rounds.
- **The pose.** Where it has no rung of its own it asks the reader: *within* is `Lies`; *off* lets it go on to `Isolated`; a refusal escalates with the reader's reason. `not_lies` goes; its samples are the reader's first reading. A rung that classifies three ways from one closed form (the coaxial constant gives `Lies`, `Apart` or a rim) stays in the pose and reads the same quantity the reader does. A rung whose only answer is `Lies` (the meridian) is the reader's.
- **How every scalar reaches it.** The sealed per-scalar trait in geom-brep that you ruled for the spline arms (fork row 306, PR 7565: "the lane is read off the scalar") gains one method whose arguments are typed at the scalar's value channel (`Curve3<T::Value>`, `Surface<T::Value>`) and whose result is the three-way answer, with no `T` in it. `pose` hands it `value_view()` of what it holds.
  - At `f64`, `Interval`, the probe and `Sym` over them, the method is the reader.
  - At `Dual<T>` the method is one line: `T`'s method on the same arguments.
  - By the signature no tangent can enter and no number can come back.

**One sentence per scalar for `pose`.**
- `f64`: the pose of this body, decided with escalation.
- `Interval`: the pose every member of the box has.
- `Dual<f64>`, `Dual<Interval>`: the pose of the value body, which is the base build's, with each `Tangent`/`Through`/`Isolated` payload computed in dual arithmetic.
- `Sym`: the pose at its numeric channel, with its identity.

**Worked example: a Villarceau circle on a torus at `Dual64`.** The closed rungs decide on the value, as now, and none fits. `pose` calls `Dual64`'s method with the views; a view of a dual is its value part, bit for bit. That method is `f64`'s, so it makes the very call the `f64` build made, with the same bits, and answers *within*, so `Lies`. The dual build takes the base build's branch. Nothing here could have a tangent. The same example answers "an ellipse can never be decided to lie on a surface": the reader has no kind restriction.

**Does a cheap ruling-out belong in front?** Yes, under this rule: a reading placed before the composite must be a proof of the side it answers, and may answer one side only. A decided off-band sample proves *off*; it can never answer *within*. And it lives inside the reader, not in a caller, so the edge certificate's miss gets cheap too. Today that certificate skips the samples on closed-form carriers and pays the same 10–20 ms. So the miss's cost *is* fixed in the reader: its first reading is the samples.

**Other answers, as final states.**

- **B. The reader at certifying scalars, and a typed not-implemented refusal at a dual** (the interim shape you allowed for spline crossings).
  - Leaves possible: a dual build refuses exactly the bodies this change newly answers, so a model with one Villarceau-bounded face loses its sensitivities.
  - The spline case was "not built" because a solved root is owed a tangent. Here nothing is owed, and building it is the one forwarding line.
  - Reversible. Not recommended.
- **C. State in geom-core that every scalar's value channel certifies and reads brackets** (a bound on `Real::Value`), and call the reader on `T::Value` from generic code with no per-scalar method.
  - True at every scalar today, and the least code.
  - Leaves possible: a bracket read from any generic function through `T::Value`, with no `Bounds` written where the gate looks. That is the entanglement you asked to have separated in PR 7155.
  - Stating only that every value channel `Certifies` (which grants no bracket read) is harmless and true, and the spline-at-a-dual row already asks for it. It is not needed for A.
- **D. The earlier designers' state: the pose keeps its rungs and falls back to limb 2.** The edge certificate still lacks the rungs (correction 2), and it does not say how a dual reaches the fallback.

**Ratified text.**
- No decision changes.
- DL5.3 is where I lean on a reading. Its first bullet closes *certification* (a certificate the body holds, or a finding) to a dual "on the dual's value as well as its tangent". Its second admits a dual to a selection through the value view. I read `Lies` as the second, even though the reader that decides it is written in certification arithmetic.
  - Provenance: DL5.3 came out of your questions on PR 7155 and is agent-written text you approved there.
  - If you read the first bullet as forbidding a dual's value from reaching certification arithmetic at all, the answer is B, and I would want the principle written down, because I cannot derive it: the value part is the base run, bit for bit.
  - Either way I propose one clarifying sentence in the second bullet: a selection may be decided by an enclosure reader run on the value view; what is closed to a dual is holding the certificate and making the finding.
- C5 and C2 in `crates/geom-brep/README.md` are re-worded to name the one reader. That follows the code and is not a second decision.

**Confidence.**
- A dual's answer equals its base's under A: **sure** (same function, same bits; a view is the value part bit for bit, pinned in `geom_core::value_view`'s tests).
- `Lies` is a selection that DL5.3 admits on the value view: **likely**. This is the reading you are asked to confirm.
- The per-scalar method leaves topo's finished-body generics alone, because every scalar implements it: **likely**; not compiled.
- The samples-first reading never contradicts a *within*: **likely**. The implicit residual differs from metres by a factor within about d/2R of 1 near the surface; the reader should decide its samples in the same metres conversion it uses per part.
- Once the SHELL conditioning fix lands, the meridian and coaxial readings are no longer needed inside the reader: **unsure**. That fix is worked by hand and not built, so the final state keeps a closed-form reading only while a measured row inside the session box needs it.

## For the orchestrator (summary)

- The fork-306 per-scalar lane trait is NOT in the tree (U4d not landed); `NurbsLaneOf` is still passed as `Option<impl NurbsLaneOf<T>>`; `cross` and `pose` are `T: Decide`. A creates that trait or lands on U4d's — they should be one trait; sequence with GERM. The ripple is mechanical (`AtRestPolicy` gets it by supertrait).
- Not compiled or run. Suggested row: `pose` at `Dual64` and at `f64` on a Villarceau circle, the same answer and decision trail.
- `Sym<Dual64>`: `AtRestPolicy for Sym<T>` requires `T: Certifies` today, so that scalar may not be an `AtRestPolicy` at all.
- Close `germ/a-villarceau-circle-lying-on-a-torus-is-unsettled` with this unit; make SHELL's conditioning row the retirement gate for the meridian/coaxial readings, with the implementer's rung/limb-2 rows as its acceptance set.

**Designer B, reconciliation.** I recommend one answer throughout. I concede 1 and 2 to C, and narrow 3 to what A and C hold. Everything here is read or argued; I ran nothing new this round.

**1. A pair no bound settles: it refuses. I concede to C (likely).**
- The README already says so, one sentence before the one we remove: "One that cannot be decided refuses too." `MergeUndecidedAtRest` already exists. Today `pair_continues` turns `OutsideInventory` into `Ok(None)`, which is silent, so A's "unread, not reported" keeps that hole.
- *Ordinary body, many neighbouring spline walls:* it passes, because each pair is decided "two" by point 2. Tier 3 asks only about pairs that share an edge.
- *Body that is not maximal:* halves on one net read "one", so `MergeableFacesAtRest`. One surface on two unrelated nets, each patch holding the other face, refuses as undecided.
- The boolean's glue door does not refuse. It leaves the pair to the stage that meets it, as now.
- **Condition:** the "two" reading lands in the same change as the refusal, and is measured over the corpus first. Without it, every body with spline neighbours would refuse. Spline-beside-analytic pairs come through the same `OutsideInventory` arm, so they need the reading too, or must stay an explicit *Not yet* (C8's row).

**2. "Two" is decided, by C's test (sure of the meaning; likely that it is cheap enough).** A point of each face is certified past the band from the other's *whole patch*. My "a witness point" was too weak: one point rules out one record, and "mergeable" means *either* record holds both. The test follows from [coincidence.door], and it decides the slabs correctly while they are nets. A is right that a net gap alone never says "two"; this test does not use one.

**3. One basis: reversal and transposition today (likely).**
- Knot insertion, degree elevation and affine domains are the same bound after an exact rewrite, so they are *Not yet*. Adding one later only retires refusals. I had listed them as today's means; no case needs them.
- Equal knots and weights are **structure**, not a margin. They are what makes the bound a theorem. Failing them means "this bound does not apply", never "two". A tolerance on them would be a decision with no margin.
- *Unsure:* reversing a domain can round a knot by an ulp. If that occurs, charge its displacement to the margin. Do not call the knots equal. My prototype compared reversed knots to 1e-12, which was a shortcut.

**4. Every kind is the principle; planes are today's means (likely).**
- [surfaces] already states the principle. Planes have the case on file. Cylinders, cones and the rest are *Not yet*.
- The choice of form is a lane choice: Zero over the whole patch stores the plane; anything else keeps the net, which is exact, so nothing is lost.

**5. Yes, at every later stage, and it changes no ratified text (sure of the rule; likely on the text).**
- C4 says "every later step reads it from there and measures nothing", and "An edge that lies in the surface" sends the question to the glue door. I'd add one sentence saying it outright.
- **The limit:** the record puts the edge on F's *surface*. Where it lies in F's trim is still read.
- **`side_read` needs both rules.** Keeping the departure's `On` handles the cap plane, glued or not. But with that fix seven of your ten poses stop at the next sector reading. If your print confirms it is a cut edge against the spline wall, that is C's case where departure is unread and only the record can answer. So I would not leave the record rule as a later follow-up. In my prototype it passed the corners on all three bodies I tried it on at first, including a twisted wall. It does not clear every corner: 12 of my 24 runs stopped at `CutOnRay`.
- **`one_segment`:** C is right that crosswise glue is not enough for a plane and a spline, which can meet in several branches. My shortcut there was unsound in general. Ask the curve-pair door whether the two edges are one curve.
- **Interior-loop guard:** a glued pair is already exempt. For wall *i* against the other half's wall *j*, the record should say which rows the two share. The guard still certifies each row and still excludes loops, so the record never clears the pair. *Unsure* that this suffices; it is untested, and it is the last stop I know of.

**6. Sentences**

*`crates/topo/README.md`, "What else tier 3 asks"*, replacing "Two splines are never decided equal from their values.":
> Two faces on splines are asked what any two are: whether one record they wear holds both. *Today's means*: one, where their control nets, on one basis up to reversal and transposition, are decided Zero apart; two, where each face has a point decided off the other's whole patch. *Not yet*: nets that need a knot inserted or a degree raised to compare, which refuse as undecided.

*Same page, `[topo.one-record.token]`*, replacing "Where no bound exists, as for a spline, it refuses.":
> Where no bound is found, it refuses. *Today's means* for a spline record: the distance between control nets on one basis.

*Same page, C4*, after "…measures nothing.":
> So an edge that bounds one face of a pair glued as one surface lies on the other's surface, by that record. Where it lies in the other's trim is still read.

*`crates/geom-brep/README.md`, "Merging faces"*, replacing "by the same ladder, and never by comparing numbers":
> by the same ladder, on a margined verdict

I agree with C here: the present words contradict [verdicts].

*Same page*, after "The NURBS *is* the wall and approximates nothing, so it owes no residual.":
> A wall that has a kind of its own is stored as that kind (DESIGN [surfaces]). *Today's means*: a wall whose net is decided flat is a plane. *Not yet*: the other kinds.

*`docs/DESIGN.md`:* no change. I withdraw the sentence I proposed for [surfaces]; the page above carries it.

**For Ev: no fork between two defensible answers.** I'd ask for one sign-off on the text above. The body should say plainly that:
- a finished body can now refuse where tier 3 used to say nothing (point 1); if the corpus shows ordinary bodies doing so, that comes back to Ev;
- a loft's stored kinds change (point 4);
- **the text does not close the P0.** No union has built with the interior-loop guard on, in the lane's runs or mine.

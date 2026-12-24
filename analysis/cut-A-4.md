Designer A, reconciliation. Read: cut-B-1, cut-C-1..3, facts. Ran nothing new.

**1. A pair no bound settles: I concede to C (refuse).** My "unread, not reported" is the silent answer the code has today (`pair_continues`: `OutsideInventory => Ok(None)`), and the page already rules against it: "No joinable vertex, and no mergeable faces … One that cannot be decided refuses too." B's "reported as unread" leaves a finished body whose maximality nobody decided; a report that does not refuse is a lint, and maximal faces is a tier 3 promise, not a lint.
- *Ordinary body, many neighbouring spline walls:* each adjacent pair is decided **two** by the witness in point 2, which for walls meeting at a crease or running apart is one far corner of each face against the other net's inflated control hull. Cheap, and they pass. Where the cheap witness fails (a neighbour curling back inside the other's hull) the certified projection is asked; where that is unbuilt the body refuses, typed, naming the pair. C's caution holds: count such refusals over the corpus before the tier 3 half lands. If the count is not near zero, that is a feasibility fact to report, not a reason to go silent.
- *A body that is not maximal:* same parametrisation reads one and refuses `MergeableFacesAtRest`; one surface on two unrelated nets has no witness either way and refuses undecided. Under A or B it would have passed. That is the case that decides it.
- Scope: this is the merge and tier 3. At the boolean's glue door, not-shown still leaves the pair to the stage that meets it, as all three reports say.

**2. "Two surfaces": I move to C's form.** I said "never from the nets", meaning a control-point gap proves nothing; that stands, and B and C say the same. But point 1 needs a decided "two", and its meaning is `[coincidence.door]`'s: no worn record holds both faces. Record F fails to hold G by one point of G certified past K·ε from F's whole patch; record G fails to hold F likewise. Both directions are needed, so C's wording, not B's single point. A spline record ends at its rectangle, so this is decidable for ordinary neighbours.

**3. Basis.** Principle: any exact reparametrisation; the bound is what matters. Today's means: reversal, transposition and an affine map of each parameter (C's cut edge is its copy "run backwards on negated knots", so affine is needed, not optional). Knot insertion and degree elevation: *Not yet*, with C. Reason beyond "no case": at `f64` they are not exact, so the refined nets differ from the stored ones by rounding that the bound must then carry; that is a design of its own. With point 1 conceded the gap is loud, so adding them later only retires refusals. B, if you have a case that needs them now, I move.
Knots and weights: **structure today, and that is sound**, because a mismatch never acts: it yields not-shown, which at tier 3 refuses and at the boolean goes to the general lane. No topology is decided by the equality. The principled form is to fold a knot or weight difference into the bound (and to read weights up to a common positive factor); *Not yet*, until two nets are seen to differ there by rounding. None of us has such a case.

**4. A wall with a kind of its own.** Principle: `[surfaces]`, "Analytic kinds are stored as what they are", binds every door that mints a surface (B's added sentence). Today's means, and where I differ from "every kind import recognises": **a construction derives the kind from its own inputs in closed form, and certifies its net on it; it does not call import's recogniser.** `step-import/src/recognize.rs` is `f64` only and *estimates* a candidate (Newell, circumcentre, least squares) because a file states nothing; a native loft knows its sections, and a fitted pose would be a computed value re-entering as a constant (`[coincidence.structural]`), and unavailable at `Interval` and `Sym`. So: planes now (the plane through a section's segment and its strut, exact in the inputs; coplanarity of the fourth corner a margin, in band keeps the net); cylinder and cone from a lofted arc *Not yet*, same rule. The whole-patch certificate (`geom_brep::patch_distance_sup`) is the shared part.

**5. Yes, at every later stage, the interior-loop guard included.** An edge bounding a face glued one carrier with F lies on F by the record. The rule is in the ratified text already: C4, "A pair is decided once, where it is glued … every later step reads it from there and measures nothing", and the one-sided cover's last bullet. It changes none; I would add one sentence to that bullet so the consequence for incidence is said (below). The guard I have not read; B's observation that it is handed only A's rows is the thing to check. C-3's `side_read` fix (accept a departure's `On`) is right, simpler than the record rule for a plane, and outside the fork; I agree the record remains the sound source where the face read against is a spline and `departure` is `Unread`.

**6. Sentences.**

`crates/topo/README.md`, "What else tier 3 asks", replacing "Two splines are never decided equal from their values.":
> Two faces on spline records are read at the door every pair is. They are one surface where one record holds both faces within ε, and two where each face has a point past the band of the other's whole patch; a pair that is neither refuses. *Today's means*: a net holds a face on a net of the same parametrisation, up to reversing, swapping or rescaling its parameters, by the largest gap between paired control points; "two" is read by a point against the other net's control hull. *Not yet*: nets related by knot insertion or degree elevation (row).

Same page, `[topo.one-record.token]`, replacing "Where no bound exists, as for a spline, it refuses.":
> Where no bound is found it refuses. *Today's means* for a spline record: each cell is read against the kept net at its own chart point.

Same page, one-sided cover, appended to "An edge that lies in the surface …":
> Where the glue has decided a face of the edge to be one surface with that face, the edge is on it by that record, at every later stage.

`crates/geom-brep/README.md` C12.5, "by the same ladder, and never by comparing numbers" → "by the same ladder, on its margined verdict." (C's finding; I agree, it contradicts `[verdicts]`.)

`docs/DESIGN.md` `[surfaces]`, after "never converted to it." (B's sentence, with the means):
> A door that builds such a wall stores the kind, whichever verb built it. *Today's means*: a loft reads a flat wall's plane off its sections; a foreign patch is promoted on a whole-patch certificate.

`crates/geom-brep/README.md` C11, after "approximates nothing": "A wall that has a kind of its own is stored as that kind (DESIGN [surfaces])." (C's.)

`carrier_eq::INVENTORY`'s doc follows the code.

**For Ev.** One answer throughout; I see no point where two answers are both defensible once 1 is taken as C. Two things Ev should see, not choose between: (i) the tier 3 half turns a silent pass into a refusal, so its corpus count goes in the PR; (ii) the `[surfaces]` sentence is new ratified text in DESIGN and the README sentence it replaces was approved in passing on PR 7891. If B holds "reported as unread" after reading this, that is the one real split, and I would put it to Ev as: does a finished body promise maximal faces for every pair, or only for the pairs the kernel can read.

Confidence: 1, 2, 5 likely; 3 likely (structure today), unsure on when the margin form is needed; 4 principle sure, means likely.

## For Ev

**One question.** Terms: a *dual* is a number carrying derivatives beside its value; its *base* is the value alone; a *gate* is the check a body passes to be called finished; a *plain build* is an ordinary evaluation with no derivatives.

**Yes or no:** a sensitivity request is one build in which every number carries up to four derivatives.
- Each time a body is finished, its plain values are copied out and gated exactly as a plain build gates them. You get that checked plain body, with the derivative-carrying body beside it, which is never called finished.
- A request does not reuse a plain build you already hold. It builds its own, which can be slower than today for one or two parameters.
- An evaluation that was already built with derivatives is reused, so an editor that will want sensitivities can build that way from the start and display the same bodies.
- Its cost is measured when built and shown to you; a result beyond twice today's comes back to you before it merges.

(Your 05:39Z comment answers the time part; this only says what happens if the figure turns out far from what you were told.)

## For the orchestrator

**1. What moved me.** Five points from the other report. My own round-21 points are answered by them or survive into the text below.
- The edge refused at its node's finish, not at its door. True: `props.rs`, `impl AtRestPolicy for f64` `attach_edge` calls `policy_lane::certifying_attach`, and the `Dual` impl's calls `minting_attach`. It belongs in the text because it is a difference a reader would otherwise not expect.
- "A request reads an evaluation built at a dual and builds one where it is handed none." This makes my (b), the editor evaluating at a dual by default, true by the text and not merely left open. It is better than my "editor policy".
- The `[scalars]` sentences I would have rewritten stay true. "A scalar without them, such as a dual, cannot reach the gate" is still so: only the base copy reaches the gate. I withdraw my edits there.
- DL1's added sentence after the pins says exactly where certification happens. I take it over my edit to the list of uses.
- The fixed K. Time is no longer a condition and n ≤ 3 is measured everywhere, so a tangent count compiled at several sizes is built for a speed need nobody has asked for (`designer.md` §4, "Is the need real?"). One count, ⌈n/K⌉ builds beyond it. I withdraw the type-parameter state.

**2. The differences of substance.**
- **Slot count: a fixed K (the other's).** DL1's phrase, DL2's sentence and the rule as the other wrote them.
- **Time: reported, plus the 2× return (the other's).** The threshold is ours, not Ev's, and the text says so by putting it in the rule, not in DL3. It is the edge of what Ev was told (a bound of 0.8–0.9 summed, above 1 on some one-parameter documents). A merge past it would be acting on an agreement Ev did not give.
- **DL5.3: it must change.** The question is one of fact. On main its sentences refer to a separate base evaluation:
  - "the finding is the base evaluation's (DL3), and a dual pass does not make it again"
  - "a dual takes the one its base build took, on its value alone (DL1, DL3)"

  Under this state there is no base evaluation and no base build besides the request's own, and nothing is made "again". Both sentences become false by reference, though their intent survives. Read at geom-core README, "DL5.3 — where a dual is admitted". Words in point 4. The other sentence the other report cites, "a dual's door mints and never checks", stays true.
- **DL1: the other's** added sentence and phrase.
- **The refused edge: in DL3**, as the other wrote it.
- **Who else builds at a dual: the other's sentence.** A caller that hands a request a dual evaluation it already built has its evaluation read, not rebuilt. Its bases are finished base-scalar bodies, so it serves display and export too. This sentence also forecloses reuse of a plain build, which is the no-reuse ruling.

**3. The unchecked items.**
- **The pair as a door's operand without changing `FinishedBody`'s items.** Read `finish.rs`, `trait FinishedBody`: `Deref<Target = Body<Self::Scalar>>`, `into_body`, `records`, `try_recite`, `moved_by`, `MOVE_LOGS_ITS_ASK`, `moved`, `mirrored`.
  - A pair whose `Scalar` is the dual derefs to the dual body, gives it up in `into_body`, and holds scalar-free `ContactRecords`.
  - `moved_by` maps the dual body by the isometry and the base by its value projection. `RigidMotion` is among the types the probe found already mapped.
  - So no item changes. The impl is new. This describes the built state.
- **The base gate trusts nothing in a copied pcurve certificate.** Read `topo/src/pcurves/tier3.rs`: tier 3 builds `geom_brep::RowAtRest::new(cache, &carrier, (t0, t1), surface, band)` for each stored row and certifies it through the certify half. The row's held certificate is re-derived, not read. Checked as far as that call site; I did not trace whether any other tier-3 check reads `PcurveCertificate` fields. So the text claims nothing about it.
- **Lane-needing doors outside the gate** (a measure's quadrature, the shell and offset fits). They refuse at a dual today because the dual's lanes are `None` (`props.rs`, the `Dual` impl), and the state does not change that. Running them at the base with no derivative is a separate question. The text stays silent; DL3's "The measured problem" already names these refusals.
- **`Dual<Interval>`.** Its base is `Interval`, whose sweep doors return a tier-2 leaf, with the taker running tier 3 (`AtRestPolicy::leaf`, `TAKE_FINISHES`, `props.rs`). Today the dual's leaf is its finish. So "each finish copies out and gates" has to read "each finish or leaf runs the base scalar's own finish or leaf on the copy". DL3 below says that. No production code evaluates at `Dual<Interval>` (probe Q4).
- **Inner finishes.** Doors finish their intermediates through `T::finish`: `boolean/ops.rs`, `boolean/nary.rs`, `boolean/material.rs`, `sweep/src/blend/surgery.rs`. Sweep doors use `T::leaf`: `extrude.rs`, `loft.rs`, `revolve/mod.rs`. All go through the policy, so a dual's policy that copies out and gates covers every inner finish with no door touched. Checked by grep for `T::finish(` and `T::leaf(`.

**4. The one text.** Main is `1a3c0b1872`. Where a clause is "the other's", I sign those words; the changes are marked.

*The rule* (PR body): the other's, signed as written, with its time paragraph.

*DL1.* The other's phrase and added sentence, signed.
- "transports derivative data alongside" becomes "transports derivative data alongside, in a fixed count K of slots per number".
- After "the compile-fail pins stay.", add: "What is certified in a dual build is the base body each finish copies out of the dual body (DL3), at the base scalar, by that scalar's own gate."

*DL2.* The other's sentence, signed.

*DL3.* The other's words, signed, with one sentence changed for the leaf switch. "A copied-out edge earns its certificate there, and the base scalar's own gate runs on that body, every tier." becomes "A copied-out edge earns its certificate there, and the base scalar's own finish, or its leaf at a door that returns one, runs on that body."

*geom-core README, DL5.3:*
- "the finding is the base evaluation's (DL3), and a dual pass does not make it again." becomes "the finding is made on the base body each finish copies out (DL3), and never on the dual."
- "a dual takes the one its base build took, on its value alone (DL1, DL3)" becomes "a dual takes it on its value alone (DL1)".

*DESIGN `[scalars]`:* the other's sentence, signed. Nothing else in `[scalars]` changes.

*DESIGN `[topology.tiers]`:* the other's words, signed.

**The whole text, as I sign it:**

> **Rule.** A sensitivity request is one build at a dual carrying a fixed count K of derivative slots in each number; a document with more parameters is built ⌈n/K⌉ times. Each finish copies the body's base values out as a base-scalar body and gates that as any other. The dual body is kept beside the certified base and is never itself finished. Nothing certifies but the base scalar. A request reuses no plain build. Its cost is measured when it is built, against what a request costs today in both cases (with and without a plain build in hand), and reported to Ev. A result beyond twice today's, summed over the documents with n ≥ 1, goes back to Ev before the unit merges. No measurement selects another state by itself.

> **DL1** (two edits). "…its tangent channel transports derivative data alongside, in a fixed count K of slots per number, consumed by…"; after "the compile-fail pins stay.": "What is certified in a dual build is the base body each finish copies out of the dual body (DL3), at the base scalar, by that scalar's own gate."

> **DL2** (replacing "and E4's n-pass sweep … `eval/mod.rs:1002`)"): "and a document with more parameters than slots, built ⌈n/K⌉ times, reuses the parameter-independent subgraph across those builds the same way."

> **DL3 — A dual never passes a gate: each finish copies the base out and gates that.** ("The measured problem" stays.) **Proposal**: a sensitivity request is one build at a dual whose numbers carry the derivatives along the document's toleranced parameters. Doors at a dual construct and never certify: nothing a dual instantiates is bounded on a certifying trait, and a dual's edge carries no certificate. At each finish the body's base values are copied out as a body at the base scalar, by the one scalar map every stored record derives. A copied-out edge earns its certificate there, and the base scalar's own finish, or its leaf at a door that returns one, runs on that body. What a door at a dual takes and returns is the pair: the finished base body, and the dual body it was copied from, which claims nothing and is never itself finished. A reading of a verdict, a certificate or a tier-3 fact takes the base body; a door's arithmetic reads the dual body. The base is the dual body's value channel by copying, in the same build, so nothing is executed twice and nothing is paired, compared or looked up: there is no second evaluation, no build identity and no per-node refusal. An edge that fails certification is refused at its node's finish, where a base-scalar build refuses it at the door that attached it. The measure reads its value and its derivatives off one number. A number that enters from outside the scalar has no derivative: it reads as poison, never as zero, and a sensitivity through it forfeits (E9). A request reads an evaluation built at a dual and builds one where it is handed none; it reuses no base-scalar evaluation. A body without derivatives is the base-scalar build.
> - Not a weakening: every body a door at a dual reads was gated at the base scalar in the same build, where today a dual's operands are gated only in another evaluation.
> - Foreclosed by this shape: a dual body held alone as a door's operand; a certificate made at a dual; a base matched to a dual body by comparison.

> **geom-core README DL5.3:** "the finding is made on the base body each finish copies out (DL3), and never on the dual." / "a dual takes it on its value alone (DL1)".

> **DESIGN `[scalars]`:** "so nothing at a dual is finished: a finish there copies the body's base values out as a body at the base scalar and gates that (DUAL-DESIGN DL3; [topology.tiers]);"

> **DESIGN `[topology.tiers]`:** "A scalar without certification rights has no finished body of its own. A finish there copies the body's base values out as a body at the base scalar and runs that scalar's gate on it; a door there takes and returns that finished base body with the body it was copied from beside it, and a reading of a verdict or a fact takes the base body."

**Built state, not today's tree** (notes only, not text): the K slots; "the one scalar map every stored record derives"; the pair; the copy-out at the dual's finish and leaf. Everything else in the text was checked at the places named in points 2 and 3, plus the other report's checks of `real.rs`'s two certifying traits and `dual.rs`'s `Real` impl, which I re-read.

**5. What Ev is asked:** the single yes or no under For Ev. The other report's questions 2 and 3 are folded into it: time is Ev's answer already, and no reuse is part of the state.

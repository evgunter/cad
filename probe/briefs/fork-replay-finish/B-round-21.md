## For Ev

**I hold the state, and with your two comments nothing in it waits on a measurement any more. Three things to answer, each yes or no.** Terms: a *dual* is a number that carries derivatives beside its value; a number's *base* is its value alone; a *gate* is the check a body passes to be finished; n is how many toleranced parameters a document has.

1. **The state.** A sensitivity request is one build in which every number carries its derivatives (up to a fixed count K per number; 4 covers every document measured). Each time a body is finished, its base values are copied out as an ordinary `f64` body and that body is gated exactly as any other. What you get is the certified `f64` body with the derivative-carrying body beside it. The second is never called finished. Nothing is run twice, nothing is compared, and "A Dual never certifies" stays true as written. Yes?
2. **Time is reported, not a condition.** You said slower "seems pretty reasonable". The probe's bound puts a request at 0.8 to 0.9 of today's cost summed over the corpus and about 0.5 on the tour's plate, and above today's for some one-parameter documents. I would write: the cost is measured when it is built and reported to you; only a result beyond twice today's comes back to you before it merges, and no result picks a different design by itself. Yes?
3. **When you already hold the plain build.** Today a request can reuse it and skip the `f64` build. In this state a request always builds with derivatives and gates its own bodies, so those gates run a second time. The alternative is to reuse your plain bodies and *compare* the derivative run against them, which is two runs and a check, the thing you asked us to design away. I recommend no reuse: one path, and a caller who knows it will want sensitivities builds with derivatives from the start and uses that as its plain build too. Yes?

## For the orchestrator

**1. Do I hold the state.** Yes.
- *The map* strengthens it. A derive in each defining crate is one home, not a visitor kept in step by hand, so my round-10 objection to a body map does not apply to it. The one field no map can make, an edge's own certificate, is right to re-earn: a certificate is earned at the scalar that certifies. Check 2 of the base gate already re-derives it (probe Q5).
- *The bound* does not move me. It moves the rule (point 2).
- *One thing the bound report's read changes in my description.* I wrote that the base gate runs "as in an `f64` build". An `f64` build also certifies each edge when a door attaches it, outside the gate (`AtRestPolicy for f64`, `attach_edge` → `policy_lane::certifying_attach`); a dual's door only mints (`AtRestPolicy for Dual`, `attach_edge` → `policy_lane::minting_attach`). So in this state an edge that fails certification is refused at the node's finish, not at the door inside it. Same node, later in it. I think that is acceptable and say so in the text; it is a difference from the plain build the next reader should see.

**2. Time, in the rule's words.** The time clause goes as a condition. Ev's 05:39Z comment answers the case it guarded. Replace "…and if ⌈n/K⌉ such builds take no longer, summed over the documents with n ≥ 1, than one plain `f64` record plus n dual runs each" with:
> Its cost is measured when it is built, against what a request costs today in both cases (with and without a plain build in hand), and reported to Ev. A result beyond twice today's, summed over the documents with n ≥ 1, goes back to Ev before the unit merges. No measurement selects another state by itself.

The 2× is mine, not Ev's; it is the point past which "on the slower side" no longer describes what Ev was told. If a later measurement is slower than that, what stands is Ev's ruling, not today's arrangement automatically.

**3. A request when the plain build is in hand: two coherent final states.**
- **(i) No reuse (I hold this).** *Built:* one evaluation at the dual. *Gated:* each finish's copied-out base. *The caller holds afterwards:* its earlier plain evaluation, and the new evaluation whose nodes hold a certified `f64` body with its dual body. *What relates them:* nothing in the code. They are two evaluations of one document, equal in bits as any rebuild is, and nothing reads that equality. `stackup::sensitivities` loses `of_record`; a request reads an evaluation built at a dual and builds one if it is not handed one. A caller that will want sensitivities evaluates at the dual to begin with; that evaluation's bases are finished `f64` bodies, so it serves display and export as the plain build does.
- **(ii) Reuse and compare.** *Built:* the dual run only, ungated. *Gated:* nothing. *Holds:* the caller's plain bodies with a dual body bound to each. *What relates them:* a bit-for-bit comparison of the copied-out base with the caller's body, at each finish. This is the round-6 state (two executions and a check), now buildable because the map exists.
- Why (i): (ii) is a second way for a request to run, chosen by what the caller happens to hold, and it brings back the check and the record binding (`evaluate_recorded`, the CI gate, the mismatch panic) for that path only. Its one merit is time, which Ev has weighed.

**4. The text.** Each clause against main. "Checked" names where I looked.

**DUAL-DESIGN DL1.** No change to the Proposal. One sentence added after "`CertifiedEnclosure` keeps no `Dual` impl; the compile-fail pins stay.":
> What is certified in a dual build is the base body each finish copies out of the dual body (DL3), at the base scalar, by that scalar's own gate.

Checked: `CertifiedEnclosure: Real<Value = Self>` and `Certifies: Decide<Value = Self>` (`geom-core/src/real.rs`, the two trait items); `Dual`'s `type Value = T`, `type Carries<C> = Uncertified`, `fn certified` running nothing (`geom-core/src/dual.rs`, the `Real` impl). So the pins and every clause of the Proposal stay true.

**DL1, one phrase:** "transports derivative data alongside" → "transports derivative data alongside, in a fixed count K of slots per number". Checked: `Dual<T> { value: T, deriv: T }` is one slot today and `Real` requires `Copy` (`dual.rs` struct; `real.rs` trait bounds), so K is a compile-time count. This sentence describes the built state, not today's tree.

**DL2.** The Proposal stands (feed both channels). Replace "and E4's n-pass sweep gets cross-pass reuse of the parameter-independent subgraph for free — thread pass k−1's `Evaluation<Dual64>` as `prior` (the door already exists: `evaluate(doc, prior, …)`, `eval/mod.rs:1002`)" with:
> and a document with more parameters than slots, built ⌈n/K⌉ times, reuses the parameter-independent subgraph across those builds the same way.

Checked: `stackup.rs` seeds one pass per `toleranced_params(doc)` today; I did not re-read `eval/memo.rs`'s `ContentBits`, so "feeds both channels" is the probe's and DL2's own statement, not mine.

**DL3.** "The measured problem" paragraph stays: it is still why no gate runs at a dual. Heading and everything from "**Proposal**: the E4 sensitivity pass evaluates WITHOUT the certified gates" through the bullet "Foreclosed by this shape … swallowing typed errors" become:

> ## DL3 — A dual never passes a gate: each finish copies the base out and gates that
> **Proposal**: a sensitivity request is one build at a dual whose numbers carry the derivatives along the document's toleranced parameters. Doors at a dual construct and never certify: nothing a dual instantiates is bounded on a certifying trait, and a dual's edge carries no certificate. At each finish the body's base values are copied out as a body at the base scalar, by the one scalar map every stored record derives. A copied-out edge earns its certificate there, and the base scalar's own gate runs on that body, every tier. What a door at a dual takes and returns is the pair: the finished base body, and the dual body it was copied from, which claims nothing and is never itself finished. A reading of a verdict, a certificate or a tier-3 fact takes the base body; a door's arithmetic reads the dual body. The base is the dual body's value channel by copying, in the same build, so nothing is executed twice and nothing is paired, compared or looked up: there is no second evaluation, no build identity and no per-node refusal. An edge that fails certification is refused at its node's finish, where a base-scalar build refuses it at the door that attached it. The measure reads its value and its derivatives off one number. A number that enters from outside the scalar has no derivative: it reads as poison, never as zero, and a sensitivity through it forfeits (E9). A request reads an evaluation built at a dual and builds one where it is handed none; it reuses no base-scalar evaluation. A body without derivatives is the base-scalar build.
> - Not a weakening: every body a door at a dual reads was gated at the base scalar in the same build, where today a dual's operands are gated only in another evaluation.
> - Foreclosed by this shape: a dual body held alone as a door's operand; a certificate made at a dual; a base matched to a dual body by comparison.

Checked: "construct and never certify" (`topo/src/props.rs`, `impl AtRestPolicy for geom_core::Dual<T>`: `attach_edge` mints; every lane `None`; `finish_completed` is `Replay::of`, tier 2); "a dual's edge carries no certificate" (`dual.rs` `Carries`); the door-time certification at `f64` (`props.rs`, `impl AtRestPolicy for f64`, `attach_edge`). "The one scalar map every stored record derives" and "the pair" describe the built state: the probe's map note says no such map exists today.

**DESIGN `[scalars]`.** One sentence. "so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" →
> so nothing at a dual is finished: a finish there copies the body's base values out as a body at the base scalar and gates that (DUAL-DESIGN DL3; [topology.tiers]);

Every other `[scalars]` sentence that names a dual stays true and stays: the instantiation list, "a dual's value part", "`Dual<Interval>` semantics", the lane-scalar bullet, the embeddedness parenthesis ("a scalar without them, such as a dual, cannot reach the gate"), the signature paragraph's example, the crate table and the companion row. Checked by reading each on main against the state.

**DESIGN `[topology.tiers]`.** "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." →
> A scalar without certification rights has no finished body of its own. A finish there copies the body's base values out as a body at the base scalar and runs that scalar's gate on it; a door there takes and returns that finished base body with the body it was copied from beside it, and a reading of a verdict or a fact takes the base body.

**The rule**, whole, as the PR body would carry it:
> A sensitivity request is one build at a dual carrying a fixed count K of derivative slots in each number; a document with more parameters is built ⌈n/K⌉ times. Each finish copies the body's base values out as a base-scalar body and gates that as any other. The dual body is kept beside the certified base and is never itself finished. Nothing certifies but the base scalar. A request reuses no plain build. [Then the time paragraph of point 2.]

**Of round 15's text, what survives:** nothing of the state-1 column (no recording scalar, no table). From the first-fallback column: "Derivatives never decide" is already true of the bullet as it stands and needs no edit. The last-fallback column (round 6) is state (ii) above and lands only if Ev answers no to question 3.

**For the editing lane, unchanged in kind:** retire `editor_core::evaluate_recorded`, `BoundToRecord`, `RecordBinding` and `scripts/gates/dual-doors-only-through-the-record.sh` (there is no record); `stackup.rs`'s header and `sensitivities`' `of_record`; `topo`'s `Replay` doc ("A tier-3 premise at a dual") and README tiers page; geom-core README's DL5.3 wording stays true ("a dual's door mints and never checks"). `Replay` the type stays as the box scalars' leaf.

**Not checked, and it matters:**
- Doors outside the gate that need a certifying lane (a measure's quadrature, the shell and offset fits) refuse at a dual today. With a finished base body in hand they could run at the base and return a result with no derivative. I have not written that into DL3; it is a separate question and I would not fold it in unasked.
- `Dual<Interval>`: the base would be an `Interval` body gated by the `Interval` gate. The box scalars' leaf switch (tier 2 at sweep doors, `take` finishes) interacts with "each finish" there. Unread.
- Inner finishes inside a door: I assume each copies out and gates, as the base build gates its intermediates. The cost of that is inside the probe's G only for the outer ones as far as I can tell.

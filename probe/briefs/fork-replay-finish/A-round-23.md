## For Ev

**One question, yes or no.** Terms:
- *Plain build*: an ordinary evaluation with no derivatives.
- *Sensitivity request*: asks how a measured value moves with each toleranced parameter.
- *Dual*: a number carrying derivatives beside its value.
- *Base*: that value alone.

**The question.** A sensitivity request is one build in which every number carries its derivatives. Each time a body is finished, its plain values are copied out and checked exactly as a plain build checks them. You get that checked plain evaluation, with the derivative-carrying bodies beside it; those are never called finished. Do you agree to that, together with the following:
- **No reuse.** A request does not reuse a plain build you already hold, so it can be slower than today for one or two parameters.
- **Reuse of a dual build.** An evaluation already built with derivatives, which says which parameter each derivative belongs to, is read and not rebuilt.
- **Cost.** It is measured when built and reported to you. The plan does not depend on it.

## For the orchestrator

**The eight points, settled.**
1. **Slot count: the general form decides, and the ratified text fixes only that the count is set at compile time.**
   - *Which reason decides.* "The tangent is a type parameter, of which today's one-slot dual is an instance" is a fact about the final state (`designer.md` §4: the general form, with conveniences layered over it). "n = 1 is most requests" and "n ≤ 3 everywhere" are both about speed, which Ev has taken out of the conditions, so neither decides. I go back to the type parameter.
   - *What the ratified text fixes.* That the count is fixed when the kernel is compiled, which `Real: Copy` forces (`real.rs`, `pub trait Real` bounds). That a request uses a compiled count of at least n where one exists, and ⌈n/K⌉ builds beyond the largest.
   - *What is the unit's.* Which counts are compiled: one, or several.
   - The base text's "a fixed count K" reads as a single K, so it decides what is the unit's. I amend it.
2. **The 2× return: the rule carries no threshold.** Ev's 05:39Z comment answered the cost on being told the case it covered, and asked for no line. A threshold in ratified text would bind later work to a figure nobody ratified. If a measured cost is far from what Ev was told, raising it is the orchestrator's ordinary judgement (CLAUDE.md, "Asking Ev"), not the rule's. I withdraw it.
3. **Certificates: the other report is right, and the copy needs a carry rule.**
   - Read: DESIGN, the row "A body's at-rest validity". A certificate "is read wherever that support is bit-identical", and an edge's or pcurve row's certificate "is carried by every door that keeps its support". So a map that copied a dual's `PcurveCertificate` fields would hand the base gate a certificate no certifying scalar made.
   - The state: nothing certificate-shaped crosses from the dual body.
   - What a base finish reads instead is the same rule applied at the base. The pair a door at a dual took holds finished base operands, which carry certificates the base earned. So the copy carries a certificate from such an operand where the support it keeps is bit-identical, and earns the rest. That is the at-rest row's own rule, so no new mechanism.
   - The text must forbid copying any certificate from a dual body. How the carry is indexed is the unit's.
   - Built state, not today's tree.
4. **Leaf switch.** Both sentences are true at every base:
   - At `f64` and `Probe` the leaf is the finished body (`props.rs`, `AtRestPolicy::leaf` doc, "At `f64` and `Probe` the leaf is the finished body").
   - At `Interval` and `Sym` it is tier 2 (same doc; `TAKE_FINISHES`).
   - So I keep the base's sentence. One sentence of the base is false at a box base, though: "the pair: the finished base body". At an `Interval` sweep door that base body is a leaf. I amend it.
5. **DL5.3's third sentence is false under the state.** Read: geom-core README lines 271–275 on main: "…may rest on certifying arithmetic at the value scalar: it holds no certificate, and its refusal is the base build's." It names a separate base build the state removes. I take the other's "and its refusal refuses the build".
6. **DL1.** I keep the base's added sentence; the other report finds it redundant with DL3, which is a matter of preference, not truth. The phrase follows from point 1 and is amended.
7. **The slot-to-parameter statement: needed.** Without it, "a request reads an evaluation built at a dual" lets a request read slots as the wrong parameters. That is the mis-pairing Ev named on PR 5689, a decision of substance. Today one slot is named by `EvalOptions::seed: Option<VarId>` (`eval/mod.rs`, `pub struct EvalOptions`); several slots would need a list. That part is built state. I add it.
8. **Ev's question**, above. No number Ev was not given; the "four" is gone, per point 1.

**Amendments to the base (A-round-22's text).**
- **Rule.**
  - "at a dual carrying a fixed count K of derivative slots in each number; a document with more parameters is built ⌈n/K⌉ times" → "at a dual whose count of derivative slots per number is fixed when the kernel is compiled; a request uses a compiled count of at least n where there is one, and ⌈n/K⌉ builds beyond the largest". Reason: point 1. Looked: `real.rs` `Real: Copy`; `dual.rs` `struct Dual`.
  - The three time sentences ("Its cost is measured … selects another state by itself.") → "Its cost is measured when it is built, against what a request costs today with and without a plain build in hand, and reported to Ev; it is not a condition." Reason: point 2.
- **DL1 phrase:** "in a fixed count K of slots per number" → "in a count of slots per number fixed when the kernel is compiled". Reason: point 1.
- **DL3, certificates:** "A copied-out edge earns its certificate there, and" → "No certificate is copied from the dual body: an edge's, a pcurve row's, a locus's and a turn's are each carried from a finished base operand whose support the copy keeps bit for bit, as at-rest validity carries them, or earned at the base; and". Reason: point 3. Looked: DESIGN, at-rest validity row; `geom-brep` `certify.rs`, `EdgeCurve.certificate: T::Carries<Certificate<T>>`.
- **DL3, the pair:** "the finished base body, and the dual body" → "the base body, finished (or the base scalar's leaf, where its door returns one), and the dual body". Reason: point 4.
- **DL3, the request:** "A request reads an evaluation built at a dual and builds one where it is handed none" → "A request reads an evaluation built at a dual, which states which parameter each derivative slot carries, and builds one where it is handed none". Reason: point 7.
- **DL5.3, add:** "it holds no certificate, and its refusal is the base build's." → "it holds no certificate, and its refusal refuses the build." Reason: point 5.

**The whole text, as I sign it.**

> **Rule.** A sensitivity request is one build at a dual whose count of derivative slots per number is fixed when the kernel is compiled; a request uses a compiled count of at least n where there is one, and ⌈n/K⌉ builds beyond the largest. Each finish copies the body's base values out as a base-scalar body and gates that as any other. The dual body is kept beside the certified base and is never itself finished. Nothing certifies but the base scalar. A request reuses no plain build. Its cost is measured when it is built, against what a request costs today with and without a plain build in hand, and reported to Ev; it is not a condition.

> **DL1** (two edits). "…its tangent channel transports derivative data alongside, in a count of slots per number fixed when the kernel is compiled, consumed by…"; after "the compile-fail pins stay.": "What is certified in a dual build is the base body each finish copies out of the dual body (DL3), at the base scalar, by that scalar's own gate."

> **DL2** (replacing "and E4's n-pass sweep … `eval/mod.rs:1002`)"): "and a document with more parameters than slots, built ⌈n/K⌉ times, reuses the parameter-independent subgraph across those builds the same way."

> **DL3 — A dual never passes a gate: each finish copies the base out and gates that.** ("The measured problem" stays.) **Proposal**: a sensitivity request is one build at a dual whose numbers carry the derivatives along the document's toleranced parameters. Doors at a dual construct and never certify: nothing a dual instantiates is bounded on a certifying trait, and a dual's edge carries no certificate. At each finish the body's base values are copied out as a body at the base scalar, by the one scalar map every stored record derives. No certificate is copied from the dual body: an edge's, a pcurve row's, a locus's and a turn's are each carried from a finished base operand whose support the copy keeps bit for bit, as at-rest validity carries them, or earned at the base; and the base scalar's own finish, or its leaf at a door that returns one, runs on that body. What a door at a dual takes and returns is the pair: the base body, finished (or the base scalar's leaf, where its door returns one), and the dual body it was copied from, which claims nothing and is never itself finished. A reading of a verdict, a certificate or a tier-3 fact takes the base body; a door's arithmetic reads the dual body. The base is the dual body's value channel by copying, in the same build, so nothing is executed twice and nothing is paired, compared or looked up: there is no second evaluation, no build identity and no per-node refusal. An edge that fails certification is refused at its node's finish, where a base-scalar build refuses it at the door that attached it. The measure reads its value and its derivatives off one number. A number that enters from outside the scalar has no derivative: it reads as poison, never as zero, and a sensitivity through it forfeits (E9). A request reads an evaluation built at a dual, which states which parameter each derivative slot carries, and builds one where it is handed none; it reuses no base-scalar evaluation. A body without derivatives is the base-scalar build.
> - Not a weakening: every body a door at a dual reads was gated at the base scalar in the same build, where today a dual's operands are gated only in another evaluation.
> - Foreclosed by this shape: a dual body held alone as a door's operand; a certificate made at a dual, or copied from one; a base matched to a dual body by comparison.

> **geom-core README DL5.3** (three edits): "the finding is made on the base body each finish copies out (DL3), and never on the dual." / "a dual takes it on its value alone (DL1)" / "it holds no certificate, and its refusal refuses the build."

> **DESIGN `[scalars]`:** "so nothing at a dual is finished: a finish there copies the body's base values out as a body at the base scalar and gates that (DUAL-DESIGN DL3; [topology.tiers]);"

> **DESIGN `[topology.tiers]`:** "A scalar without certification rights has no finished body of its own. A finish there copies the body's base values out as a body at the base scalar and runs that scalar's gate on it; a door there takes and returns that finished base body with the body it was copied from beside it, and a reading of a verdict or a fact takes the base body."

**Where I looked, per factual sentence** (apart from those above):
- "construct and never certify": `topo/src/props.rs`, the `Dual` impl's `attach_edge` → `minting_attach`.
- "a dual's edge carries no certificate": `dual.rs` `type Carries<C> = Uncertified`.
- "refused at the door that attached it": the `f64` impl's `attach_edge` → `certifying_attach`.
- "bounded on a certifying trait": `real.rs` `CertifiedEnclosure`/`Certifies`, both `Value = Self`.
- "each finish" covers inner finishes: grep for `T::finish(` and `T::leaf(` in `topo/boolean` and `sweep/src`.
- E9 poison: DL6's own sentence (ERROR-DESIGN E9 itself unread).
- DL2's "the key holds every tangent slot": not checked (`eval/memo.rs` unread), and the base text no longer says it.
- Built state, not today's tree: the compiled slot counts; the scalar map; the carry from base operands; the pair; the slot-to-parameter statement; `sensitivities` without `of_record`.

**Not resolved, and outside the text:** `[topology.tiers]`'s "that finished base body" is false at a box base's sweep door, as in point 4. I leave it: DESIGN's at-rest row already states the leaf switch as its one exception for every scalar. If the other designer holds that it must match DL3, I sign "that base body (finished, or the base scalar's leaf where its door returns one)".

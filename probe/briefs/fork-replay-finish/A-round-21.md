## For Ev

**Recommendation: build it, with no time condition (likely).** Terms:
- *Base*: a number with its derivatives removed.
- *Plain build*: an ordinary `f64` evaluation, with no derivatives.
- *Sensitivity request*: asking how a measured value moves with each toleranced parameter.

**What is built:**
- A request makes one build. Each number carries its value plus one derivative per parameter, up to a fixed count.
- Every decision reads only the value.
- At each finish, the values are copied out as a plain body and checked exactly as any plain body is.
- The caller gets that checked plain evaluation, with the derivatives kept beside it. The derivative-carrying body is never called finished.
- A body without derivatives is still the ordinary plain build, so you can still make bodies without derivatives.

**Your one question.** When you already hold a plain build of the document, a request builds anyway.
- It does not reuse yours: reusing it would mean pairing its derivatives with a body made by another run, which is the matching you turned down.
- You can switch to the request's plain evaluation; it is a complete checked one.
- That is the case that can be slower than today for one or two parameters.

**Yes or no:** a sensitivity request always makes its own single build as above, and ignores a plain build you already hold; we report its measured cost against today's but do not make the plan depend on it.

## For the orchestrator

**1. I still hold the state; neither report moves me off it (likely).**
- *The map is a means, not a condition.* 61 of 62 types are covered by today's views or a derive. The remaining field, `EdgeCurve.certificate: T::Carries<Certificate<T>>` (geom-brep `certify.rs`, the `EdgeCurve` struct), is `Uncertified` at a dual (`dual.rs`, `impl Real for Dual`, `type Carries`). So the copy re-mints and certifies each edge at the base. The base gate's check 2 re-derives edge certificates through `reattach_edge` anyway (probe Q5), so this is the gate's own work, not a gap.
- *The bound moves the slot count.* n = 1 dominates the corpus (20 of 29 requests), and a fixed four slots pays four tangents for one. The final state should not fix four.
  - The tangent is a type parameter of the dual (`Dual<T, D>`, the probe's prototype shape), compiled at a small set of slot counts.
  - A request uses the smallest compiled count of at least n, and ⌈n/K⌉ builds beyond the largest.
  - Which counts to compile is the build unit's choice, by measurement.
- *Nesting is not free.* `Dual<Dual<f64>>` fails `EvalScalar`, because `KinkJacobian: Decide<Value = Self>` (`dual.rs`). I withdraw "second derivatives come by nesting" from earlier rounds. No production code needs it.

**2. Time.**
- Ev has said slower is acceptable (05:39Z). The test was there to protect against a cost Ev now accepts, so it comes out of the rule.
- What replaces it: the build unit's PR reports the measured ratio, summed over corpus documents with n ≥ 1 and on the tour, both with and without a plain build in hand. Ev reads it there.
- What stands if a later measurement is slower: the state. Only a ruling from Ev on the reported figure reopens it.
- I drop the "today's arrangement stands on a time failure" clause I signed in round 20.

**3. A request when the caller already holds a plain build.** Three coherent final states:
- **(a) Held: the request ignores the plain build.**
  - Built: one dual build. Gated: every finish's base copy, at `f64`.
  - The caller then holds two plain evaluations at one content pin: theirs, and the request's complete checked bases.
  - Relation between them: only what holds between any two evaluations of one document, the same inputs (D9). No pointer, no pairing, no check.
  - `stackup::sensitivities` loses its `of_record: Option<&Evaluation<f64>>` parameter (`stackup.rs`, the `sensitivities` signature). A record handed in is exactly what this state removes. `evaluate_recorded`, `BoundToRecord` and the gate script retire with it.
- **(b) The editor evaluates documents that have toleranced axes at the dual scalar by default.** The displayed evaluation is then the request's build, and a request builds nothing. The kernel is identical to (a); only the editor's choice of when to build with derivatives differs. Every display of such a document pays the tangent cost. That is the editor's policy to choose later, not a kernel fork, so the text should not foreclose it.
- **(c) The request reuses the caller's plain build.** It needs the dual's derivatives matched to bases from another run, which brings back the anchor and the check. Rejected (round 4).
- I hold (a), with (b) left open as editor policy.

**4. Text.** Every clause that changes, against `origin/main` `1a3c0b1872`. Where I looked is given in brackets.

*Rule* (PR body and `state-1-text.md`, replacing the three-state rule):
> A sensitivity request makes one build at a dual scalar whose numbers carry a value and a fixed count of derivatives, the request using the smallest compiled count at least n and ⌈n/K⌉ builds beyond the largest. Every decision reads the value. Each finish copies the body's values out as a body at the base scalar and gates that copy as any base-scalar body is gated; what it keeps is the certified copy with the dual body beside it, and the dual body is never itself finished. A request does not take a plain build the caller holds. Its cost is reported against today's and is not a condition.

*DUAL-DESIGN DL1, Proposal*: "consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`)" becomes "consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`, one tangent per seeded parameter up to a fixed count)". Everything else in DL1 stands, "A Dual never certifies — permanently" and the pins included. [`real.rs` `CertifiedEnclosure: Real<Value = Self>`; `dual.rs` `type Value = T` and the `compile_fail` pin in the module doc.]

*DL2*: "So the failure #687 names (a memo serving one parameter's pass from another's) is unrepresentable, and E4's n-pass sweep gets cross-pass reuse of the parameter-independent subgraph for free — thread pass k−1's `Evaluation<Dual64>` as `prior` (the door already exists: `evaluate(doc, prior, …)`, `eval/mod.rs:1002`)." becomes:
> So the failure #687 names (a memo serving one seeding's build from another's) is unrepresentable: the key holds every tangent slot, so two builds share a node only where all their tangent bits agree.

The seed bullets above it stand. [`memo.rs` `ContentBits`; probe report, Memo.]

*DL3, heading*: "A Dual evaluation does not run certified gates: validation is the value lane's job, already done" becomes "A Dual evaluation gates its base: each finish certifies a base-scalar copy, and the dual body is never finished".

*DL3*: "The measured problem" stands. It is still why a dual itself may not be gated, and `evaluate` is still bounded `T: OwnRecord` (`eval/mod.rs`, `pub fn evaluate`). Everything from "**Proposal**: the E4 sensitivity pass evaluates WITHOUT the certified gates" through "swallowing typed errors." becomes:
> **Proposal**: a dual evaluation runs the gates on its base, never on itself. Each finish at a dual copies the body's values out as a body at the base scalar (`T::Value`: `f64` at `Dual<f64>`) through the body's scalar map, re-minting and certifying each edge there, since an edge's certificate is the one stored record no map carries, and gates that body exactly as a base-scalar build gates its own. A refusal is the base gate's, and refuses the dual build. What the finish keeps is the certified base body with the dual body beside it, made only by that finish; the dual body is never itself finished, and nothing that reads a finished body reads a tangent. Certifying code stays closed to a dual by type (DL1, DL5.3): it only ever sees the base copy. A sensitivity request builds once; its bases are a complete certified base-scalar evaluation of the document, and its report reads the measured value from a certified base and the tangent from the dual body beside it. Nothing is executed twice, so nothing is paired with another evaluation, refused per node or compared, and no build identity is checked.

*geom-core README, DL5.3*: "the finding is the base evaluation's (DL3), and a dual pass does not make it again." becomes "the finding is made on the base copy each finish certifies (DL3), never on the dual." And "a dual takes the one its base build took, on its value alone (DL1, DL3)" becomes "a dual takes it on its value alone (DL1)". "At a dual it runs nothing and holds `Uncertified`" stands. [README "DL5.3 — where a dual is admitted"; `dual.rs` `fn certified` runs nothing.]

*DESIGN `[scalars]`*: "so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" becomes "so a dual is never finished: each finish at a dual certifies a copy of its base at the base scalar and keeps the dual body beside it (DUAL-DESIGN DL3);". [DESIGN line 444 on main.]

*DESIGN `[topology.tiers]`*: "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." becomes:
> At a dual, which has no certification rights, nothing is finished: its finish certifies a copy of the body's base at the base scalar and keeps the dual body beside that certified copy (DUAL-DESIGN DL3).

[DESIGN line 1033 on main.]

*Facts to re-word with the unit, not for Ev:*
- `stackup.rs` header and the `of_record` doc;
- `evaluate_recorded`/`BoundToRecord` (`eval/mod.rs`) and `scripts/gates/dual-doors-only-through-the-record.sh`, which retire;
- `Replay`'s dual meaning (`finish.rs`) and `AtRestPolicy for Dual` (`props.rs`; its `Finished` becomes the pair);
- ERROR-DESIGN E4's "n-pass forward driver".

Two things I did not check against the tree:
- that a dual door can take the pair as its operand type without changing `FinishedBody`'s items;
- that the base gate trusts nothing in a copied pcurve certificate. Probe: check 8 re-derives pcurve rows.

**5. What Ev is asked:** the yes or no under For Ev. Nothing else waits on Ev or the probe. The slot counts and the map's derive are the build unit's.

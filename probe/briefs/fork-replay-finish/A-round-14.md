## For Ev

**1. The rule as put to you: signed. DL1 as put to you: signed.**
- My closing sentence ("`CertifiedEnclosure` has no impl on any number whose derivative it would read") does not belong under state 1. In state 1 no number holds a derivative, so it would be true of nothing. It belongs only under fallback 2.
- DL1's "`CertifiedEnclosure` keeps no `Dual` impl; the compile-fail pins stay" goes with `Dual` (see 3). The pin is `crates/geom-core/src/dual.rs` module doc, `certifies(Dual64::constant(1.0))`, `compile_fail,E0277`. Its replacement pins that the derivative row type is not a scalar at all: it is not `Real`, so it cannot reach a certifying bound.

**2. Text for state 1** (old → new; `R` stands for the recording scalar, whose name is the unit's to choose).

- **DL1, Proposal**: "a `Dual<T>` is the tangent bundle of the `T` build … consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`), derivative *enclosures* for E7 monotonicity pruning and E5 contribution bounds (`Dual<Interval>`), and nothing else" → "a derivative is tangent data of the `T` build: rows beside the build's record, one per stored number, along each parameter. It has exactly three uses: E4/E5 sensitivities (rows over an `f64` base), derivative *enclosures* for E7 monotonicity pruning and E5 contribution bounds (interval rows over an `Interval` base, when built), and nothing else."
- **DL3**: the heading and everything from "**Proposal**: the E4 sensitivity pass evaluates WITHOUT the certified gates" through "swallowing typed errors" → heading: "## DL3 — A sensitivity request is one gated build; its derivatives sit beside it". Body:
  > A sensitivity request builds its own record once, at `R`. Each of `R`'s numbers is a base value and an identity; every decision, gate and certificate reads the base, so the record is finished exactly as an `f64` build is, and it is the record. The derivatives along all n parameters are rows of a table beside the record, keyed by identity, made in that build and nowhere else. The finished body holds no derivative, and nothing that reads a finished body reads one. A number that enters the build from outside `R` (concrete-`f64` code) has no identity, so its row reads "no derivative", never zero, and a sensitivity through it forfeits (E9). There is no second evaluation, so nothing is paired, refused per node or compared, and no build identity is left to check. The report reads the measured value and its row from the one record.
  - "The measured problem" paragraph stays: it is why a derivative may not be gated.
  - The per-node refusal, the build-identity sentence and "Nothing pairs the two evaluations node by node" go. They are true only under fallback 3.
- **DESIGN `[scalars]`**:
  - "`Dual<T>` (one in-house generic type; `num-dual` is a dev-only oracle because its std-backed transcendentals cannot satisfy the value-channel bit-identity contract)" → "`R` (a base scalar's value and an identity on its build's record; derivatives sit in rows beside it, and `num-dual` is a dev-only oracle for them)".
  - "so the f64 build, a dual's value part and the determinism contract agree" → "so the f64 build, `R`'s base and the determinism contract agree".
  - "which `Dual` does not implement (DUAL-DESIGN: a dual may not certify — it carries a bracket in its value channel, but tangent transport is not enclosure), so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" → "which no derivative implements (DUAL-DESIGN DL1: a derivative never certifies; `R` certifies its base as `f64` does);".
  - The bullet "**`Dual<Interval>` semantics**: *value-part delegation* …" is true only under fallback 2. Under state 1 it becomes: "**Derivative rows**: no row decides a branch (tangent-space data does not decide base-space topology); kink conventions as before: branch-consistent one-sided rows (abs′(0) = +1, ties keep self) over an `f64` base, Clarke enclosures over an `Interval` base."
- **DESIGN, signature paragraph**: "(a certification at a `Dual`, a search at a `Sym`)" → "(a certification of a derivative, a search at a `Sym`)".
- **DESIGN lane-scalar bullet**: "a `Dual` and a `Sym` as much as an `Interval`: at a `Dual` the box is the neighbourhood its tangent speaks for, and at a `Sym`" → "`R`, a `Sym` and an `Interval` alike: at `Sym`". `R`'s base is `f64`, so the `Dual` clause becomes false.
- **DESIGN embeddedness**: "(`f64`, `Probe`, `Interval` and `Sym`; a scalar without them, such as a dual, cannot reach the gate)" → "(`f64`, `Probe`, `R`, `Interval` and `Sym`)".
- **DESIGN `[topology.tiers]`**: "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." → "Every scalar a door is instantiated at has certification rights, and its finished type carries its verdict; a derivative is never part of a finished body (DUAL-DESIGN DL3)."
- **Crate table** (geom-core row): "(`f64`, `Interval`, `Dual<T>`, `Sym`)" → "(`f64`, `Interval`, `R`, `Sym`)".
- **Companion row**: "a Dual is tangent transport and never certifies" → "a derivative is tangent data beside a record and never certifies".

**3. Today's `Dual<T>` under state 1: gone from the tree** (likely).
- E4/E5 sensitivities move to rows.
- Box enclosures of derivatives, when built, are interval rows over an `Interval` base, the same scheme. No production code evaluates at `Dual<Interval>` today.
- It returns only as fallback 2's building block, a K-slot number. No door is instantiated at a dual under state 1, so nothing at one returns anything.

## For the orchestrator
4. **`memories/` and `docs/prompts/`**: searched for `Replay`, `tangent`, `Dual64`, `Dual<`, `sensitivit`, `DUAL-DESIGN` and "a dual may". The only hits say "dual" in the sense of two reviewers (orchestration-model, experiments, review-and-dependency-policy), plus one unrelated `tangent_certificate_lane` in reviewer-style-lane. Nothing there is made false.
- **Other files the unit edits but Ev need not rule on**: `crates/topo` README tiers page, the `Replay` doc and the `AtRestPolicy` dual impl, `scripts/gates/dual-doors-only-through-the-record.sh` (it retires), `editor_core::evaluate_recorded`/`BoundToRecord` (they retire), and the geom-core README DL5.3 paragraph on "a dual's door mints and never checks".
- **Not read**: DL2 (`ContentBits for Dual<T>`). Under state 1 it goes with `Dual`; the memo keys `R` by its base bits alone, and the identity is not content. The unit should confirm that and strike DL2.

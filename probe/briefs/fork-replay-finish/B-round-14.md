## For Ev

**1. Both signed: the rule as assembled, and the DL1 sentence as put.** The other designer's closing sentence ("`CertifiedEnclosure` has no impl on any number whose derivative it would read") does not belong in state 1's text: under it no number holds a derivative, so there is nothing for it to exclude. It is fallback 2's sentence. "`CertifiedEnclosure` keeps no `Dual` impl; the compile-fail pins stay" goes: the pins (three in `dual.rs`/`real.rs` on `CertifiedEnclosure`, three on `Certifies`) each name `Dual64` or `DualInterval`, and go with the type they name.

**2. Text for state 1, old → new, against main.**

**DL1 Proposal**, from "**Proposal**: a `Dual<T>` is the tangent bundle of the `T` build" through "the compile-fail pins stay.":
> **Proposal**: a derivative is tangent transport. For each number a sensitivity request's record stores, its derivatives along the document's n continuous parameters are made in the one build that made and gated that number, and are held beside the record in a table keyed by the identity the number carries. They have exactly three uses: E4/E5 sensitivities; derivative *enclosures* for E7 monotonicity pruning and E5 contribution bounds (the same table beside a record built over an `Interval` base, its rows intervals); and nothing else. **A derivative never certifies, and no decision, gate or certificate reads one — permanently.** A base value certifies wherever it is carried. D1's *"at least for now"* closes: ERROR-DESIGN never needs a derivative to certify (E4's certified tier consumes derivative enclosures for pruning and advisory bounds, never for refusal — E9), and a future need would be a new design conversation on its own evidence, not a door left ajar. No scalar holds a derivative, so no certifying trait has one to read.

DL1's heading: "a Dual is tangent transport; it never certifies" → "a derivative is tangent transport; it never certifies".

**DL3, whole** (heading, "The measured problem", "Proposal" and its two bullets; the heading "A Dual evaluation does not run certified gates … already done" is false under state 1, since the request's own build runs them):
> ## DL3 — A sensitivity request builds one gated record; its derivatives are made in that build and held beside it
> A sensitivity request builds its own record once, at a recording scalar: each number is a base value and an identity. Every decision, gate and certificate reads the base, exactly as at the base scalar, so the record is finished by the same gates as any build. The derivatives are rows of a table beside the record, keyed by identity, filled during that build and nowhere else; a step's intermediates' rows are dropped when the step ends. The typed result is the finished record with its table: the base is certified and the derivatives carry no claim. Nothing is executed twice, so nothing is paired, compared or looked up, and no build identity is checked: the measure reads its value from the record and its derivative from the row its identity names. A number that enters the build from outside the recording scalar has no identity; its derivative reads as absent, never as zero, and a sensitivity that depends on it forfeits typed (E9). The report is of its own record and carries its own nominal values.

**DESIGN `[scalars]`** (four sentences):
- "`Dual<T>` (one in-house generic type; `num-dual` is a dev-only oracle because its std-backed transcendentals cannot satisfy the value-channel bit-identity contract), and `Sym`." → "a recording scalar (a base value with an identity; a sensitivity request's record is built at it, and its derivatives are held beside the record: DUAL-DESIGN DL3; `num-dual` is a dev-only oracle for them), and `Sym`."
- "so the f64 build, a dual's value part and the determinism contract agree" → "so the f64 build, a recording scalar's base and the determinism contract agree"
- "which `Dual` does not implement (DUAL-DESIGN: a dual may not certify — it carries a bracket in its value channel, but tangent transport is not enclosure), so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" → "and a derivative never certifies: it is held beside a finished body and is never part of one (DUAL-DESIGN DL1, DL3);"
- "**`Dual<Interval>` semantics**: *value-part delegation* — `Decide` classifies the value only, the derivative never influences a branch" → "**Derivatives never decide**: `Decide` classifies the base value only; a derivative never influences a branch". The rest of that bullet (kink conventions, the Clarke enclosure over an interval) stands, read of the rows.
- "a `Dual` and a `Sym` as much as an `Interval`: at a `Dual` the box is the neighbourhood its tangent speaks for, and at a `Sym`" → "a `Sym` as much as an `Interval`: at a `Sym`"

**DESIGN `[topology.tiers]`**:
- "At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." → "Only a scalar with certification rights has a finished type, and a door is instantiated at no other."
- "a scalar without them, such as a dual, cannot reach the gate" → "a scalar without them cannot reach the gate".

**True only under a fallback, not written here:** fallback 2: the `CertifiedEnclosure` sentence above, and "a body's numbers each carry K derivatives no gate reads". Fallback 3: round 6's DL3 (lift, lower, the row-4 mismatch).

**3. Today's `Dual<T>` under state 1: gone from the tree as a scalar.** No door is instantiated at it, so no door at a dual returns anything. Its one lasting content, the derivative rule of each arithmetic operation, moves into the recording scalar, so those rules have one home. Derivative enclosures over a box are the same table over an `Interval` base, not `Dual<Interval>`. It returns only as fallback 2's building block.

**4. `memories/` and `docs/prompts/`: nothing made false.** I searched both for the dual scalar, `Dual<`, `Dual64` and "replay"; every hit is the *dual review* procedure or determinism replay, not the scalar.

## For the orchestrator
- Made false by state 1 and not rewritten here, for the editing lane: DL2 whole (content keys feeding both channels across passes: there are no passes); DL5's and `crates/geom-core/README.md`'s wording where they name a dual; DL1's "Forecloses" bullet (`impl CertifiedEnclosure for Dual`); ERROR-DESIGN E4's "n-pass forward driver"; DESIGN `[unrepresentable]`'s example "a certification at a `Dual`"; DESIGN's crate table and companion-table rows naming `Dual<T>`; `stackup.rs`'s header.
- Unsure: "rows intervals" over an `Interval` base. Today's `Dual<Interval>` carries the Clarke enclosure in its tangent; I assume the rows do the same and have not checked it against E7.
- I wrote "recording scalar" and did not say whether it is `Probe` extended or a new type; that is the unit's, after the probe's answer on `Carries`.
- All of this text is conditional on the rule's condition holding; none of it should land before the probe reports.

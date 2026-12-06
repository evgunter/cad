# PR 8350: the text for state 1, as both designers sign it (rounds 14 and 15)

Assembled by the BOXFINISH orchestrator from `A-round-14.md`, `B-round-14.md`, `A-round-15.md`, `B-round-15.md`. Where round 15 had each designer take the other's wording of one passage, the two are the same in substance and one is written here. "A recording scalar" stands for the type; its name, and whether it is `Probe` extended or a new type, is the unit's. **None of this lands before Ev answers the state and probe 3 reports whether a payload-carrying scalar can hold certificates, with the memory and time numbers.**

## DUAL-DESIGN

**DL1, heading:** "a Dual is tangent transport; it never certifies, and the hedge closes" → "a derivative is tangent transport; it never certifies, and the hedge closes".

**DL1, Proposal** (from "**Proposal**: a `Dual<T>` is the tangent bundle of the `T` build" through "the compile-fail pins stay."):

> **Proposal**: a derivative is tangent transport. For each number a sensitivity request's record stores, its derivatives along the document's n continuous parameters are made in the one build that made and gated that number, and are held beside the record in a table keyed by the identity the number carries. They have exactly three uses: E4/E5 sensitivities; derivative *enclosures* for E7 monotonicity pruning and E5 contribution bounds (the same table beside a record built over an `Interval` base, its rows intervals, when built); and nothing else. **A derivative never certifies, and no decision, gate or certificate reads one — permanently.** A base value certifies wherever it is carried. D1's *"at least for now"* closes: ERROR-DESIGN never needs a derivative to certify (E4's certified tier consumes derivative enclosures for pruning and advisory bounds, never for refusal — E9), and a future need would be a new design conversation on its own evidence, not a door left ajar. No scalar holds a derivative, so no certifying trait has one to read.

The `Dual` compile-fail pins go with the type they name; their replacement pins that a derivative row is not a scalar (not `Real`), so it cannot reach a certifying bound. DL1's "Forecloses" bullet (`impl CertifiedEnclosure for Dual`) goes with them.

**DL2:** struck (there are no passes). In its place: "A recording scalar's content is its base bits; its identity is not content." What the memo keys a recording scalar's number by beyond that (a table row is valid within one record only) is the build's to settle.

**DL3, whole** (heading, "The measured problem", "Proposal" and its bullets):

> ## DL3 — A sensitivity request is one gated build; its derivatives sit beside it
> A sensitivity request builds its own record once, at a recording scalar. Each of its numbers is a base value and an identity; every decision, gate and certificate reads the base, so the record is finished exactly as an `f64` build is, and it is the record. The derivatives along all n parameters are rows of a table beside the record, keyed by identity, made in that build and nowhere else. The typed result is the finished record with its table: the base is certified, and the derivatives carry no claim. The finished body holds no derivative, and nothing that reads a finished body reads one. A number that enters the build from outside the recording scalar (concrete-`f64` code) has no identity, so its row reads "no derivative", never zero, and a sensitivity through it forfeits (E9). There is no second evaluation, so nothing is paired, refused per node or compared, and no build identity is left to check. The report reads the measured value and its row from the one record.

## DESIGN `[scalars]`

- Instantiation list: "`Dual<T>` (one in-house generic type; `num-dual` is a dev-only oracle because its std-backed transcendentals cannot satisfy the value-channel bit-identity contract), and `Sym`." → "a recording scalar (a base value with an identity; a sensitivity request's record is built at it, and its derivatives are held beside the record: DUAL-DESIGN DL3; `num-dual` is a dev-only oracle for them), and `Sym`."
- "so the f64 build, a dual's value part and the determinism contract agree" → "so the f64 build, a recording scalar's base and the determinism contract agree".
- "which `Dual` does not implement (DUAL-DESIGN: a dual may not certify — it carries a bracket in its value channel, but tangent transport is not enclosure), so a dual's finished body is a replay's, tier 2 alone, with no verdict to read ([topology.tiers]);" → "and a derivative never certifies: it is held beside a finished body and is never part of one, while a recording scalar certifies its base as `f64` does (DUAL-DESIGN DL1, DL3);".
- "**`Dual<Interval>` semantics**: *value-part delegation* — `Decide` classifies the value only, the derivative never influences a branch" → "**Derivatives never decide**: `Decide` classifies the base value only; a derivative never influences a branch". The rest of the bullet (kink conventions, the Clarke enclosure over an interval) stands, read of the rows.
- Lane-scalar bullet: "a `Dual` and a `Sym` as much as an `Interval`: at a `Dual` the box is the neighbourhood its tangent speaks for, and at a `Sym`" → "a `Sym` as much as an `Interval`: at a `Sym`".
- Embeddedness: "(`f64`, `Probe`, `Interval` and `Sym`; a scalar without them, such as a dual, cannot reach the gate)" → "(`f64`, `Probe`, a recording scalar, `Interval` and `Sym`)".
- Signature paragraph: "(a certification at a `Dual`, a search at a `Sym`)" → "(a search at a `Sym`)".
- Crate table (geom-core row): "(`f64`, `Interval`, `Dual<T>`, `Sym`)" → "(`f64`, `Interval`, a recording scalar, `Sym`)".
- Companion row: "The Dual contract DL1–DL6: a Dual is tangent transport and never certifies; ContentBits feeds both channels; the delegation rule; poison-vs-widen in certified lanes" → "The derivative contract: a derivative is tangent transport held beside a gated record and never certifies; the delegation rule; poison-vs-widen in certified lanes".

## DESIGN `[topology.tiers]`

"At a scalar without certification rights the finished type is a replay's: tier 2 alone, carrying no verdict, and nothing that reads a verdict accepts it." → "Only a scalar with certification rights has a finished type, and a door is instantiated at no other; a derivative is never part of a finished body (DUAL-DESIGN DL3)." (Each designer's own sentence for this is true at every scalar a door admits under state 1; this is the composite one of them wrote and the other's first clause.)

## Which text Ev's answer and the probe pick

- **State 1** (a payload-carrying scalar can certify; memory and time hold, in the wording both signed in round 18: "the build can list the numbers a step's result keeps, so that each step's working rows or tape are dropped at the step's end; with that, the largest single step's transient memory is at most 2 GB; and the build with its rows filled takes no longer, summed over the tour and the dual corpus at each document's own n, than one plain `f64` record plus n dual runs"): everything above; `Dual<T>` and its pins leave the tree, its derivative rules moving into the recording scalar.
- **First fallback** (it can certify; memory or time fails, or a step's kept numbers cannot be listed; a fixed count of derivatives inside each number; where both designers lean after rounds 16 to 18). Survive: DL1's heading and "A derivative never certifies, and no decision, gate or certificate reads one — permanently. A base value certifies wherever it is carried"; DL3's heading and its sentences on one gated build, the gates reading the base, the number from outside and no second evaluation; "Derivatives never decide"; the lane-scalar bullet; the signature paragraph; the first clause of the tiers sentence. Change: every sentence that puts the derivatives in a table, or says a finished body holds none, becomes "its derivatives are carried beside the base inside each number, and nothing that certifies reads them" / "a finished body's derivatives carry no claim"; "`CertifiedEnclosure` has no impl on any number whose derivative it would read" comes in; `Dual<T>` stays, as a K-slot number.
- **Last fallback** (no payload-carrying scalar can certify): none of the above. Round 6's text stands (DL3's lift, lower and the row-4 mismatch; the two DESIGN sentences signed then); DL1 and DL2 stay as on main; `Dual<T>` stays.

## For the editing lane, not for Ev

Made false by state 1 and to be re-worded as facts with the unit: DL5 and `crates/geom-core/README.md` where they name a dual (DL5.3's "a dual's door mints and never checks"); ERROR-DESIGN E4's "n-pass forward driver"; DESIGN `[unrepresentable]`'s example; `stackup.rs`'s header; `crates/topo`'s README tiers page; the `AtRestPolicy` dual impl; `scripts/gates/dual-doors-only-through-the-record.sh`, `editor_core::evaluate_recorded` and `BoundToRecord` (they retire). The type `Replay` stays as the box scalars' leaf until the leaf switch is deleted; only its dual meaning goes. Unchecked by either designer: that interval rows over an `Interval` base carry the Clarke enclosure E7 needs.

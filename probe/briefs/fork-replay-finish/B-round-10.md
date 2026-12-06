## For Ev

One sentence for you changes, from point 4: **the bundle is a plainly better type under the tape than under the re-run**, on what the body type can hold.

- **Under the tape.** The gated build runs at a recording scalar: each number is an `f64` value with an identity the tape assigned when it was computed. A body's stored numbers carry that identity in the number itself, in the body's own scalar. The tangent is then one flat table from identity to derivative, written in one place: the push at the end of a step, for that step's outputs. Matched by construction: the key is inside the number it belongs to. There is no second schema and nothing to compare.
- **Under the re-run (Y).** The body type cannot hold a number with no value, so "a tangent with no values" has only two forms. Either a table beside the body, which needs a hand-written visitor over every kind of stored record (edge descriptions, pcurve rows, surfaces) kept in step with the body's fields by hand. Or a dual body held together with the record's body and checked against it, which stores the values twice between steps and is the witness form we set aside. So Y as I described it ("no dual body is kept") is not something the types hold without one of those two costs.
- What this does to the rule: under threshold, the tape. Over threshold, what stands is the second form (a dual body held with its record's body, checked where it is made), not the first.

## For the orchestrator
1. **Under threshold: I hold "the tape, outright"**, and point 4 strengthens it. The other reading is not wrong about the consequence (box enclosures and second derivatives each become their own tape), only about calling it an open choice: a dual kept in every door for uses no production code has is building for an imagined case (designer.md §4). Ev can overrule a recommendation as easily as answer a choice. If the other designer will not move, put it as a recommendation with that one consequence stated.
2. **Drop the ratio.** The absolute 2 GB bound alone.
3. **Time, one sentence:** "one taped build plus n pushes takes no longer than one plain `f64` record plus n dual runs, per document at its own n." The 2× on the recorded build alone goes: with recording on request only, the recorded build's cost matters only inside that total. It returns, as 10%, only if recording were always on.
4. **Notes on the type.**
   - The recording scalar has a value, so it meets `Real`; it must also certify as `f64` does and carry certificates (it is the gated build). `Probe` is the precedent to read.
   - Intermediates' identities die with the step's tape; only a step's stored outputs need identities that outlive it. A constant has none and has zero derivative.
   - The Q0 note's finding that a part's own record body is not kept bears on both states: under the tape the part's build is itself recorded, so nothing needs keeping; under the re-run it would have to be kept.
   - The note's point that the profile's first pass runs at `f64` inside every evaluation is a place where numbers may enter the recorded build from outside the recording scalar. Ask the probe lane to count it with the other concrete-`f64` sources.

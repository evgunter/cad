## For Ev

**1. One text.** I sign the other text as written for every passage not listed here, with the three amendments and two additions below. Its version is fuller where we differ, and it says "a recording scalar", which I take.

- **DL1, heading and Proposal: the other text, whole.** It carries the sentence already put to you, and it closes D1's hedge in the derivative's terms.
- **DL3: the other text, whole, replacing "The measured problem" too.** I withdraw keeping that paragraph. Its subject is `evaluate::<Dual64>` failing the gates, and under state 1 no such evaluation exists.
- **`[scalars]`, instantiation list, "a dual's value part", the `CertifiedEnclosure` sentence, the `Dual<Interval>` bullet and the lane-scalar bullet: the other text.** It matches mine in substance and is better worded.
- **Embeddedness parenthesis (amendment 1).** I keep mine: "(`f64`, `Probe`, a recording scalar, `Interval` and `Sym`)". The parenthesis lists the scalars that can reach the gate, so leaving out the recording scalar makes the list false. "A scalar without them cannot reach the gate" goes, because under state 1 no such scalar is instantiated, so the clause excludes nothing.
- **`[topology.tiers]` (amendment 2).** "Only a scalar with certification rights has a finished type, and a door is instantiated at no other; a derivative is never part of a finished body (DUAL-DESIGN DL3)."
  - Both versions are true at every scalar a door admits under state 1: `f64`, `Probe`, the recording scalar, `Interval` and `Sym` each hold the at-rest finished type.
  - The leaf the box scalars hold behind the sweep switch is a leaf, not a finished type.
  - The other text's first clause is the sharper of the two; mine adds the derivative clause.
- **Signature paragraph (amendment 3).** "(a certification at a `Dual`, a search at a `Sym`)" becomes "(a search at a `Sym`)". My "a certification of a derivative" was wrong, because the paragraph is about scalars and a derivative is not a scalar.
- **Crate table (addition).** "(`f64`, `Interval`, `Dual<T>`, `Sym`)" becomes "(`f64`, `Interval`, a recording scalar, `Sym`)".
- **Companion row (addition).** "The Dual contract DL1–DL6: a Dual is tangent transport and never certifies; ContentBits feeds both channels; the delegation rule; poison-vs-widen in certified lanes" becomes "The derivative contract: a derivative is tangent transport held beside a gated record and never certifies; the delegation rule; poison-vs-widen in certified lanes".
- **DL2: false as a whole, and retired** (the other text is right). There are no passes. What the memo keys a recording scalar's number by is a question for the build: its identity is not content, but its table row is only valid within one record. That is the build's to settle, not a sentence for you.

**2. What is conditional.** Your yes to the state and the probe's answer together pick the text:
- **State 1 (the rule's condition holds):** all of the text above.
- **Fallback 2 (a fixed count K of derivatives inside each number):**
  - *These survive:* DL1's heading and its never-certifies sentences, the determinism sentence, "Derivatives never decide", the lane-scalar bullet, the signature paragraph, the crate table, the companion row, and the `[topology.tiers]` first clause.
  - *These change:* in DL3 and the instantiation list, "held beside the record" becomes "carried inside each number; nothing that certifies reads them". "A derivative is never part of a finished body" becomes "a finished body's derivatives carry no claim". The `CertifiedEnclosure` sentence becomes "no certifying trait reads a derivative".
- **Fallback 3 (the re-run with its check):** the round-6 text applies, with row 4 as amended. Today's dual stays at the doors inside a step, so the `[topology.tiers]` clause "a door is instantiated at no other" is false there and round 6's sentence stands instead.

## For the orchestrator
- I agree none of this lands before the probe answers whether a payload-carrying scalar can hold certificates through `Real::Carries`, and reports the memory and time numbers.
- The other designer's list of files made false and not rewritten here is complete as far as I can see: DL5 and the geom-core README, DL1's "Forecloses" bullet, ERROR-DESIGN E4, `[unrepresentable]`'s example, and `stackup.rs`. Add the retiring gate script, `evaluate_recorded`/`BoundToRecord`, and `Replay`'s docs.

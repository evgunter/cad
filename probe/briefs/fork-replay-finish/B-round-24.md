## For the orchestrator

My round-23 `For Ev` stands. I sign the merged text as it stands, with three replacements: one you asked for (K), one you offered (the list), and one sentence I now find false on reading what it cites.

**Your point 2, the cost undertaking:** it meets my point. The rule says "reported to Ev; it is not a condition", and the return tied to the 1.1 to 1.5 plain builds Ev was told is yours, in the PR body and the unit's row. Signed.

**(1) `K` in DL2.** Replacement:
> "and a document with more parameters n than the largest compiled slot count K, built ⌈n/K⌉ times, reuses the parameter-independent subgraph across those builds the same way."

The rule's "the largest compiled count K" I sign as written.

**(2) The certificate list: I sign the sentence without the list.**
> "No certificate is copied from the dual body: each is earned at the base, or read from a finished base operand where its support is bit-identical, as at any finish."

I cannot show the list is complete, and one entry of it is not what I took it for. What I found:
- An edge's `Certificate<T>`: stored on the edge record, `EdgeCurve.certificate: T::Carries<Certificate<T>>` (`geom-brep/src/certify.rs`, `pub struct Certificate`, and the probe's map note for the field).
- A pcurve row's `PcurveCertificate<T>`: `geom-brep/src/pcurve_cache.rs`, `pub struct PcurveCertificate`, held in a row's `PcurveCache`.
- A locus's `LocusCertificate<T>`: `geom-brep/src/locus_certificate.rs`, on the edge record's `locus`.
- "A turn's" is `CertifiedTurn<T>` (`certify.rs`, on the edge record's `turn: Option<CertifiedTurn<T>>`). Its doc says "Minted by check 2 alone", but the probe's report says a dual holds one too ("a witness the dual mints"). So whether it is a certificate in the sentence's sense is not settled by what I read.
- `OffsetCertificate` (`geom/src/surfaces/approx.rs`) is not generic in the scalar and sits inside an approximated surface's description, which a body's surface slot can hold. It is a certificate stored on a body, and my list missed it.
- `SsiCertificate<T>` (`geom-brep/src/ssi/certify.rs`): I found no use of it in `certify.rs`, `pcurve_cache.rs` or `topo/src/body.rs`, and the probe's census of types reachable from `Body` does not list it. I have not shown it is never stored.

So the general sentence is the decision; the list would be a claim about code that neither of us has verified, and it would rot. Which records count as certificates is for the unit's derive to state type by type.

**(3) The two unchecked sentences.**
- *DL2's reuse sentence: checked, it may be made.* `editor-core/src/eval/memo.rs`, `impl<T: ContentBits> ContentBits for geom_core::Dual<T>`: `feed` feeds `self.value` then `self.deriv`. So the key holds both channels today, and DL2's own argument (a node not downstream of a seeded parameter carries identical bits in both builds, so the same key) carries over to several builds. With more than one slot, "feeds every slot" is the built state.
- *The poison sentence: it is not E9's, and it is false of the standing rule.* Read `docs/ERROR-DESIGN.md`, "E9 — Tangent poison never refuses": its addendum is about `Dual<Interval>` work. Derivative-channel degradation (Clarke straddle hulls, kink jumps) never contributes to a leaf's refusal, and "a degraded tangent forfeits exactly its uses". It says nothing about a number entering from outside the scalar. What governs that is geom-core's README, "DL5.2 — re-entry": "A runtime `f64` does not become a free `T`", and of a solved value the model determines: it "is owed to a dual with the tangent of the equation it solves; where that construction is not built, the dual build refuses there as not implemented." So today nothing enters a dual as poison: it enters with its tangent, or the build refuses. The merged sentence would add a third outcome, a silent entry marked poison, that DL5.2 does not allow and that neither of us designed. Replacement:
> "What may enter a dual from outside the scalar, and with what tangent, is DL5.2's, unchanged: a number the model determines enters with the tangent of what determines it, or the dual build refuses there."

Looked: ERROR-DESIGN E9 as quoted; `crates/geom-core/README.md` on main, the DL5.2 table and the paragraph beginning "A proposal (DL5.2) has no derivative the model determines". I had written the poison sentence in round 14 from DL6's one-line mention of E9 without reading either; that was my error.

**Everything else in the merged text: signed as it stands**, including the pair sentence amended for a box base, "that carries its parameters", the three DL5.3 edits, and both DESIGN sentences.

**One note for the unit, not the text.** The DL5.2 replacement means the offset and shell fits and a measure's quadrature keep refusing at a dual, as today. Whether such a door may instead run on the pair's finished base body and return a result that a sensitivity cannot pass through is still its own question; the text is silent on it and should stay so.

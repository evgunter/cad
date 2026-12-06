Signed as merged, with three replacements: one defines K, one drops an unchecked list, and one replaces a sentence that is false. No change to For Ev.

**1. K in DL2.** In "and a document with more parameters than slots, built ⌈n/K⌉ times, reuses the parameter-independent subgraph across those builds the same way.", replace "than slots, built ⌈n/K⌉ times" with "than the largest compiled count K of slots, built ⌈n/K⌉ times".
- Checked against `editor-core/src/eval/memo.rs`, the `ContentBits` trait doc ("`Dual` feeds BOTH channels — the memo's seed-soundness law") and `impl<T: ContentBits> ContentBits for geom_core::Dual<T>`, which feeds `self.value` then `self.deriv`.
- A node downstream of no seeded parameter carries identical value and tangent bits in every build, so it gets the same key and is reused. That holds unchanged when `deriv` holds K slots, provided every slot feeds. Feeding every slot is a built-state requirement on the impl, not today's tree.
- Reuse needs the prior evaluation threaded through. `evaluate(doc, prior, …)` takes it (`eval/mod.rs`, `pub fn evaluate`).

**2. The certificate list: sign without it.** The sentence becomes: "No certificate is copied from the dual body: each is earned at the base, or read from a finished base operand where its support is bit-identical, as at any finish."
- On a body today: an edge's `Certificate` is `EdgeCurve.certificate: T::Carries<Certificate<T>>` (`geom-brep/src/certify.rs`, struct `EdgeCurve`). Beside it in the same struct are `turn: Option<CertifiedTurn<T>>` and `locus: Option<LocusCertificate<T>>`. A pcurve row's `PcurveCertificate` sits in `PcurveCache`.
- So the "turn" in the list is `CertifiedTurn`, a certificate in substance with no "Certificate" in its name.
- `OffsetCertificate` (`geom/src/surfaces/approx.rs`) is stored on a body, inside `ApproxSurface` and so inside `Surface`, and the list omits it.
- `SsiCertificate` (`geom-brep/src/ssi/certify.rs`) sits in `pair_section::FittedCarrier`, a section result. I did not establish whether any stored record keeps it.
- So the list is incomplete for one kind and unchecked for another, and the sentence holds without it.

**3. The poison sentence is false; replace it.** The sentence is "A number that enters from outside the scalar has no derivative: it reads as poison, never as zero, and a sensitivity through it forfeits (E9)."
- What E9 says (`docs/ERROR-DESIGN.md`, "E9 — Tangent poison never refuses"): a *degraded* tangent forfeits its uses and never refuses. It says nothing about numbers entering from outside.
- What DL5.2 says (geom-core README, the table under "DL5.2", and the paragraph on proposed values), as two cases:
  - A constant enters through its door with zero derivative. That is correct, because nothing moves it, so "never as zero" is false.
  - `f64`-built data never becomes a `T`. A proposed value is admitted only through `Certifies`-bounded doors a dual cannot reach. The dual side of such a door, for example a stored crossing parameter, "keeps the base value's bits and adds the tangent of the equation it solves", or refuses typed where that construction is not built (README, DL5.2–DL5.3).
- So no number enters a dual as "underived".

Replacement:
> No number enters a dual build from outside its arithmetic except as DL5.2 allows: a constant, whose derivative is zero because nothing moves it; and a proposed value, which a dual takes with the tangent of the equation it solves, or refuses typed where that is not built. A degraded derivative forfeits its uses and never refuses (E9).

**4. Your undertaking on cost meets my point.** My objection was to a threshold in the rule's text. Your undertaking is the orchestrator's, written in the PR body and the unit's row, and tied to the 1.1 to 1.5 plain builds Ev was actually told. That is the right place and the right figure.

Everything else in the merged text I sign as it stands. That includes the DL3 pair amendment and the slot-to-parameter sentence, and leaves `[topology.tiers]` unchanged.

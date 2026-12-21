# Designer C — first report (2026-12-21), as delivered (condensed by the orchestrator; key claims verbatim)

- Answer: check 4 reads how far a face's surface has to move before the crossing leaves the narrower face or disappears: m = sin θ·s − ½|κ_rel|·s², s = min(R, sin θ/|κ_rel|) (= sin²θ/(2|κ_rel|) past R ≥ sin θ/|κ_rel|). R = lesser of the two faces' runs across the edge (run_from_edge with the spanning raise moved into the one recipe); κ_rel unsigned, from tangent_jet; curvature arms stay as a ceiling on s. One home: the fold in geom_brep, so check 4, must_carry_over_edge, boolean rim routing, certify and split move together. Second order keeps arm min(R, curvature arms).
- One line of argument: curvature caps the reach of a first-order angle, not the extent, so it belongs in the reading; narrower is already ratified (geom-core README "Two directions"; census "shorter cell"; #5354).
- Confidence: likely (arithmetic: sure; curl-away a real class failure: likely; curvature-arm ceiling at large θ: unsure).
- Rejected framing: yes — the embedding question no longer levers (PR 8452, 8533); what must serve every reader is a correct class; no run needs keeping for the question.
- Proposed changing ratified text: no (farther lives only in code docs).
- Alternatives: narrower run keeping 1/κ cap; farther run + curvature term; min(sinθ·R, sin²θ/2κ) (same classes, up to 4/3× too high near R ≈ θ/κ, acceptable fallback); signed κ; leave to the question; sharper per-side meter.
- Off-question: no-run-gate (#8537) must keep run_from*/Locus/spanned raise; the spanning raise froze symbolic-scalar contradiction checks (1432/2217) per work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md — a feasibility cost; stale docs (folded_lever_arm, wedge_reach module doc) belong with no-run-gate.
- Tokens: not reported at hand-back (see notification).

# Design fork: the tangent lens at a cylinder node (EMBEDCHART; from PR 8052, row a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order)

2026-12-03 04:15Z. Protocol `docs/DESIGN-FORK-PROTOCOL.md` at origin/main.
Arm byte 107 (>= 86: two designers). Label byte 63.
Fable usage is out (in chat, 2026-12-02): every designer runs on Opus 5.5 (as configured; served model to be read from each session).
So every label is Opus 5.5. The arms are not an Opus/Fable comparison.
Problem statement: `briefs/design-node-lens.md` on embedchart/briefs.

2026-12-03 04:50Z. Round 0 in: A (`session_01BJC3B4Z5u9GJEQAPsqgKJp`) and B (`session_01BJC3B5DTUjsiWzwcrQD9bq`), both recommending to read the lens with the typed `SecondOrder` refusal as the remainder. They agree on the direction and on a node concession of about √(band/κ), but differ on mechanism: A uses a second-derivative lemma with a `Zero::Lens` presentation, B a pencil-product identity on first-order planes. They also differ on whether the concession touches ratified text: A says no; B says it changes what DESIGN's finished-body clause certifies at a tangency. Reports: `round0-A.md`, `round0-B.md` (For Ev verbatim; For the orchestrator abridged). Round 1 sent to both.

2026-12-03 05:25Z. Round 1 in. The positions crossed. A now recommends the pencil product and says the concession amends `[topology.tiers]`'s finished-body clause ("run times the angle's sine", DESIGN.md:965-971), which makes it Ev's call. B now recommends A's second-derivative rule and says no ratified text changes, because `[tolerance.epsilon]`'s "1/κ_rel for tangency" lever (DESIGN.md:606-613) already meters a sagitta.

Still agreed: read the lens, not both mechanisms, a typed `SecondOrder` remainder, the √(2·band/κ) ball, and one carrier is enough.

Positions moved but did not meet, so round 2 puts the question beneath directly:
- Does the finished-body clause, levered through `[tolerance.epsilon]`, already certify a zero-angle tangency at its sagitta, or does it need amending?
- Does reach without a witness outweigh fewer new parts?

2026-12-03 05:20Z. Round 2 in; converged. Both recommend: build the pencil product now, keep the second-derivative rule as a later arm once a witness (internal tangency on offset axes, a plane at a torus saddle) exists; certifying the lens needs a sentence added to `[topology.tiers]`'s finished-body clause, since that clause defines its own lever (the run) and reads run × sine, which is zero at a tangency, and its "inside the band refuses" sentence then refuses the lens. B moved back to its round-0 position on the clause on that reading; A held. B withdrew its residual objection (R decides at the band; f64 rounding sits far inside the √(band/κ) ball). Remainder on both sides: `Uncertified { shared: Vertex(V), arm: SecondOrder }` replaces the "unread corner" refusal; if Ev declines the sentence, the lens refuses that way. Reports: `round1-A.md`, `round2-A.md`, `round2-B.md` (verbatim). B's round-1 report (B adopted A's second-derivative rule and read the clause as untouched under `[tolerance.epsilon]`) is summarised above at 05:25Z; its text is in B's session.

# Designer B — first report (2026-12-21), as delivered (condensed by the orchestrator; key claims verbatim)

- Answer: an edge's angle is real only where no move within the band takes the edge off either face or makes the surfaces tangent beside it. Meter = min(m1, m2) against the band: m1 = sin θ × R_n (narrower face's run across the edge, from the whole carrier; from below for a sign, from above for a Zero); m2 = sin²θ / (2|κ_rel|) from the pair's jet (tangent_jet), taken before the class is settled. Replaces folded_lever_arm in the first-order wedge; R_n also replaces the farther reach in reach_from_vertex, the second-order arm and the pairing's arm.
- One line of argument: "farther" is already overruled by geom-core README "Two directions … levered at the lesser" (14d2a1f284c, Ev on PR 8972) and [topology.census]; m2 guards the edge's existence under a sub-ε move, which nothing downstream sees (near-π wide-face hole).
- Confidence: likely.
- Rejected framing: partly — the embedding question no longer levers (PR 8408); the real hole is the m2 case with wide faces, not the strip.
- Proposed changing ratified text: no change needed; ADD one sentence to [topology.tiers] or check 4's README entry (needs Ev): "Two faces leave an edge along different directions only where no move within the band takes the edge off either face or makes their surfaces tangent beside it. Today's means: …".
- Verdict: keeps nothing new — check 4 levers at the lesser of the kept edge_runs (Tier3Facts), one recipe with the question's extent_of.
- Alternatives: B lesser run, keep fold; C census's largest gap; D leave to gate; E m2 written into the arm.
- Off-question: spanned raise must move into tier 3's kept run (closes work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md); run_from_edge_by_covers test-only; other "farther" readers to audit (wedge_reach::Farther in boolean, sweep README one-cap end, pcurves::decision::edge_reach).
- Tokens: not reported by the harness for this agent at hand-back.

Check4 designer B (Opus) first-report tokens: 170088.

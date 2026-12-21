# Designer A — first report (2026-12-21), as delivered (condensed by the orchestrator; key claims verbatim)

- Answer: check 4 reads one quantity, the parting (how far each face, over its own run across the edge, gets from the other face's surface; the lesser of the two). Current means: first-order reading = sin θ × min(w, sin θ·ρ/2), w = the narrower face's run across the edge (from the carrier), ρ = the pair's relative curvature arm, unsigned. Zero first order → tangent_second_order as today with arm min(w, ρ1, ρ2). Verdict keeps the class, no lever.
- One line of argument: an angle governs the gap only out to ~θ·ρ, so today's fold (θ × ρ) levers at a lateral length, not a gap; the narrower run is what geom-core README "lever at the lesser extent", [topology.census] "shorter cell" and Ev's #5354 already say.
- Confidence: likely (narrower run: sure; curvature term: sure on arithmetic, likely as meter; unsigned over signed: likely).
- Rejected framing: yes, in part — PR 8452 removed the lever from the embedding question, so "one recipe serves both readers" is stale; the question's distance asks do not catch the near-π strip.
- Proposed changing ratified text: yes — crates/topo/README.md tier 3 "θ = ε/r" sentence and its [topology.tiers] echo; wedge_reach.rs "farther face's" (agent-written, unratified).
- Alternatives weighed: B narrower run only; C signed curvature term; D leave to the question; E enclosure reading (A as its current means).
- Off-question: collision with embed/no-run-gate (#8537) deleting run_from*/Facts.edge_runs; TangentIntersection certification on the cylinder row unchecked (HONEONE parallelism row); ONEROUND turn-lever PR 7262.
- Tokens: 146890 (first report).

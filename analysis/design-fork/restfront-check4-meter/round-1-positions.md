# check 4 meter — round 1: the three designers' positions (labels A, B, C)

All three agree: (i) the narrower face's run across the edge (from the edge's whole carrier) replaces the farther face's reach from the middle — already the ratified rule in geom-core README "Two directions" / [topology.census] / #5354; (ii) curvature enters as the second-order parting term sin²θ/(2|κ_rel|), not as a fixed 1/κ lever; (iii) κ_rel unsigned (the curl-away case is a real class failure under a sub-ε move); (iv) the run recipe (run_from_edge, Locus, the spanning-face raise) must stay as tier 3's, against EMBED's dispatched no-run-gate unit (PR 8537); (v) the embedding question no longer levers (PRs 8452, 8408, 8533).

Where they differ:

1. **The formula.**
   - A: first-order reading = sin θ × min(w, sin θ·ρ/2), ρ the pair's relative curvature arm. (= min(sin θ·w, sin²θ·ρ/2).)
   - B: min(m1, m2), m1 = sin θ·R_n, m2 = sin²θ/(2|κ_rel|) from tangent_jet. States the two as two readings, not one arm, because the README says "a dimensionless factor belongs to the reading, not the arm" and arms come only from extents, 1/κ_rel or the session box.
   - C: the exact parting m = sin θ·s − ½|κ_rel|·s², s = min(R, sin θ/|κ_rel|). Argues the min form "reads up to 4/3× too high near R ≈ θ/κ, the unsafe direction for a definite crease, and the exact form costs nothing more"; min form is "an acceptable fallback". Curvature arms stay as a ceiling on s at large angles (unsure that the ceiling never binds wrongly).

2. **What the verdict keeps.**
   - A: the class (and its turn or end) and no lever; "no reader needs more" since PR 8452.
   - B: nothing new — check 4 levers at the lesser of the runs Tier3Facts already keeps (edge_runs, read in check 2 by WedgeReach::runs_from_edge), so class and the question's extent_of read one number ("where it still reads extent_of"; whether those arms are residue was not checked).
   - C: the run is tier 3's own quantity for check 4; the question reads only the class, ends and ties, so no run needs keeping for the question.

3. **Ratified text.**
   - A: crates/topo/README.md tier 3's "bounded away from the ends by θ = ε/r" should say which r; proposes, for Ev: "an edge's angle is real where its first-order term alone carries each face, over its own run across the edge, past the band of the other; today's means: sin θ levered at the lesser of the narrower run and sin θ·ρ/2". Also proposes writing the principle as the general enclosure reading (each face's distance to the other surface enclosed over the run) with the formula as today's means.
   - B: no ratified text needs changing; ADD one sentence (needs Ev, it binds check 4): "Two faces leave an edge along different directions only where no move within the band takes the edge off either face or makes their surfaces tangent beside it. Today's means: the sine levered at the narrower face's run across the edge, and the depth sin²θ/(2κ_rel) at which the surfaces turn tangent, the lesser held against the band."
   - C: no ratified text needs changing; "farther" lives only in code docs, which change with the code.

Other points raised by one designer only:
- A: a TangentIntersection may fail to certify on the cylinder row once it reads tangent (HONEONE's parallelism-check row may gate this); worth one measured row before the [ev] PR. Also: the near-π strip that continues the plane is caught by nothing downstream.
- B: |κ_rel| at a large-angle crease: a definite crease may bound m2 from per-surface arms (|κ_rel| ≤ κ1+κ2), but a Zero needs the jet's lower bound. Other "farther" readers to audit: wedge_reach::Farther in boolean, sweep README's one-cap end, pcurves::decision::edge_reach.
- C: moving the spanning raise into tier 3 froze symbolic-scalar contradiction checks (1432/2217) per work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md — a feasibility cost; read both argument orders off a tangency.

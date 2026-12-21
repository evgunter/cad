# Round 1 (2026-12-21)

Shown to each designer: ~/.local/share/cad-work/rf-check4-round1/positions.md (copied below), labels only.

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

# Round 1 answers
## C, round 1
- Formula: moves to B's statement (two levers, no arm: README "a dimensionless factor belongs to the reading, not the arm"); keeps the exact value m = max_{0≤s≤R}(sin θ·s − ½|κ_rel|s²) because min(m1,m2) reads up to 4/3× high on the crease side. Drops its curvature-arm ceiling for B's bound (crease: |κ_rel| ≤ κ1+κ2; Zero: jet lower bound).
- Verdict: holds class-only in the final state; concedes main still levers at extent_of (injective.rs) on edge_runs, so in the interim check 4 should read the same edge_runs (B's one-number point, for the interim).
- Ratified text: moves from "none" — A's place (topo README tier 3 "θ = ε/r" sentence, which r unstated) with B's principle wording; today's means as a separate clause.
- Supports A's measured TangentIntersection row before the [ev] PR; agrees near-π strip is caught by nothing downstream; supports B's audit of other "farther" readers.
## A, round 1
- Formula: moves to C's exact form stated B's way (two readings, no arm); confirms the 4/3 arithmetic (min form θ²/2κ vs true 3θ²/8κ at R=θ/2κ). Definite crease reads C's m from below (R below, |κ_rel| above, κ1+κ2 suffices); a Zero reads min(m1,m2) from above. Doubts C's large-angle ceiling is needed (C has since dropped it).
- Verdict: withdraws "keeps no lever"; on main injective.rs still levers at extent_of/edge_runs (PR 8537 open). Position: run is tier 3's, read once and kept in Tier3Facts; check 4 levers at the lesser kept run; whether the question goes on reading it is PR 8537's. Spanning raise must live in the run's home (or at check 4's read); Ev should be told which, given the symbolic-scalar cost.
- Ratified text: holds that a sentence is added for Ev (threshold beside a curved face moves from ε/r to ~√(2ε/r)); adopts B's wording; keeps the enclosure reading as the general means.
- Open risk unanswered: TangentIntersection certification on the cylinder row; one measured row before the [ev] PR.
## B, round 1
- Formula: moves to C's exact form (confirms 4/3; shows C's form ≤ both m1 and m2, (θ−κR)²/2κ ≥ 0, so it guards both failures); holds it is a reading, not an arm; Zero needs the jet's lower bound on |κ_rel|; C's ceiling safe as a cap but unsure it never binds — wants a 90°-beside-band-scale-radius row.
- Verdict: moves to A/C's final state (no run kept for any reader; check 4 reads the run inside tier 3; PR 8537 keeps the recipe, drops the kept fact and the question's reads).
- Ratified text: holds its principle wording, moves the site to A's (topo README "θ = ε/r" sentence, line ~788); proposes text: "…bounded away from the ends wherever no move within the band takes the edge off either face or turns their surfaces tangent beside it. Today's means: the greatest parting the first two orders give across the edge over the narrower face's run, sin θ·s − ½|κ_rel|·s² with s the lesser of that run and sin θ/|κ_rel|, held against the band."

Outcome: converged (formula = C's exact parting as a two-lever reading; verdict adds nothing, run computed inside tier 3, kept-fact fate is PR 8537's; ratified text = topo README tier 3 'θ = ε/r' sentence, B's principle wording). Residual implementation detail: C's large-angle ceiling on s (C, A drop it; B wants one row). Tokens at round end: A 158728, B 183135, C 180192 (harness totals).

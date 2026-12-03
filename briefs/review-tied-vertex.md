# EMBEDCORNER — review of PR 8097, tied-vertex (dual review: you are one of two)

PR 8097, branch `embedcorner/tied-vertex`, **frozen head named in your
dispatch**, base main. Unit:
`work/embedcorner/tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact.md`.
The decision it builds is PR 8059 (merged): `[topology.tiers]` tier 3's
legality list ("…and so is a **tied vertex**…, each kept as a fact of
its edge or vertex") and the question's verdict reads; read the PR's
comments too. The second-order spike's report
(`measure/second-order-spike.md` on `origin/embedcorner/second-order-spike`,
items 4–5) says what the fact must carry for the arm that will read it.
Another reviewer reads the same head with this brief; you do not see
each other's work. Read `docs/prompts/reviewer-style-lane.md` in full
(its output section is owed), the PR body (the record), the diff, and
the trace on `origin/embedcorner/tied-vertex-measure`.

**Why dual.** A new tier-3 legality reading every body passes through
(`tied_vertex.rs`, from `tier3_local_checks_marked`), a new refusal
(`TiedVertexUnread`), and a change to check 9's corner arm
(`pinch_corners_at` → `wedge_holds_tied`). A wrong "legal" lets an
undecidable vertex through the gate; a wrong refusal refuses valid
bodies; a wrong corner order misses a crossing.

Falsify, by execution where you can; HOLDS / FALSIFIED / UNSURE with
evidence:

1. **Detection is fail-closed**: a pair the band cannot part at first
   order is read as tied, never passed as apart — sine levered at the
   shorter edge's extent from below (`edge_extent_inf`), senses decided
   alike. Try a small decided angle on a long and a short edge, an angle
   just past the band, opposite rays, a curved edge whose tangent at the
   vertex is read from a rounded parameter, a vertex where three or more
   half-edges meet (are all pairs read?).
2. **The second-order decision** (`tied_germ_turn`, sagitta at the
   shorter extent, against the band): right sign, right arm, both the
   horn (about the face's outward normal: `Cusp` vs `Slit`) and the
   two-faces case (about the parting direction). Try curvatures alike to
   within the band at a long arm and at a short one; a horn on a curved
   face; NURBS sides; a chart pole (the spike's item 4).
3. **`Alike` left to the census**: two sides whose parting reads Zero
   coincide to the tolerance and are the census's overlap, neither kept
   nor refused at tier 3. Is that sound — can a tie that is *not* a
   coincidence read `Alike` (Zero parting at the band but parting
   beyond it), and then pass tier 3 unread with nothing downstream
   reading it? Find what confirms these at tier 3′ and whether every
   `Alike` reaches it.
4. **The fact carries what the arm needs** (spike items 4–5): the shared
   ray, the two sides, the parting direction, κ_rel's enclosure (from the
   vertex, not a cell), the arm, the horn's face and end; read through
   the bundle only (`Geometric::facts().ties(v)`), never the bare body.
5. **Check 9's corner arm** (`wedge_holds_tied`): a tied corner holds no
   side apart from its ray when a horn, every such side when the whole
   turn but a horn. The PR says M6/M7 first survived every body and are
   pinned only by unit rows, and that no measured body's pinch verdict
   moves. Build a pinch at a tied corner that the old first-order
   reading got wrong, if one exists; test the claim "a crossing no valid
   body holds".
6. **Nothing valid is refused**: topo 4521/4522 (the roster now fixed),
   sweep 2950/2950 with 0 refused, the tour byte-identical; the only new
   refusals are the in-band fixture and a body check 1 already refuses.
   Reproduce the sweep tally if you can (`TIED_TRACE`).
7. **The mutants** (M1–M10) reproduce; a one-ulp mutant at each strict
   decision (detection, second order) reds somewhere.
8. **Couplings**: RESTFRONT's row edited, not closed, and the bullet it
   closes is truly closed; the two rows filed (`censusread`, `splitdoor`)
   and `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair`
   carry real residue; the display-payload gate count change (14 → 15)
   is justified; the inherited `recourse_roster` red is main's and names
   no `tied_vertex_*`.
9. **CI** on the frozen head: kernel red only on main's reds
   (`ruled_region_rows::a_cones_circle_legs…`, tracked under
   `work/green/`; the roster row as above). The mesh-budget job is not
   gating.

Mechanics as in `briefs/review-short-other-edge.md`; probes on
`embedcorner/review-tied-vertex-<a|b>` (never merged). Report ≤150
lines: verdict, per claim, MAJOR / MINOR / NOTE (MAJOR marked
DEMONSTRATED or BY-INSPECTION), `## Style`. Commit as
`review/tied-vertex.md` on your branch and push. Do not name your model.

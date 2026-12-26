# Lane `line-arc-tangent` (EMBEDCORNER, 2026-12-26)

Common terms: `briefs/duet-common-1226.md` on this branch. Read it first; it binds.

**Your rows:** two P1s and the P2 that holds the fact to build, all in `work/embedcorner/`, whole bodies:
- `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`
- `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`
- `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair` (its "Decided" section is Ev's ruling, PR 9070)

**Step 1, measure (the counts were last read 2026-12-20, before PR 10220).** On today's main, read every ask of
`sweep`'s `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`, `…_turned` and
`…::a_box_along_an_inflection_ruling`, with EMBEDWALK's instrument (`embedwalk/budget-remeasure-instrument`,
cherry-picked onto a MEASUREMENT ONLY branch `embedcorner/line-arc-tangent-measure`, run with `probe.yml`), at ε 1e-9
and 1e-12, f64. Report Embedded / Crosses / Departure (at an edge, at a vertex) / Budget per test, and for each
non-`Embedded` ask its pair, vertex and exit. If no `Crosses` is left, the fillet row's close condition holds: say so
with the table, and the orchestrator closes it.

**Step 2, build what Ev decided (PR 9070) against what is left.** Tier 3 keeps, as a fact of the vertex, an edge
that leaves the vertex tangent into another face's corner: the edge, the other face and the side the edge bends to
(read one order down; `geom_brep::enters_material_order2` is the edge-against-plane reading). It keeps no arm and no
run. A wrong-way bend is a finding; a bend inside the band refuses, naming the contact. The embedding question then
reads that fact for the departure path's plane cell at a vertex shared alone (forms 2 and 3 of the departure row),
and never decides the side again. Build it in `crates/topo/src/tied_vertex.rs` and its readers, beside the ties
that exist; update the module's "What is not read" paragraph. If the 20 asks of step 1 turn out not to be this shape,
stop after step 1 and report what they are.

**Fence.** EMBEDGATE is building the face-against-face fact at a vertex (`tier-3-keeps-no-tie-at-a-lens-node`,
PR 10175, `embedgate/tied-faces`), in the same module. Read that PR before you design your fact's storage, so the two
facts sit side by side; do not build the face-against-face case. Announce the seam in the PR body.

**Body rows:** the inflection ruling's 20 asks turned `Embedded` (or refused at a named exit you argue), unit rows
in `crates/topo` for the fact (an edge bending into the face's material, one bending away, one inside the band), in
the program's poses, at both scalars.

**Review tier: dual** (letter H, logged): two reviewers will try to make the fact certify a crossing; number your
claims to falsify.

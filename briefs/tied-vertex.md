# EMBEDCORNER — tier 3 decides a tied vertex (implementer brief)

Branch `embedcorner/tied-vertex`. Common terms:
`briefs/wave2-common.md` (binding; its census-door trace and tour walk
apply where the change moves an embedding verdict — this one should
move none, so say so with the walk). Review tier: **dual** (a new tier-3
legality fact every body passes through; a wrong "legal" lets an
undecidable vertex through the gate, a wrong "illegal" refuses valid
bodies).

Unit: `work/embedcorner/tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact.md`
(P0, H). Read the decision first: PR 8059 (merged) and the
`[topology.tiers]` clauses it added — tier 3's legality list ("…and so
is a **tied vertex**, where two faces' corners leave it along one ray or
one face's two edges do, each kept as a fact of its edge or vertex") and
the question's list of what it reads from the verdict. Read the PR's
comments: Ev's questions and the answers fix what "tier 3 owns it"
means.

**What to build.** In `crates/topo/src/validate.rs`, where
`pinch_corner_errors` (doc near :9297) today names "two sides leaving
along one tangent, and a cusp corner whose own two sides do" as residue
it cannot order:

- Detect every first-order tie at a vertex: one face's two edges leaving
  it along one ray (a horn), and two faces' corners sharing a ray (a
  plane tangent to a hole's rim at a vertex they share alone).
- Decide it from the departures' jets at second order, as tier 3 decides
  an `EdgeClass::End` from the edge's. A tie that is jet-determinate is
  legal and kept as a fact of the vertex in the verdict, the vertex
  analogue of `EdgeClass::End`, carrying what the embedding question
  will read (the shared ray, the two sides, κ_rel's enclosure). One that
  is not refuses at tier 3, typed, naming the vertex, with the recourse
  the relative curvature's reciprocal ([tolerance.epsilon]).
- Read the second-order sign through an existing home
  (`geom_brep::tied_germ_turn`, `link::second_order::cusp`,
  `splitting::neighborhood::chord`); do not mint another
  (`work/embedcorner/a-germs-second-order-sign-is-spelled-twice.md`, P2,
  says why two exist — read it and choose).
- The verdict's reading side: the fact must be readable by the
  embedding question through the finished bundle (`[topology.tiers]`:
  "a reading of such a fact takes the bundle, never the bare body"). Do
  not wire the question to it: that is the interim row
  (`a-cell-holding-a-tied-vertex-refuses-second-order-at-once`), next.

**What must hold.**
- No body that passes tier 3 on main today is refused by it after,
  except one that holds an undecidable tie — and each such refusal is
  named in the PR body with the body and the vertex. Run the topo and
  sweep suites and the tour walk's tier-3 verdicts before and after.
- Rows: a horn (one face's two edges tangent at a vertex), a lens (two
  vertices at one contact), the plane tangent to a hole's rim at a
  vertex it shares alone, each decided legal and its fact read back;
  a tie whose curvatures agree within the band, refused typed; a vertex
  where the two leave at a small but decided angle, not a tie.
- `validate.rs` is RESTFRONT's ground: announce the seam on
  `work/restfront/log.md`, and close the third bullet of
  `work/restfront/the-corner-slice-arm-is-silent-on-cones-nurbs-faces-and-first-order-ties.md`
  (edit the row; do not close it — its other bullets stay).
- If a genuine design question surfaces (two defensible answers that
  change what tier 3 accepts), finish what is unambiguous and report it.

Sibling lanes live: `embedcorner/short-other-edge` (PR 8062, fix pass,
`injective.rs`) and `embedcorner/past-corner` (PR 8075, `injective.rs`).
This unit should not touch `injective.rs`.

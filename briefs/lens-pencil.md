# EMBEDCHART — the cylinder node's lens, parted by the pencil (implementer brief)

Unit row:
`work/embedchart/a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order.md`
(P1; read it whole, especially "Decided (Ev, PR 8077, 2026-12-03)").

- **Branch**: `embedchart/lens-pencil`.
- **Review tier: dual.** A second-order certificate where the two faces
  are tangent: exactly where a reading certifies too much.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.
Its harness pointer is stale: take the census door, departure trace and
stamps from `origin/embedchart/remeasure-main-D` (`8df5531b6`).

## What is decided (do not re-open)

Ev, PR 8077, resting on PR 8059's `[topology.tiers]` sentence: a contact
leaving along one tangent ray is read one order up, at edges and
vertices, and the lens node is such a tied vertex. "The two curvatures
decided apart" is read off what the faces share: the relative curvature
vanishes along both shared arcs and is decided strictly between them.
The ball conceded about `V` is √(band/κ) (PR 8059's √(2·band/κ_rel)).

**Mechanism: the pencil product.** On one cylinder's face, the other
cylinder's carrier equation equals μ·P₊·P₋ + R, where P₊, P₋ are the
planes of the two shared arcs (each an ellipse of the node), μ is a
constant, and R is enclosed over the face's image and decided within
the band. Each plane cuts across the face at `V`, so each factor's sign
is a first-order reading the module already makes. The second-derivative
rule waits for a witness; do not build it.

Designer notes (branch `origin/analysis/design-fork/node-lens`,
`round2-A.md`, `round2-B.md`; read both):
- `corner_of`'s both-shared case must admit the one-arc presentation.
- The cone's carrier in `Psi` is not quadratic: the pencil needs its
  quadratic form restricted to one nappe (reach cones only if a witness
  needs them; equal cylinders with meeting axes are the corpus, and
  quadric pairs tangent to one common sphere — mitres, reducers — come
  by the same reading).
- `turn_read` must hold for each arc.
- Separator 1 runs only under `two && creased`: check tier 3's classes
  on the node arcs first.
- `parts`'s doc needs one sentence on a carrier moved by ε (the
  robustness gap: turns about the shared cell are covered, a carrier
  moved by ε is not). If that sentence would change what a ratified
  clause says, report it as a design question instead.

## What landed since the fork

- **PR 8052** (node-corner): `injective::lens` names the pair and
  `departure` refuses `Uncertified { shared: Vertex(V), arm: SecondOrder }`,
  pinned by `self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_refuses`.
  Your arm replaces that refusal where the pencil decides, and keeps it
  where it does not.
- **PR 8097** (EMBEDCORNER tied-vertex, `crates/topo/src/tied_vertex.rs`):
  tier 3 decides every tied vertex and keeps it as `TiedVertex` in
  `Tier3Facts`, read as `Geometric::facts().ties(v)` (the two sides,
  the ray, `across`, κ_rel, the parting, the arm, the horn). The
  embedding question reads "a tied vertex" from the verdict. **Read the
  tie from there; do not decide it a second time.** If the lens node's
  two faces' sides are not among tier 3's decided ties (check: the PR
  says "16 two faces' sides" in the sweep), trace why before building,
  and report it if tier 3 refuses or misses them.
- **PR 8129** (`embedchart/both-shared`, in flight) reads `corner_of`'s
  both-shared case on every chart, first order only, and keeps the
  lens refusal exactly. Coordinate through the orchestrator: merge main
  when it lands, and build the one-arc admission on its home rather
  than a second one.

## Rows the unit needs

- The lens body (equal cylinders, meeting axes) in the program's five
  poses at both scalars: certified where the pencil decides, refusing
  typed `SecondOrder` where it does not, with the expected exit named.
- A mutant per soundness step (R's enclosure, each plane's sign, the
  tie read from tier 3), each run red.
- A near-lens negative: carriers moved so the node is not a tangency
  (a decided crossing) must not certify; one moved within the band must
  refuse, not certify.
- The 280 refused asks the fork counted: before and after through the
  census door; no `Crosses` or pinned refusal to `Embedded`.

## Done

The common brief's "What must hold" and "Report". Any design question
(the ε sentence, anything that reads DESIGN in a new way) is reported,
not decided.

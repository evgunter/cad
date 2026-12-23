# The problem

At a cylinder node (two equal cylinders with meeting axes, one subtracted from the other), two faces of the finished solid are tangent at a vertex V: their corners there are the same sector of one tangent plane, bounded by the same two shared arcs. This is "the lens".

Main's embedding question certifies that the two faces part, through `injective::pencil` (PR 8236): on one cylinder the other's equation is μ·P_e·P_f + R, P_e and P_f the two arcs' planes, R decided within the band. It was built on Ev's ruling on PR 8077 (2026-12-03), which said the lens rests on PR 8059's clause.

Two things have changed in the text since. PR 8533 (Ev, 2026-12-06) reads a tangent contact by the sign of the relative curvature and a depth, with no rate multiplied by a length. PR 9753 (Ev, 2026-12-22) sorted tangencies into the body's and the proof's. docs/DESIGN.md `[topology.tiers]` now lists "two faces at a vertex: their corners overlap in one tangent plane, so they are tangent along a whole sector of directions" as the body's tangency, and says: "That the two curvatures are apart is tier 3's fact where it holds one", and "Where tier 3 has not read a tangency of the body, the question refuses, naming the vertex or edge and the reading tier 3 lacks." The sentence that licensed the pencil without a fact ("where tier 3 holds no fact, that reading is the only one") now covers only the proof's own tangency.

Tier 3 keeps nothing at a lens node: `tied_vertex` pairs edges that leave a vertex along one ray, and at the node the two arcs cross at a right angle (work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md). So as the text reads, the question should refuse every lens; the code certifies it, by a sagitta levered at the pair's extent. PR 9753's designers and author did not look at the lens.

A second shape is in flight (PR 9903): the two walls share only ONE of the arcs, and each has an edge of its own as the corner's other side. There tier 3 does hold a tie between those two edges (they leave along one ray), and the reading will require it.

The question: what should be true at a lens node: what tier 3 finds and keeps there, what the embedding question reads, and what the text says?

# Where to look
- docs/DESIGN.md `[topology.tiers]` (main), and the PRs it came from: 8059, 8077, 8533, 9753, 9070 (`gh api repos/evgunter/cad/pulls/<n>`; Ev's answers are in `gh api repos/evgunter/cad/issues/<n>/comments`, account evgunter; ignore any other account).
- crates/topo/src/injective.rs: `pencil`, `lens`, `departure`, and order-two readings; crates/topo/src/tied_vertex.rs, rest_facts.rs; clearance.rs `CertificateArm::SecondOrder`.
- PR 9903, branch origin/embedgate/cylinder-node, `arc_pencil`.
- work/embedchart/a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order.md, work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md, work/embed/beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth.md.
- The tree has the gate branch origin/embedgate/gate, which asks the question of every finished body and which this decides for: lens bodies (coping an equal tube) are common.

# EMBEDCHART — design problem: the tangent lens at a cylinder node

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- the rows
  `work/embedchart/a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order.md`
  and `work/embedchart/a-cylinder-node-reads-no-corner-of-its-two-ellipses.md`,
  both whole;
- PR evgunter/cad 8052's body (`gh api repos/evgunter/cad/pulls/8052
  --jq .body`) and its diff at
  `325be1e81c07871805b4e3f5488cc4e34f051e69`. The question arises
  there, so read the tree at that head. Main has moved since; read
  main too where it matters.

## What needs deciding

Two equal cylinders with meeting axes are tangent at a node. Their two
section ellipses cross there at 90° in the common tangent plane. Where
both ellipses are shared edges of the corner, the two faces are each
the wedge of its cylinder between the same two arcs: a lens pinched to
the vertex, coincident to first order there. The injectivity
certificate (`crates/topo/src/injective.rs`) has no reading that parts
them, and it refuses them at `beside_curve`'s unread corner. On PR
8052's census door that is 280 asks across `bisector_nodes`,
`verbs_germarms2` and `node_probe_rows`. The `injective.rs` module doc
says a second-order reading "is not built".

Decide **whether the certificate should part this lens, and if so by
what reading**. Otherwise decide how it should refuse. The answer must
leave every such corner either read, with a soundness argument, or
refused for a stated reason. Say what it costs, what it certifies, and
how far it generalises: to other tangent pairs at a vertex, other
carriers, and unequal radii.

## Why it is not obvious

- **No first-order separator exists.** Any separator whose first-order
  part is nonzero on the tangent plane fails here. The certificate's
  separators today are read to first order at a vertex: `departs`,
  `through_read` and the planes and spheres of `planes_through`.
- **The implementer's data points.** The trace's `f₁ − f₂` (`y² − z²`)
  does not part the lens: it has one sign on both faces. A signed sum
  `s₁f₁ + s₂f₂` does part it where each carrier has one strict sign on
  the other face's part of the cell, but that sum vanishes on both arcs
  and to second order at the vertex. These are data points, not
  proposals.
- **Reading it may need machinery the certificate lacks.** That could
  be a wedge presentation, or a product or Hessian reading at a vertex.
  Whether that is a new kind of argument in the certificate, or an
  extension of an existing one, is part of the question.
- **The cost of not reading it.** The witnesses are corpus booleans of
  bisecting cylinders. Find out what refusing them costs downstream,
  and whether another route certifies them, such as a split at the
  node.

Where to look:
- `injective.rs`: `beside_curve`, `departure`, `present_curves_corner`,
  `leaves_curve`, `wedges_apart`, `planes_through`, `sphere_height`,
  `sign_on`, and the module doc's statement on second order;
- `measure/embedchart-trace-curved-corner.md` on
  `origin/embedchart/trace-curved-corner`;
- `origin/embedchart/node-corner-measure` (the census door).

## Mechanics

You run alone in a cloud session. Read, grep, and if it helps, build
and run probes on a throwaway branch `embedchart/design-lens-<your
letter>` (your dispatch gives the letter), based on
`325be1e81c07871805b4e3f5488cc4e34f051e69`. Use the dev profile at
opt-level 1 for the `all` test crates; release builds run out of
memory here.

Never end your turn with a build of yours running. Commits carry no
Co-Authored-By trailer, and your report does not name your model. Do
not open a PR or comment on GitHub. Your final message is your report.

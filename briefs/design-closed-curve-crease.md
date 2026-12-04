# EMBEDCORNER design question: what reads a tied vertex whose two faces meet at a crease on one side of a plane

You are one of two designers.
- Read `docs/prompts/designer.md` in full first. It is binding.
- Your deliverable is a recommendation with its argument, in the shape that file gives, including
  its `For Ev` and `For the orchestrator` sections.
- The options are yours to find.
- **Do not read PR 8191's body, or the "fork" section of its unit row, until your recommendation is
  formed.** They carry the lane's candidate answers. The facts you need are restated below.

## The problem

The kernel's embedding question (`crates/topo/src/injective.rs`) certifies that a B-rep's faces
meet only where the topology says they do. It works cell by cell over each pair of faces' charts,
presenting each face in the cell and then reading the pair by a local certificate, E7 in
ERROR-DESIGN:
- first-order separators;
- 8142's second-order arm, at a tied vertex and at a wedge-0 edge;
- 8188's lens reading.

A pair no certificate reads splits, and refuses at the depth floor.

**The body.** A plane touches a bore's rim, and the bore tube is split by that plane. On the half
away from the cap (`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
and `…_at_its_seam_…`):
- The touch point P is a vertex, and on these bodies it is two vertex keys at one point (5v3, 6v3).
- The bore wall's section ellipse is one closed edge (16v1, 6v3→6v3) through P.
- The wall's seam line 1v1 ends at P. It is a seam: it is used twice on the wall, so it is no
  boundary, and the chart drops it from the walls.
- The cap's segment touches the wall at P alone. The cap's two line edges at P are collinear through
  P.

**The pair that refuses** is the wall (1v9) and the cap (4v1), near P alone. It refuses
`Uncertified { Vertex(6v3), Departure }` after about 260 discharges:
- seam row: 2 asks at 6v3 and 2 at 2v1;
- off-seam row: 4 and 4.

**What the trace shows** (EMBEDCORNER lane, measure branch
`origin/embedcorner/closed-curve-vertex-alone-measure` at `4242a6e9`; logs under
`measure/closed-curve-vertex-alone/`):
- **The wall's presentation.** The wall is presented `Local` in those cells, with local edges
  [1v1 seam, 16v1 closed]. `sharing` refuses an unshared curve beside a shared vertex. The cells sit
  at the wall window's corners (0,1) and (2π,1), and never straddle the seam.
- **The cap's presentation.** The cap is presented `Point(6v3)`, or a `Pair` of points.
- **The ties at 6v3.** Tier 3 keeps two ties there:
  - [16v1, 11v5], ray +z;
  - [13v5, 16v1], ray −z.
  Their parting is (0.980, 0.199, 0). Both tied edges lie in the cut plane.
- **The crease.** At P the wall's half-plane runs down the cylinder, and the cap's runs out along
  y=1. That is a 90° crease hinged on the ray.
- **Both faces are on the SAME side of the cut plane**, the half's own cut face. The tie reading
  gives side Negative for both, with sines 0.980 and 0.199, slopes 0, bend −2.04 against 0, and
  sagitta Positive. 8142's `tied_parted` requires the two sides to be opposite, and that step fails.
- **No plane through P with the faces opposite.** Every plane through P that parts the two
  half-planes holds the ray. The cap's side lies on that plane, and the wall meets it at P only, at
  second order (−κs²).
- **Neither existing arm reads the pair.** That holds after presentation too, even where the wall is
  presented through its join as a curve past V (a reading the lane built on the measure branch and
  then reverted).

**What needs deciding:** what, if anything, should certify this pair, and how.
- It is a valid embedded body, by construction.
- Its certificate must not certify a self-intersecting body that looks the same locally.
- It must fit E7's local certificates and pitfalls:
  - the five spike pitfalls in `briefs/second-order-arm.md` on `origin/embedcorner/briefs`;
  - the 2026-12-04 class entries in `work/embedcorner/log.md`.
- Different answers certify different sets of bodies, and that difference is why this is a
  question.

**Also ask** whether the question is posed at the right level:
- whether the presentation (`sharing`, the seam's drop) is where it goes wrong;
- whether 8142's `tied_parted` "opposite sides" premise is too narrow;
- whether this belongs to a reading not yet named.

**Where to look:**
- `injective.rs`: `departure`, `first_order`, `tied_apart`, `tied_side`, `tied_parted`,
  `second_order_edge`, `curves_off`, `present_chart`, `sharing`, `corner_of`, `present_curved`,
  `through_of`, and `lens_reading` (PR 8188's branch `embedcorner/lens-second-order`).
- `crates/topo/src/tied_vertex.rs`, and `rest_facts.rs`'s `TiedVertex`.
- `docs/DESIGN.md`: the `[topology.tiers]` tied-vertex and second-order sentences.
- ERROR-DESIGN E7.
- PR 8142's reviews: `review/second-order-arm*.md` on `origin/embedcorner/review-second-order-arm-*`.

**Mechanics:**
- Use your own session. You may build probes on `embedcorner/design-closed-curve-crease-<a|b>`;
  never merge that branch.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached, and poll it in the foreground.
- Commit your report as `design/closed-curve-crease.md` on your branch and push.
- Do not name your model.

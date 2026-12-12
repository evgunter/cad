# EMBEDCORNER: design problem — plane faces at a vertex where a line and an arc leave tangent

This brief is for designer lanes. Read `docs/prompts/designer.md` in full before you start. It governs how you work and what your report contains.

## The problem

`crates/topo/src/injective.rs` decides, for a pair of cells of two faces of one finished body, that the faces are apart there. It does this by presenting each face's part of the cell and finding a separator that takes opposite strict signs on the two. See its module docs, `docs/DESIGN.md`'s `[topology.*]` clauses, and the crate README under `crates/topo/`.

EMBEDWALK traced the residue of valid bodies the gate refuses. Three P1 rows on EMBEDCORNER's slate come out of that trace. All three are at one kind of vertex: a plane face's boundary where a line edge and an arc leave a vertex tangent to each other. A fillet's line–arc junction is the typical case. A sweep of a box along it builds both a straight corner there and a horn (a sliver face between a line and an arc leaving along one ray).

Each row is the same vertex seen at a different stage of the walk:

1. `work/embedcorner/a-plane-cell-holding-a-line-arc-vertex-is-read-whole-on-the-distance-path.md` (M). On the distance path the plane cell holding the vertex has no part, so it is read whole. The pair halves to the depth floor and refuses `Budget(Depth)`. EMBEDWALK's P1 `work/embedwalk/the-inflection-ruling-box-refuses-budget-on-26-asks-untraced.md` is parked on this row.
2. `work/embedcorner/a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path.md` (M, `design: true`). On the departure path no reading presents such a cell. The row measures three forms: a horn whose line is shared, a horn's tip at a vertex shared alone, and a straight corner at a vertex shared alone. The walk refuses `Uncertified { Departure }`.
3. `work/embedcorner/an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator.md` (H, `design: true`). Here both faces are presented. The arc leaves the vertex into the partner plane's corner along its carrier, and no first-order separator parts the pair. They part only at second order.

Witnesses are in each row. The main ones are the `sweep` tests `a_box_along_a_fillets_line_arc_junction::{a_box_along_the_junction_at_rest, a_box_along_the_junction_turned, a_box_along_an_inflection_ruling}`, plus `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound`. EMBEDWALK measured them with the gate's ask logged and passed on a probe branch. The rows give the instrument and the probe runs.

**What needs deciding:**
- how the embedding question should read and part plane faces at such a vertex, on both paths;
- whether these three rows are one missing concept or several;
- which parts of the answer are implementation the orchestrator can dispatch, and which change or extend ratified text and are therefore Ev's.

The rows' "What a fix needs" sections are their filers' notes, not settled options.

## History that bears on it

- PR 8142 dropped a plane horn reader, measuring that "on a plane the same cells are read by the first-order readings once the strut below the horn is read at second order". See `work/*/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`. These bodies are not read that way.
- `work/*/a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair.md`: row 3 is its second bullet, now reached by a measured body.
- `work/*/the-fillet-junction-boxes-refuse-departure-at-the-shared-edge-once-parted-beside-it.md` and `work/*/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`.
- DESIGN `[topology.tiers]` item 3 (Ev's ruling on PR 8208): two edges leaving a vertex along one carrier are a coincidence, not a tie, and a tie is legal only where it is jet-determinate. Tier 3 is `crates/topo/src/tied_vertex.rs`. PR 8844 (open) moves tier 3's hand-off of a coincidence to the at-rest gate. Read its body for what it changes.
- Second-order readings already in the tree: `geom_brep::enters_material_order2`, and `injective.rs`'s second-order arm and `tied_apart`.

## Where to look

- The three rows and their witnesses, with the probe runs they cite.
- `injective.rs`: `present_plane`, `present_corner`, `curved_walls`, `plane_part_corners`, `first_order` and its exits, `pieces_parted`, `planes_through`, `graphs_part`, `notch_apart`, `tied_apart`, and `Unpresented`.
- `crates/topo/src/clearance.rs`: `parted_on_faces`, and the distance path.

## Mechanics

- You run in your own cloud session, read-only: no branch, no PR, no push.
- You may build and run tests to check a premise. Run builds in the foreground, and launch any job longer than 600 s `setsid`-detached, then poll it.
- Your report is your final message: at most 150 lines, with the two sections `designer.md` specifies.
- Do not name your model.

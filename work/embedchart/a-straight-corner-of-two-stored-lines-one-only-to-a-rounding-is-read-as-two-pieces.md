---
id: a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces
kind: issue
title: A straight corner whose two line edges are one line only to a rounding (a turned pose) is read as a corner's two pieces, and a flush pair across it refuses Departure
status: closed
opened: 2026-12-14
closed: 2026-12-16
priority: P1
cost: M
pr: 9461
branch: embedchart/keel-e
---

## Finding

Found by `embedchart/collinear-chain` (the straight corner, `present_plane`'s `straight` in `crates/topo/src/injective.rs`) on a merge with `embedgate/gate`.

- **Witness**: `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`, pose "turned about z", `y ∪ x`. With `cusp` probed off (`TMP_NOCUSP`, EMBEDGATE's part) it refuses `Uncertified { a: 13v1, b: 20v1, shared: Edge(<piece 2147486081v1>), arm: Departure }`. Every other pose builds.
- **Why.** Face `13v1` holds edge `19v3` and the piece, on one line through vertex `9v1`, a straight corner with one edge shared. In the poses that build, the two carriers are one stored line as values (`one_stored_line`: directions one value, the run between origins along them to the point zero), so the corner is one side run past the shared piece (`Zero::Past`). Turned about z, the two lifts' directions are brackets (direction ≈ (−0.605, 0.796, 0)), so they are not one line as a value. The corner then stays a corner's two pieces, and the piece across `19v3` has its vertex for its zero and no rate along `19v3` (the original cause of `a-chain-of-collinear-shared-line-edges-has-no-departure-separator-…`).
- **A translation alone loses it too**, with no turn: review A (PR 9317) measured the straight sector moved to the non-dyadic offset `(0.1, 0.3, −0.7)` read as a Pair. The two rims' stored origins then differ by a rounding off their line, so `one_stored_line`'s cross product is not the point zero. The offset is pinned by the presentation rows `two_straight_faces_overlapping_across_both_rims_are_never_parted_in_any_pose` and `a_partner_overlapping_a_straight_face_across_one_rim_is_never_parted` (`one_line_as_values`). A dyadic offset `(0.5, 0.25, −0.75)` and a far one `(1024, −3, 7)` keep it.
- **Two more witnesses, behind EMBEDGATE's `cusp` fix** (PR 9341 head `8ea9f752e8` merged with PR 9317, `embedchart/collinear-chain-measure-cusp`, 2026-12-15): `union_flush_onto_edge_contact::a_pinch_line_in_a_face_flush_with_both_bricks_builds_in_every_op` (7v5/18v1) and `…::every_tied_strut_witness_holds_with_its_vertex_pairs_reversed` (3v1/20v1) refuse `Departure` at whole edge `34v1`.
  - Their faces' straight corner at `8v1` joins edge `26v1` (`25v1`) to `34v1`. Both are along `+z` through the one origin `(0, 0, 0.5)`, but the first's stored direction carries a turn's rounding, `(3.06e-17, 0, 1 ± 1e-16)`, against the second's exact `(0, 0, 1)`.
  - So they are one line only to a rounding, not as values, and the corner stays two pieces. This is the same class as the keel's turned pose.
- **Fail-closed, by design.** Straightness is decided from the stored lines and never by an angle (`a_corner_a_rounding_off_straight_is_two_pieces`). Two carriers that are one line only to a rounding may form a reflex corner a rounding past straight, and the half-plane would then miss a sliver of the face.
- **What would certify it**: a reading of a corner straight to the band, a half-plane with a conceded strip. That changes what is certified, so it is a design question (EMBEDCORNER's presentation, `present_plane`), not a local fix.



## Landed in part (2026-12-15, lane `embedchart/straight-rounding`, PR 9408)

Designer 1 (`embedchart/design-straight-rounding-1`, `notes/design-straight-rounding-1.md`) found the premise misplaced: the corner's two pieces already cover its sector, convex, straight to a rounding or reflex. What was missing was a separator for one piece pair, and the fix needs no reading of straight to the band (S1, rejected: it concedes a strip beside an unshared edge). Designer 2 converged on it.

- **The rule** (`first_order`, `parted_at_its_vertex` in `crates/topo/src/injective.rs`) is general. Beside a shared edge, a piece whose zero is a shared vertex `V` alone (`Zero::Point`) is parted from every piece of the partner re-presented against `{V}`, by a plane through `V`. This holds at any corner the presentation reads as two pieces, at any angle, not only near straight. Every other piece is parted against the partner's own presentation (`pieces_parted`). `notch_apart` and the one-shared-vertex arm are callers of the same function.
- **Membership at `V`.** The plane through `V` reads a zero at `V` as `ψ = 0` by membership, which holds only where the face's corner at `V` is `V`'s stored point. Review A of PR 9408 found 3 sweep bodies certified `Embedded` whose faces really meet about 1e-9 off the shared edge: `V` lies ε off the cube face's plane. So the rule tags a piece only where `V` is decided on both faces' carriers (`on_both_carriers`), and otherwise the pair refuses. The same reading in the one-shared-vertex arm and `notch_apart`, as on main before this, is filed on EMBEDSMOOTH's slate: `work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md`.
- **The straight arm stays** (`present_plane`'s `straight`, from PR 9317). With the decision on `V`, retiring it would lose PR 9317's own witnesses: `three_prisms_flush…`, `four_prisms…` and `a_third_prism…` in `three_solids_on_one_line`, and `union_pinch_member_order::solids_touching…`. Their computed vertices lie a rounding off a face's carrier, which the decision refuses, while the arm reads them by their stored lines.
- **Witnesses** (gate merge): the two union-flush witnesses build. **The keel's turned pose still refuses** (`7v5/19v1 @2147486081v1`, `Departure`): its shared vertex is a rounding off a face's carrier, so the decision on `V` refuses the rule there. Without the decision it builds.
- **Census at the door** against main: see PR 9408's body. On its first head the rule moved 13 sweep `near_tangent_pierce_poses` bodies from `Refused` to `Embedded`. None of them was this row's class: their corners at `V` are 270°, 151.875° and 118.125°. Three of them were false. With the decision on `V`, all 13 are `Refused` again, as on main. `near_tangent_pierce_poses::the_door_refuses_the_bodies_whose_faces_meet_off_the_shared_edge` pins the 3, with two apart bodies `Embedded`.
- **The sibling**, a both-shared chain one line only to a rounding, is filed on EMBEDSMOOTH's slate: `work/embedsmooth/a-both-shared-straight-chain-one-line-only-to-a-rounding-falls-to-the-two-line-cross-product.md`.

## What is left (open)

The keel `a_fate_corner_inside_an_edge_of_its_faces_division_builds`, turned about z. Certifying it would take reading `V` on a face's carrier within a rounding (`few_ulps`) instead of by its interval value. That is a new ε concession on what a plane through `V` reads as zero, so it is Ev's call, not ours (review A of PR 9408). It wants an `[ev]` PR on the module's concessions list, weighed first by the designers.

Review B's measurement of the residue (PR 9408 at `2f94fa1358`):

- Face 7v5's plane implicit at `V = 9v1`, stored point `(0.49349059568103604, 1.0032283050105675, 1.0)`, reads `[8.838305626802161e-17, 8.838305626802169e-17]`: about 0.4 ulp at `|p| ≈ 1`.
- It is the only off-carrier reading of 7 in the test (224 calls).
- The false certificates the decision stops sit about `1e-9` off, 7 orders of magnitude above it.
- The open question is the scale: `few_ulps` of `|V|` or of 1 (`work/embed/few-ulps-is-taken-at-several-scales-across-injectives-readings.md`).
- PR 9408's width bound on the decision already takes `few_ulps` of `V`'s coordinate scale (`on_both_carriers`). A membership concession would be the same scale question, read on the value rather than on the width.

## Closed (2026-12-16, lane `embedchart/keel-e`)

Ev ratified the reading on PR 9439: order zero is among the lower orders, so a shared vertex is on a separator through it where its offset is decided within ε (DESIGN, "A side, and the order it is read at"). Both designers converged on it (E: `notes/design-keel-1.md`, `notes/design-keel-2.md` on their branches).

- **The reading** (`sign_on`'s `Zero::Point` arm, `crates/topo/src/injective.rs`). Under a plane or a sphere listing the vertex, a corner is read zero by `ψ`'s value at the corner as presented, over `|∇ψ|`, decided within ε (`is_zero`). It is not read by membership, and not by V's stored point. Every caller reads it alike: `first_order`'s vertex rule, the one-shared-vertex arm and `notch_apart` (all through `parted_at_its_vertex`), and a plane through a shared edge listing its ends. `on_both_carriers` and its `few_ulps` width bound are retired. The module's conic-end concession now reads by value too; only the graph separator, which has no closed form, still reads its listed vertex by membership.
- **The keel's turned pose builds** on the gate merge (PR 9408's `straight-rounding-measure2-gate` tree with E applied): `a_fate_corner_inside_an_edge_of_its_faces_division_builds` passes in every pose. It failed before, with `7v5/19v1 @2147486081v1`, `Departure`. Both union-flush witnesses still build.
- **The three sweep bodies certify**, as the clause concedes: `near_tangent_pierce_poses::the_door_certifies_the_bodies_whose_vertex_lies_within_eps_off_a_face`. The same poses past ε (`d = ±1.5e-9`, `±3e-9`) do not build: the Boolean refuses them typed (`Coincidence(VertexOnFace, _)`), so no body whose vertex lies past ε reaches the door.
- **Rows**: `a_corner_at_a_shared_vertex_is_read_on_the_plane_through_it_within_the_band` (the stored vertex moved in-plane, `0.4` ulp, `ε/2`, `2ε`, `3ε`, and off the faces' plane by `3ε`); `a_corner_point_is_read_zero_by_its_distance_off_a_plane_listing_its_vertex` (the plane's normal `10⁻³`, `1` and `10³` long); and the sliver negative at `ε/2` and `2ε`.
- **Census at the door**: the PR body has the measurements, before and after.


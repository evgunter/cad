---
id: the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line
kind: issue
title: The injectivity question refuses face pairs at a piece of a cut or span-tied line edge where they meet flush (Uncertified, SecondOrder or Departure)
status: open
opened: 2026-12-08
priority: P1
cost: H
---


## Finding

With the edge-span tie (`embedgate/edge-span-ties`), the gate reads every edge-span record of the census as a tie. 15 tests that refused `SelfContactUnread { EdgeSpan }` now reach the question, and it refuses them typed, `EmbeddingUncertified { Uncertified { shared: Edge(<piece>), arm } }`, always at a **piece key** (`clearance::piece_key`, slot past 2³¹):
- 12 in the second-order arm, the wedge-0/2π edge reading (`injective::departure`, `second_order_edge`);
- 3 in the departure arm.

They fail closed; nothing reads Ok unread. But they are valid bodies, prisms touching or flush along one line:
- `three_solids_on_one_line`: `three_prisms_flush_along_one_line…`, `four_prisms_touching_along_one_line…`, `the_line_less_the_moved_bridge…`, `a_prism_moved_off_the_line…`, `a_third_prism_crossing_the_wedges…`, `an_edge_crossing_both_wedges…`, `the_recourse_of_a_prism_crossing_a_face…`;
- `union_pinch_member_order` ×7;
- `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`.

The row's two candidate causes, a presentation across a 180° cut and PR 8650's "a tangent tie refuses at first order", are both ruled out by a dump of the failing pairs (below). The cause is a third: **the departure arm has no separator for two coplanar faces meeting across a span tie, where the shared line is cut at a 180° vertex**, and its cusp test misreads such a pair as a wedge-0/2π edge.

### What the question sees

Both witnesses were dumped at the refusing pair, at every cell the pair is split into, with `present`'s outcome and each `Local` return's line.

**Departure**: `three_prisms_flush_along_one_line_build_undeclared_in_every_member_order`, step 3, the pair `3v1`/`15v1` at piece `2147484352v1`.
- **Geometry.** The two faces are planes with the same normal (−0.866, 0.5, 0), on opposite sides of the contact line: a flush continuation.
- **Rims.** Each face holds two collinear pieces of the line, `2147484352v1` (36v1–12v1) and `2147485761v1` (12v1–4v1), so both meet at the 180° cut vertex `12v1`. The pieces are owned by different edges, `33v1` on `3v1` and `36v1` on `15v1`. Their interior names match on both faces (B's step), and their uses are opposed (`plus` false on `3v1`, true on `15v1`).
- **Class.** `class_of` is `None` for the piece, a span tie (`injective.rs:15079`), and not `End`. So the 8650 rule, which sends an `End` to the second-order arm, does not fire.
- **Presentations.** Both faces are presented in every deep cell: `Ok`, one or two pieces, down to the cell floor (width 7.9e-4). The split never stops at a presentation, which rules out candidate 1.
- **Where it fails.** Every refused cell holds `12v1` (or the cut `4v1`) on one face or both:
  - **Both pieces shared** (near `[(3,3),(4,4)]`, vertex `12v1`). `planes_through` takes the two-line-edges arm and builds `n = d × e` (`injective.rs:16192`). The two edges are collinear, so `n` is zero, and ψ ≡ 0 parts nothing.
  - **One piece shared** (near `[(3,3)]`), with the face's cell holding both pieces. The face is presented as its straight corner's two pieces (`present_plane`'s `pieces`, `injective.rs:6592`, `6910`). The piece across the unshared collinear edge has zero `Point(12v1)` (`vertex_shared`, `injective.rs:6612`). The bisector plane through the shared line (`about`, `injective.rs:16186`; `bisector`, `injective.rs:1449`) does part the two faces: their headings are opposed, so it is the plane square to both through the line. But it also vanishes along the collinear unshared edge, which that piece's zero does not name and `On` does not list, so `read_apart` cannot sign the piece strictly.
  - **The one-shared-vertex arm** (`injective.rs:14790`) fails the same way: its plane through `12v1` holds the whole line.
- **Result.** The pair splits at `12v1` to the cell floor and refuses as `Departure`.

**SecondOrder**: `four_prisms_touching_along_one_line_build_one_body_in_every_member_order`, step 4, the pair `8v1`/`26v3` at piece `2147483904v1`.
- **Geometry.** The prisms are over 0–50°, 90–140°, 180–230° and 270–320°. Face `8v1` (normal (0, 1, 0)) and its partner are coplanar on opposite sides of the line with opposed normals: the checkerboard touch.
- **Class.** It is again `None` across the span tie.
- **Where it fails.** At single-edge cells, `first_order` reaches the cusp reading, "where tier 3 read no class" (`injective.rs:14827`). `cusp` (`injective.rs:16748`) tests only that the two shared normals are opposed (`injective.rs:16761`). It does not test that the faces leave the edge on one side, so it reads this flat pair as a wedge-0/2π edge. `Outcome::Cusp` then splits to `CUSP_DEPTH` (10) and refuses as `SecondOrder` (`clearance.rs:2582`).
- **What a fixed cusp test would hit.** The pair also holds three collinear shared pieces at the cuts `4v1`/`20v1`. There `planes_through` matches no arm (`injective.rs:16198`), so with `cusp` fixed it would refuse as the Departure witness does.

On a manifold edge, opposed normals do mean a wedge of 0 or 2π. Across a tie between two edges, the faces can leave in opposite directions, so `cusp`'s premise does not hold.

### The EdgeFace Departure refusals at shared vertices are a different class

PR 8781's `a_prism_whose_face_holds_the_line_builds_in_every_member_order` (member order [2, 0, 3, 1], step 2, the pair `10v3`/`14v1` at `Vertex(10v1)`) was dumped on `embedgate/edge-face-ties` 8fcf841e1.
- It fails in the **presentations**:
  - `10v3` is `Structural` at `10v1`: four line edges end there, and `sectors` reads no two visits (`injective.rs:6880`).
  - `14v1` is `Local`: the slit piece `2147484288v1` (uses ±) ends at `10v1`, where the face's own edges `27v1` and `28v1` run straight through.
- No piece-key separator is involved. It is filed as `the-question-refuses-a-pair-at-a-slits-end-where-its-face-rim-runs-straight-through`. Only one of the four was dumped.

## Next

The fix is the departure arm's (`injective.rs`), in three parts. Each part is stated as what must read, and none is tried here:

1. **A chain of collinear shared line edges is one line.** In `planes_through`, where every shared rim is a line edge on one line (two pieces meeting at a 180° cut, or more), build the `about` plane through that one line. Its `On` lists every rim of the chain and their ends. That replaces `d × e` at a straight cut and the `_ => None` for three or more.
2. **A straight corner of collinear line edges presents as one side.** In `present_plane`, two line edges meeting at a vertex on one line are no corner. Read them as one `along` over the chain, its zero `Side` over every shared edge of the chain. Otherwise the separator of part 1 vanishes along an edge that a piece's zero does not name.
3. **`cusp` fires only on a wedge.** Require the two faces to leave the shared edge on one side: their headings across it agree, and the normals are opposed. Equivalently, it does not fire across a tie whose faces own different edges (`class_of`'s "no edge in common"). This part alone turns the SecondOrder refusals into Departure ones, and parts 1–2 certify them.

Parts 1 and 2 are EMBEDCHART's engine. Part 3 rests on this program's tie reading, since `class_of` is `None` across a span tie by PR 8650, but its site is the same arm.

### Spec: part 3, `cusp` across a tie

Parts 1 and 2 went to EMBEDCHART. Part 3 is this program's, on `embedgate/cusp-across-a-tie`.

**What.** `first_order`'s cusp branch (`injective.rs:18009`) reads `cusp` (`injective.rs:20098`) only where the pair's shared edge is one edge of both faces, meaning both faces own a common edge under its name.
- Factor `class_of`'s owned-edge intersection (`injective.rs:18309`) into one helper, `common_edge(x, y, edge) -> Option<EdgeKey>`. `class_of` reads the class of the edge it returns, and the cusp branch requires it to be `Some`.
- Across a tie whose faces own different edges, `cusp` does not fire: a span, a whole-edge class of two edges, or a slit once PR 8781 lands. There the pair goes on to the notch and seam readings and then splits `Departure`, like any pair nothing parts.

**Why it is sound.**
- `cusp` certifies nothing. It only routes a pair to the second-order refusal at `CUSP_DEPTH` (`clearance.rs:2722`). Not firing can only send the pair to the separators, and each of them certifies only on strict signs.
- Across a tie, opposed normals with the faces leaving the line on one side would be two faces overlapping in area, which is a face–face contact. The gate refuses that as `FaceFace` before the question, and no separator signs it apart at any depth.
- On a manifold edge, where `cusp`'s premise holds, nothing changes: both faces own the edge.

**Why structural, not headings.** The tie is a fact the question already reads (`Facts::owns`). A headings test (the faces leave the edge on one side) would need one more decided reading in the band, and decides the same pairs.

**Pins.**
1. A checkerboard: wedges over 0°–90° and 180°–270° at one corner, joined into one solid by a block, their vertical edges tied end to end. Their faces on `y = 0` and `x = 0` are coplanar across the line with opposed normals.
   - Today it is expected to refuse `Uncertified { arm: SecondOrder }`; check that first.
   - After the fix it is expected to be embedded, since no cut is in reach and the bisector plane parts them.
   - The mutant that drops the guard turns it red.
2. `three_solids_on_one_line::four_prisms_touching_along_one_line…` (the SecondOrder witness above): its refusal moves from `SecondOrder` to `Departure` at the cut, and it builds when parts 1–2 land.

**Census.** The 12 SecondOrder piece-key refusals should each move to `Departure` (the cut separators, parts 1–2) or build where no cut is in reach. No test should move from built to refused, and `CUSP_DEPTH` refusals on manifold edges should not change.

The pin for each part is one witness above, refused today and built after. The census check is the 15 piece-key refusals, which should all build. The 12 SecondOrder ones are expected to be the cusp, and the 3 Departure ones the cut separator. That split is inferred from one dump of each.

## What main reads now (2026-12-16, the main merge, PR 9444)

The departure arm on main parts a straight cut: one face holding two collinear pieces of the line against a partner holding one. Either of two readings does it:
- `injective::one_stored_line`, a straight corner read as one side. That is this row's part 2, EMBEDCHART PR 9317, `work/embedchart/a-chain-of-collinear-shared-line-edges-has-no-departure-separator-and-its-straight-corner-presents-as-two-pieces.md`.
- `parted_at_its_vertex`, the cut's vertex read where the two pieces part. That is EMBEDCHART PR 9408, `embedchart/straight-rounding`.

`record_ties::a_cusp_is_read_only_on_an_edge_both_faces_hold`'s checkerboard is the one witness checked:
- It builds, and a fresh finish of it with its records, which carries nothing, is Ok. Its at-rest ask was traced: 17 faces, every pair, `Embedded`.
- Without its records it refuses `UnrecordedContact`, before the question.
- With both readings disabled it refuses `Departure` at a piece of the cut edge again, as the pin used to assert. With either one present it builds.

Part 1's reading (`injective::chained`, the chain's one plane in `planes_through`) is not reached by this witness.

The row's census on 9444, with the slow set (`--ignore-default-filter`) against the gate at `1d77c0819f`, in CI's closure config:
- **Green: 10 of the 15.**
  - `union_pinch_member_order` ×7.
  - `three_solids_on_one_line`'s `three_prisms_flush_along_one_line…`, `four_prisms_touching_along_one_line…` and `a_third_prism_crossing_the_wedges…`.
- **Still red: 5.**
  - `three_solids_on_one_line`'s `the_line_less_the_moved_bridge…`, `a_prism_moved_off_the_line…`, `an_edge_crossing_both_wedges…` and `the_recourse_of_a_prism_crossing_a_face…`.
  - `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`.
  - Their refusals have not been dumped again, so whether each is still this row's piece-key refusal is open.

The row stays open on those five.

## The four of `three_solids_on_one_line`, dumped (2026-12-23)

None is this row's refusal any more, on `embedgate/merge-main` `eb80d42a8`:
- `the_line_less_the_moved_bridge…`, `an_edge_crossing_both_wedges…`: `the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex`, "Two edges tied on one face".
- `the_recourse_of_a_prism_crossing_a_face…`: `the-lift-lists-no-walk-of-a-ringed-or-tie-cut-face-so-a-plane-vertex-passed-twice-refuses`. Past it, "the prism topped at 1.6, ∪ 1" refuses `SelfContactUnread { EdgeFace }` (edge `40v7` on face `15v1`), a tie reading and not the question. It leaves `census/ties.rs` where more than two ends are named: `19v1` (z = 1.0) and `26v5` (1.7), the edge's own ends, and `14v1` (1.6), a vertex of the face's rim resting inside the edge.
- `a_prism_moved_off_the_line…` at `100ε`: `5v1`/`12v1` at `22v1`, an edge `8.8e-8` long between a convex and a reflex corner, `a-plane-cell-at-a-notchs-end-holding-a-convex-corner-and-its-short-edges-reflex-far-corner-is-read-by-no-presentation`. At depth 60 that pair passes, and `5v1`/`6v3` refuses at `16v1`, which they share alone: their unshared edges `22v1` and `10v3` leave it 10° apart and end about `1.5e-8` apart (`two-plane-faces-whose-unshared-edges-leave-a-vertex-ten-degrees-apart-for-100-eps-are-parted-by-no-plane`).

`a_fate_corner_inside_an_edge_of_its_faces_division_builds` was not dumped here.

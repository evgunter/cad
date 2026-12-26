# Where an answer turns on something the kernel picked

Audit of evgunter/cad at `122462aba6b` (2026-12-26), against PR 11426's `[intrinsic.picked]`.
Confidence: **run** (a program in `runs/`, output `runs/out.txt`; run5 (names) was read off the terminal and is not in it; ε 1e-9, debug build through `pncad-py`),
**row** (a tracker row records a measurement; not re-run), **read** (code read), **inferred**.
"Ordinary": E everyday, U unusual, N only within a few ε.

## 1. Breaches

### A. A sense nobody wrote (an edge's direction, a chart normal, an axis)

| # | where | case | ord. | row | conf. |
|---|---|---|---|---|---|
| A1 | `editor-core/src/eval/measure.rs` `angle`, `Carrier::Plane.normal` | washer: flat faces read 0° when revolved, 180° when extruded and bored | E | coincide/a-face-read-as-a-plane-has-no-stated-sense P2 | run |
| A2 | same, `Carrier::Line.dir` (line edges, axes) | one wedge as an intersect: two edges at 135° or 45° by member order | E | none | run |
| A3 | `editor-core/src/eval/wire/pose.rs` `K::Axis`/`K::Pivot` on an edge; read by `PoseDef::{Slide,Spin,Through}`, `Node::Split`, draft pull, `linear_pattern` steps, axis/direction mates | 2x1x1 box as an intersect: end plane slid 0.3 m along an edge cuts 0.6/1.4 m3, or misses the body, by member order | E | none (ux/an-axis-mate-between-two-rims-opens-by-their-axes P3 is the viewer's half) | run (slide+split); read (others) |
| A4 | same, `K::Axis` on a round face or circle edge | two stacked rods, one turned over: the wall's axis is +z or -z by member order; same split misses | E | none | run |
| A5 | `editor-core/src/names/interrogate.rs` `edge_frame`, `face_frame`; `pncad-py` `Evaluation.edge_frame/face_frame` | the same senses handed out raw; `tests/test_draft.py`, `tests/placing.py`, `mate/corner.rs` each flip by hand | E | none | run |

Cure: a face's sense is its outward normal; an edge has none unless a face is named with it
(`flag` and `edge_facing` already read it so: the way it runs with that face on its left).
`angle` between two lines at a shared corner reads both away from it; otherwise 0..90° unless a sense is stated.
An axis pose needs a stated sense (a face it leaves, or a point it runs towards).

### B. A stored origin or reference direction nobody wrote

| # | where | case | ord. | row | conf. |
|---|---|---|---|---|---|
| B1 | `editor-core/src/names/geompred.rs` `PlaneDistance` via `interrogate::entity_point`, faces | 2x1x1 box from two halves: faces past 0.5 m from the end are 1 or 3 by member order | E | refs/plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point P1 | run |
| B2 | same, edges (a line's t=0 point) | plain box: 2 of its 4 identical long edges are "more than 0.5 m from the end" | E | same row does not mention edges | run |
| B3 | same, round walls | stacked rods: 4 walls or 0 within 0.5 m of the bottom, by member order | E | same row | run |
| B4 | `topo/src/readback.rs` `face_pose`/`edge_pose`, public as `face_frame`/`edge_frame` (Rust, Python) | origin and u_ref handed out unlabelled | E | none | run |
| B5 | `demos/tour/src/twopeg.rs` `peg_walls` | consumer: compares frame origins | E | refs/no-selection-says-where-an-axis-stands P4 | read |
| B6 | `sweep/src/revolve/partial.rs` `section_centre` | joint centre follows the loop's cuts | U | lathe/a-partial-revolves-joint-centre-is-contingent-on-the-loops-cuts P3 | row |
| B7 | `topo/src/readback.rs` ellipse u_ref | near-circular ellipse: rounding turns it a quarter | N | germ/edge-pose-reads-a-near-circular-ellipses-u-ref-off-its-semi-axes P3 | row |
| B8 | planned | oneround/a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre P1 would move every plane's origin to its point nearest the session box's centre: off the face, and different when the part is moved. Every reader in B changes its answers | E | that row does not name these readers | read |

Cure: ask the face or edge (its least and greatest distance), or the carrier as a locus (normal and offset; axis line). Take origin and u_ref out of the public frame, or name them "chart".

### C. The vertex on a closed curve, and seams

| # | where | case | ord. | row | conf. |
|---|---|---|---|---|---|
| C1 | `vertex_position`, `PlaneDistance` on vertices, `measure::distance`, `PoseDef::Point` | drilled plate: turning the round drill a quarter about its own axis moves the rim's vertices; 0 or 4 vertices are near the hole's middle plane | E | none | run |
| C2 | counts | the hole has two half walls and two arcs per rim, from `circle` | E | none; documented on `circle` | run |
| C3 | boolean | borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order P1 | U | yes | row |
| C4 | boolean | honejoin/a-curved-coincident-wall-ships-its-seam-where-operand-a-ends P3 | U | yes | row |

Cure for C1: a conventional vertex is excluded from vertex selections and positions unless asked for as one, as PR 11426 says of a pick. C2 has none while a circle is drawn as two arcs; it is the author's own cut under a documented reading, or `circle` becomes one closed piece.

### D. Which member, tool or loop comes first (shape, count, name)

| row | band | ord. |
|---|---|---|
| topo/a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order | P2 | E |
| borders/a-union-of-two-cone-collars-and-a-post-depends-on-member-order | P1 | U |
| borders/an-edge-a-cut-joins-from-two-of-its-tools-parts-is-named-for-one-of-them | P1 | E |
| borders/which-operand-names-a-vertex-vertex-pinch-vertex-follows-the-cone-split | P2 | U |
| borders/off-a-plane-lost-regions-are-linked-by-the-cells-they-share | P1 | U |
| borders/a-flush-pairs-rim-point-is-spelled-two-ways-by-fold-order | P3 | U |
| borders/a-unions-member-edge-group-size-reads-the-fold-steps-spelling | P3 | U |
| borders/a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first | P1 | E |
| borders/section-face-and-hole-rim-are-ordinals-over-their-group (`HoleRim`) | P3 | U |
| refs/a-split-calls-a-whole-face-a-piece-in-one-facing | P1 | U |
| splice/a-shallow-edge-that-ends-on-a-faces-corner-keeps-a-record-by-member-order | P0 | N |
| borders/near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders | P2 | N |
| sectarms/a-round-spline-island-merges-or-is-skipped-by-listing-order | P2 | U |
| boxfinish/an-answer-about-two-rims-rests-on-which-face-comes-first | P2 | U |
| profile/the-fillet-pick-ranks-candidates-on-the-joints-place-along-its-leg | P2 | N |
| lathe/a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg | P3 | U |
| none: a merged face carries the first member's derivative, so a sensitivity through it follows order (`topo/src/one_record.rs`, `editor-core/src/stackup.rs`) | - | U, inferred |

Bands: confidence row, except where marked. Cure: finish on the whole body, choose records by a rule that is symmetric in the members, name as a set.

### E. Where an edge is put when two faces barely part

- topo/member-order-places-the-edge-where-a-glued-face-meets-another-shallowly P2 (in PR 11426): row. 28.6 ε.
- topo/rounding-places-a-crossing-of-two-near-parallel-planes-by-more-than-epsilon P3 (in PR 11426): row, arithmetic.
- a split whose section passes within ε of a corner: no row. Run: ledge 400 m long climbing 0.3 ε/m to a step at x = 1, crossing the plane at x = 0; the upper half begins at x = 1, area 6 m2 where 8 is exact. Shorter ledges tried refuse.
- sectarms/a-search-beside-a-zero-row-picks-its-curve-by-a-sub-eps-sign P2; pydoor/the-pole-has-two-nearest-half-turns P3 (a tie, not a shallow meeting).

Cure for order: as D. For rounding and the corner rule: none that keeps a point answer. What can be done is to say how far along the edge is known, or refuse.

### F. Which finding is told first, and where a search stopped

- embedcorner/a-depth-0-typed-refusal-ends-the-walk..., borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first, restfront/check-7-stops-body-wide...: which finding. Row.
- `editor-core/src/clearance.rs` `GeometryWitness`: a violating pair off a sample lattice, with (u, v) in the stored chart. Documented as "found, not closest". Read. No row for the chart coordinates.
- `editor-core/src/range.rs`: a proven range ends at a bisection point. Documented. Read.
- `topo/src/props.rs`: enclosure pads. Read.

Cure: these are true statements that say less, not different ones. The wording should allow them.

## 2. Refusal only

borders/a-cut-names-an-edge-its-tools-parts-join-in-some-orders-only P0; borders/a-cut-by-a-bar-between-two-supports... P1;
borders/an-intersect-with-a-notch... P1; borders/a-groove-ending-at-a-slot... P1; borders/a-wedge-of-270-degrees-with-a-side-on-a-balls-seam... P1;
borders/a-drilled-ball-less-a-wedge... P1; borders/a-rod-and-a-post... P2; bypiece/a-cut-refuses-in-one-order... P2;
splitdoor/a-fold-loses-... P1; splitdoor/a-union-of-a-list-and-an-overlapping-body... P2; splice/a-post-unioned-onto-a-tubed-ball... P2;
splice/a-rods-end-rim-against-a-lofted-helical-flank-floors-at-some-start-angles P2; sect/a-plate-and-a-rod-with-caps-tilted-1e-10... P2;
sect/a-bar-through-a-ball-refuses-at-a-door-that-moves-with-scale P2; band/two-long-rods... P2; attempts/a-union-over-two-blocks-within-the-band... P2;
orbit/idealized-sweep-refuses-a-rim-crossing-by-the-loops-authored-start P3; orbit/census-containment-gate-reads-instances-along-world-axes-only P3;
lathe/a-full-circle-starting-a-hair-off-its-least-radius-point... P2; tang/a-rim-split-on-a-glued-line... P2; tang/a-corner-rod... P2; tang/a-seam-near-a-node-on-a-rim... P2;
sectcone seam rows; sectarms rows whose names end `-turned` or speak of a stored origin; embedgate/a-near-coaxial-cusp... P3; refs/an-in-band-holding-refusal-lands-by-member-order P2; hone/carrier-cyl-reach-pivots-on-operand-twos-foot P3.
The list is from row titles and, for most, bodies; it is not proved complete.

## 3. Clean

- distances and gaps between faces: normal and offset, axis lines (`measure.rs` `distance`, `gap`). Read; washer 1.0 m in each recipe, run.
- planes as poses, face lean, edge turn, sketch on a face (least-turn chart), flags: outward normals and kept facts. Read.
- profiles that trace a face: enter/leave by outward normal, `AlongTrace` by material (`trace.rs`, `topo/src/boolean/trace.rs`). Read.
- vertex names at crossings (`Crossing`, `Sense`): seam lines cite the side entered. Run: 32 and 2x16 names, member order swapped, none moved.
- volume and area: the same in every recipe run, to the 6 decimals printed. Run.
- blends: defined by edge, supports and length; `sweep` README. Draft: outward normals. Shell: thickness. Read, READMEs and headers only.
- loft `wrap`, sweep frame: no start, no order; pivot at the path's start, which is written. Read, README only.
- surface kind of a glued face: records of different kinds are not glued as one. Inferred.
- STEP import's kept record: first in the file, reads loci at the faces. Read, header only.
- hit test: a function of the crossing set, refuses ties. Read, header only.
- paint (`appearance.rs`): keyed by name. Read, header only.

## 4. Files that must hold picks

STEP writes a seam vertex, origins, reference directions, and entities in arena order (`step-export/src/writer.rs`). A mesh promises δ. Neither can be free of conventions. An import then reads them as written.

## 5. Rows that ought to exist

| title | program (territory) |
|---|---|
| The angle between two edges, or two axes, is a or 180° - a by how each edge was made | tally (`eval/measure.rs`), atrest (`measure.rs`) |
| An axis, direction or pivot read off an edge or a round wall has a sense nobody wrote | selfref, tally (`eval/wire/pose.rs`) |
| `PlaneDistance` reads a straight edge at one of its ends: extend the P1 row | refs, borders |
| `face_frame` and `edge_frame` hand out a picked origin, u_ref and edge direction as answers | refs, borders; bind, pydoor for Python |
| A hole's rim vertex answers selections, distances and poses though its place is a convention | refs, borders |
| A split's section within ε of a corner puts the edge there, however far the exact edge is | cleavetail, splitdoor and nine others own `topo/src/splitting` |
| A sensitivity through a merged face follows the first member (probe first) | encl (`stackup.rs`), topo |
| Moving carrier origins (oneround P1) changes every answer in B: make it wait on those cures | oneround |
| a-face-read-as-a-plane...: now measured on a revolved washer; its text says no such face was measured | coincide |

## 6. Not covered

Refusal rows not re-run. Tracker search was by title over about 11,000 rows, bodies for those that looked relevant.
`topo` internals (sections, joins, merges) were covered by the tracker and READMEs, not read line by line.
Fillet, chamfer, shell, draft, offset, pattern, loft and sweep arguments: READMEs, headers, a few greps. Viewer: pose doors, face and axis tools only.
Not run: mates, patterns along an edge, sensitivities, clearance witness, STEP round trip, mesh.
The face angle after import was not run: no document node takes an imported body in Python's `Node`.

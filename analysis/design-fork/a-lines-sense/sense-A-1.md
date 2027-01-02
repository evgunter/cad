# Report: the sense of a line read off a body (designer-8)

Nothing was run; every claim below is from reading main. No worktree or target was made.

## Recommendation (likely)

**One question, not two.** The angle row is a consequence of the axis row; both follow from one rule:

> **A sense is either the solid's or the author's; it is never a carrier's stored direction.** The solid gives a sense only where a reflection of the body cannot undo it: a face's outward normal, the side of an edge its face lies on, a cone's apex-to-wall. An edge or a round wall alone gives an *unoriented* line. A reader that needs a sense takes it from a second thing the author names.

Current means I recommend:

1. **A bare `Axis { of }` or `Pivot { of }` off an edge or a round wall has no spelling.** The read names a second thing that says which way, and only that (the existing "finer from coarser" grammar). Two forms:
   - **An incident cell** (the everyday form, and what picking writes):
     - a straight edge with one of its end vertices runs away from that vertex;
     - a straight edge with one of its faces is today's `Flag { face, edge }` read through `Line`, which is already sensed correctly (`flag_in_body` folds the stored direction through which half bounds the face);
     - a rim with the flat face it bounds runs along that face's outward normal (`edge_facing` already computes this);
     - a round wall with one of its rims or end faces runs away from it.
   - **Any pose holding a direction** (the general form): the line points the way that agrees with it. It refuses typed inside the band around perpendicular, as `Cut` refuses two poses that do not cross.
   - A cone alone stays a pivot, with its sense fixed apex-to-wall by rule.
2. **`angle` of two edges is the angle between two unoriented lines, in [0°, 90°].** The corner angle (0° to 180°) is the angle between two sensed poses, so `angle` should admit sensed poses as operands. The wedge reads 45° from bare edges in both member orders, and 135° from "each edge from the shared vertex".
3. **The stored sign stops being readable.** `topo::readback::edge_pose` and `face_pose` return a line type with a private direction for Line, Circle, Ellipse, Cylinder, Torus, Spheroid and Spindle carriers. It offers only sign-free reads (foot, distance, acute angle, parallel test) and "sensed by X" constructors. A new reader then cannot repeat the defect (`[unrepresentable]`).

**Why this and not a cleverer default:** no rule can pick the sense from the body alone. The 2 x 1 x 1 box is carried onto itself by the reflection through an edge's mid-plane, which reverses that edge. A rule that commutes with reflections (`[determinism.equivariance]`) would have to return a direction that this reflection fixes, and there is none. The same holds for a rod's wall. So the sense is information the body does not hold, and only the author can supply it.

## Premise check

- **Confirmed by reading.** `read_off_body` (`eval/wire/pose.rs`) copies `edge_pose(..).axis` and `face_pose(..).axis` straight into `PoseValue::Axis` and `Pivot`. `fn angle` (`eval/measure.rs`) takes `Carrier::Line.dir` unfolded.
- **Correction 1: `flag` does not just "already give a sense"; it is the only geometry read of a line that is right today.** The defect is confined to the two arms `K::Axis` and `K::Pivot` of `read_off_body`, the `Direction` role read through them (`entity_pose`), and `angle`'s line arm.
- **Correction 2: the existing read already breaks ratified text.** `[variables.poses]` says: "There is a kind for each subgroup that is the symmetry of something a cell determines, alone or with one cell incident to it, and only for those."
  - An edge alone determines an unoriented line. Its symmetry includes the end-for-end half-turn, which is not the axis kind's cylindrical group and not any value of `Subgroup` (`mate/coset.rs` holds connected groups only).
  - So `Axis { of: edge }` alone was never licensed by that sentence. "With one cell incident to it" is the recommendation.
  - The same paragraph lists "a circular edge, … a torus" as pivots alone, which contradicts its own principle. Only the cone has a sense.
- **Correction 3: this is a decision, not only an answer.** A split's place is decided on member order, which `[intrinsic.contingent]` already forbids. So the recommendation does not wait on PR 11426 (see below).
- **`angle` takes entities, not poses.** `MeasureVerb::Angle` admits `Face | Edge`. "The angle between two axes" in the brief has no document spelling that I found; I took it as Python reading two edges.

## Who reads the sense (read, not run)

| Reads it | Does not |
|---|---|
| `Slide.along`; `Spin.about` (right-handed); `Through.axis` (the frame's z) | `Cut { plane, by: axis }` (the pivot takes the plane's normal) |
| an axis cut by a plane (the pivot keeps the direction) | distance from an axis (`pose_distance` is unsigned) |
| `Along`, `Pull` and `About` operand slots (patterns, draft, revolve, screw) | an axis as the thing slid, spun or carried |
| axis, pivot and direction mates (`same` / `opposed`); `LeastDraft.pull` | a full revolve, a half-turn spin (by value, not by kind) |

Nearly every seat reads it. That decides between the two leading options.

## The options as final states

**A. Every line read states its sense (recommended).**
- *Makes true:* an `Axis`, `Pivot` or `Direction` value always has a sense that someone wrote or the solid fixes. A saved document means the same after an upstream change stores the entity the other way, since the named cell or direction still resolves, or refuses loudly. A mate's `same` / `opposed` starts to mean something.
- *Leaves possible:* an author states a sense in the few seats that do not read it (right-hand column above). That is harmless: nothing turns on it.
- *Reversible:* yes. B can be added later without changing any document A admits.

**B. A new unsensed kind, `Line`.** A bare read gives a `Line`. Sense-free seats admit it, sensed seats refuse it at the edit door, and a `Line` with a sense-giver is an `Axis`.
- *Makes true:* each signature says exactly whether it reads the sense.
- *Cost in the final state:* a pose kind whose symmetry is not a `Subgroup`. So "a pose is a frame known up to its kind's symmetry, … the same `Subgroup` the mates fold" needs an exception, or `Subgroup` needs disconnected groups that no mate may fold (a mate of two lines has two solutions). It buys three seats.
- *Why it lost:* the need is thin (`Cut`-by, distance selection, pass-through moves), and the kinds principle says "only for those". I lean A, and would take B when a sense-free seat shows real friction. The other designers may well rank these the other way; the difference is small and A to B is additive.

**C. Canonicalise in the kernel** (for example the lexicographically positive direction, or towards the centroid). Impossible equivariantly, by the reflection argument above. A coordinate rule also breaks `[placement.frame]`. Lost outright (sure).

**D. Keep the sense of the operation that made the entity** (an extruded edge runs the way it was extruded). Lost:
- `[intrinsic.meaning]`: "never where the body came from".
- The author of the *read* wrote nothing.
- Booleans would have to carry it through merges, which is the member-order problem again.

**E. Refuse at evaluation only where the sense changes the result.** Lost: whether it matters depends on values (a half turn, a symmetric part), so one document would build or refuse by a number. The refusal should be by kind, at the door.

**F. Leave it, and document the stored direction as a convention.** Not coherent with `[intrinsic.contingent]`: a cut's place turns on member order.

For `angle`, the rivals:
- **Refuse bare edges.** Lost: the acute angle between two lines is a true fact of the part, and "these edges are square" needs it.
- **Silently give the corner angle when the edges share a vertex.** Lost: one verb would mean two things by adjacency. The viewer may *write* the from-the-shared-vertex form when two picked edges meet, which is stated and visible.

## Worked example

The 2 x 1 x 1 box, as the intersect of two blocks, with its end plane slid 0.3 m "along an edge" and split there.
- **Today:** 0.6 and 1.4 m³, or a miss, by member order.
- **Under A:** the document says "along this edge, from the vertex on the end face". The slide goes into the box in both member orders, and the split gives 0.6 and 1.4 m³. Written "from the far vertex", it misses in both orders, and the author can see why.
- **The stacked rods:** "the wall's axis, away from the bottom rim" is +z in both orders.
- **A bare `Axis { of: edge }`** is refused at the edit door and the load door, with the recourse "name an end of the edge, or a direction".

## The four doors

- **Document:** `PoseDef::Axis` and `Pivot` gain the second read. The bare form does not load; nothing is released, so there is no migration concern.
- **Edit door:** refuses by kind. The recourse names the two forms.
- **Python:** the same definitions. `edge_frame` and `face_frame` are the neighbour row's (below).
- **Viewer picking:** a pick of an edge carries where it was clicked. The viewer writes "from the nearer end" (or the rim's flat face, as `faces_meet` does for pivots) and draws the arrow. That is a default that lands in the document as a stated sense, not a kernel pick.
  - `PatternDirection::Edge` (`viewer/src/session.rs`) and `ReadPose::Axis | Line` (`viewer/src/placement.rs`) are the call sites.

## Ratified text I would change

- **`[variables.poses]`, the kinds paragraph** (commit `fd0de1bec11`, "[ev] seat: the pivot kind, and the principle the kinds follow", an `[ev]` PR; I did not read its thread to see whose words the list is).
  - Keep the principle sentence.
  - Correct the lists beneath it: a pivot is "a cone, a circular edge with the flat face it bounds, a face with a vertex, a straight edge with an end"; an axis is read off an edge or a round wall with one incident cell or a direction.
  - Add the rule at the top of this report, as the principle the lists are today's means of.
- **`[variables.poses]`, "read off a body's geometry (a face's plane, a carrier's axis or centre, …)":** "a carrier's axis" becomes its line, sensed as above. "No reader takes a carrier's reference direction" extends to "or its stored sense".
- **`docs/INTENT-STAGE3-SPEC.md` §1,** `Axis { of }` and `Pivot { of }`: the same.
- This changes what a ratified clause decides, so it waits for Ev.

## Where it leans on PR 11426, question 1

It does not need it. The reflection argument with `[determinism.equivariance]`, the kinds principle and `[intrinsic.contingent]` (a cut is a decision) carry it.
- **If Ev says yes:** this is the cure already named for cause A of its list, and needs no clause beyond the `[variables.poses]` edit.
- **If Ev says no:** the only part that loosens is means 3 for *interrogation*. `edge_frame` could keep handing out a stored direction as a labelled convention. The document path is unchanged either way.

## Neighbours

- **`a-face-read-as-a-plane-has-no-stated-sense`:** settled by the same rule. A face's sense is the solid's, so `angle`'s plane arm reads `outward`. No new decision; it can land with this.
- **`face-frame-and-edge-frame-…`:** not settled. The rule says they may not return a sense as a fact. Whether they return the locus alone or keep the chart under an honest name is that row's question. Means 3 forces it to be answered at the readback type.
- **`an-axis-mate-between-two-rims-opens-by-their-axes`:** half settled. Each rim's axis becomes "the rim with its flat face", so `same` and `opposed` mean something and the bolt no longer stands by how it was modelled. Which of the two the mate *opens* in (the least turn, or a question) stays that row's.

## Confidence

- The rule, and that a sense must be authored: **sure**.
- A over B: **likely**; it is close, and B is additive later.
- `angle` in [0°, 90°] for bare edges, with sensed poses as operands: **likely**.
- The private-direction readback type: **likely**.
- That a cone face always lies on one nappe, so apex-to-wall is defined for every cone face and frustum: **unsure**, not checked in `geom`. A face spanning the apex would refuse like `BothSides`.
- The consumer table: read from `PoseDef::reads` and `operand.rs`. I did not open the pattern, draft, revolve or screw evaluators, or mate solving.

## What the orchestrator needs

- **Not checked:** which cell-incidence rule the wall-with-rim form should use where a rim bounds the wall on both sides (a groove). I assumed it refuses as `BothSides` does.
- **Not checked:** whether the tests that "flip the direction by hand" (`tests/test_draft.py`, `tests/placing.py`, `mate/corner.rs`, named by the face-frame row) cover every existing caller.
- **Brief:** "how mates state theirs (`same` and its opposite)". Today that sense is stated *relative to two stored directions*, so for axis and pivot mates off edges and walls it is itself part of the defect, not a precedent for curing it.
- **Off the question:** none new filed.

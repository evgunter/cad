# What a line read off a body points towards

## Recommendation

**An edge, a rim or a round wall gives a line, and a line has no direction. An axis is a line together with a direction that the document states. So the document cannot hold an axis whose direction nobody wrote.** (sure of the rule, likely of its exact form)

Reason: no cell on its own says which end of its line comes first. The stored direction is therefore information the part does not contain. The design already has this rule for a carrier's other picked direction: "no reader takes a carrier's reference direction" (`[variables.poses]`). The sense was missed.

Four parts, one design:

1. **New pose kind `Line`**: an axis without a sense. It is what a straight edge, a circular edge, a cylinder, a cone or a torus gives when read alone.
2. **`Axis` and `Pivot` read off a cell carry a required sense**, in one of two written forms (`[recipe.forms]`):
   - **`along` a direction**: the axis runs the way that direction does, meaning their dot product is positive. The direction is any `Direction` read of the same space: a face's outward normal, a datum's axis, another stated axis. It refuses, typed, where the two are square to each other within the band.
   - **`from` a vertex**: for a straight edge, one of its two ends, and the axis runs away from it. This is read off the topology with no margin. It refuses if the vertex is not an end of that edge.
3. **A seat whose answer turns on the sense admits `Axis` or `Direction`, never `Line`.** These are: slide, spin, `Through`, a draft's pull, a pattern's step, a placement's values read off a body, and axis, direction and pivot mates. A seat whose answer does not turn on it admits either. The refusal is by kind at the edit door, so it never depends on values.
4. **An angle reads the senses its two references have.**
   - Two faces: outward normals, 0 to 180°.
   - Two stated axes or directions: 0 to 180°.
   - If either is a bare edge or a `Line`: the angle between lines, 0 to 90°.
   - A corner's angle is written as two axes `from` the shared vertex.

## Premise check

- **It is one question.** The angle follows once "line" and "axis" are told apart.
- **Error in the brief and the P1 row: no one can ask the angle between two axes today.** `MeasureVerb::admits` lets `angle` read only a face or an edge, and `fn angle` takes only planes and straight edges. So today no stated sense can reach `angle` at all. Part 4 needs it to admit `Line`, `Axis` and `Direction`. (sure)
- **A pivot's point is fine.** Only its direction is picked.
- **Already sound, no change:**
  - a revolve's or screw's `axis` output (its line is written in the profile);
  - a datum's axes;
  - a plane's normal (outward);
  - `PivotAt` (face normal);
  - a flag's line (runs with its face on the left);
  - a cut's line (cross of two outward normals).
- **Consumers that never read the sense:** distance between two axes, `pose_distance` to an axis, and a plane cut by an axis, which keeps the plane's normal. The kernel itself writes the first one: the quieting rule mints `distance(axis, axis) = 0` from two bare cells (`checks/quieting.rs`). It has no author to ask for a sense, which is the strongest reason for `Line` to exist.
- **What is flawed is the type.** `PoseValue::Axis` means both "this line" and "this line, that way". `PoseDef::Axis { of }` fills in the second from storage.

## Why this is right

- **It is what the ratified principle generates.** `[variables.poses]` says a pose is a frame known up to its symmetry, with a kind for each subgroup that is the symmetry of something a cell determines. An edge's line is also unchanged by a half turn about any perpendicular. An `Axis` is not. So by its own rule an edge was never an `Axis`.
- **Stating the sense repeats a step Ev has approved.** PR 12232 ("sounds good!"): a finer pose is a coarser one plus one more pose, read only for what is still open. There a direction says which way a part faces *across* an axis. Here it says which way the line runs.
- **Other principles:** `[intrinsic.contingent]`, `[intrinsic.no-guess]`, `[unrepresentable]`, and `[intent.stored]` (the document holds "out of this face", not a sign).

## What each surface does

**Document and edit door.** A bare line in a directed seat is refused by kind. The recourse names both forms.

**Python.** `PoseDef.line(body, name)`; `PoseDef.axis(body, name, along=… | leaving=…)` and the same for `pivot`. Omitting the sense is a `TypeError`.

**Viewer.** A pick proposes a sense, draws it as an arrow, and one press turns it. What is stored is the stated form. Sensible proposals:
- a rim: the one flat face it bounds (`edge_facing`);
- a straight edge: away from the end nearer the click;
- a wall: a flat end's normal.

Where nothing proposes one, it asks for a second pick. These choices are the viewer's, easy to change, and not Ev's to rule on. The guess stays in the editor, where a person sees it, and never in evaluation.

**A saved document after an upstream change:**

| Upstream change | Result |
|---|---|
| The entity is stored the other way, or members are swapped | Same answer |
| The reference face or vertex goes away | The read is unresolved, and says so |
| The reference turns past square to the line | It passes through a refusing band; beyond it the axis runs the other way, as written |

**An old file** with a bare axis in a directed seat refuses at load, by name. Nobody can recover what its author meant. `RetiredMinClearance` is the precedent.

## Worked examples

- **Box split.** Today: end plane slid 0.3 m along an edge gives 0.6 and 1.4 m³, or misses, by member order. Proposed: `axis(box, edge, leaving=corner_on_end)` cuts 0.3 m in, in either order. A bare edge in the slide refuses.
- **Stacked rods.** `axis(rods, wall, along=top.normal)` runs up in either order.
- **Wedge.** `angle(e1, e2)` reads 45° in either order. `angle(axis(e1, leaving=v), axis(e2, leaving=v))` reads 135° in either order.
- **Washer.** Its flat faces read 180° revolved or extruded.

## Alternatives, each as a final state

- **No `Line`; a sense is always required on `Axis`.** The closest rival: one kind fewer and the same safety. It loses because "within 5 mm of this bore's axis" and "these two are coaxial" would demand a sense nothing reads, and the kernel's own minted assertions would have to invent one.
- **Add `Line` but no new sense forms; use today's constructions.** Much can already be said: a flag's line for a straight edge, and a flat end cut by the wall's axis, read for its axis. Coherent and smallest. It loses because:
  - the cut gives the *face's* direction, which is wrong where the end is not square to the wall;
  - an edge between two curved faces has no flag;
  - it hides a simple statement in a roundabout one.
- **Infer a sense in evaluation from the neighbours (a rim's flat face), refuse otherwise.** Less to write. It loses because the sense would rest on something the document does not say, and an unrelated edit can take it away or change it. The same inference is right as the viewer's *proposal*.
- **A canonical rule, such as towards +z or by entity name.** It loses to `[intrinsic.invariance]`: it does not commute with rigid motions, and nobody meant it.
- **Keep the stored sense and report it with a lint.** It loses because the body is already wrong, and the author would be told about a direction they cannot see.
- **Admit an axis mate between bare lines and take the nearer turn.** It loses for now because it leaves two placements and would pick one. That may suit the viewer's opening proposal.
- **For angles: the directions leaving a shared corner when there is one, else 0–90°** (the P1 row's sketch). It loses because rounding that corner upstream would silently turn 135° into 45°. Writing the vertex says the same thing and becomes unresolved instead.
- **For angles: refuse two bare edges.** It loses because the angle between two lines is well defined and often what is wanted.

**Reversibility.** All of it is easy to loosen later. The `from` form is the most droppable: `along` covers it, at the cost of naming a far face. I keep it because it states a corner angle directly and needs no margin. (likely)

## Ratified text to change (`[variables.poses]`, D10)

Provenance: the "kind for each subgroup" sentence is agent-written (`fd0de1bec11`, 2026-10-22, an `[ev]` PR on the pivot kind). I did not find Ev asking for it in their own words. Suggested wording, principle first:

> **A pose has a sense only where the part or the author gives it one.** A plane read off a face has its outward normal. A line read off an edge, a rim or a round wall has none: it is a `Line`, which also forgets the half turn that swaps its ends. An `Axis` is a line taken with the way it runs, and a `Pivot` read off a cell says it too. Today's means are two: along a direction, or from one of a straight edge's ends. A slot whose answer turns on the sense reads an axis or a direction, never a line.

- In "no reader takes a carrier's reference direction", add "or the way its line is stored".
- Add `Line` to the kinds in `[variables.kinds]`. Its group is not one the mates fold, so "the same `Subgroup` the mates fold" needs "except a `Line`, which no mate equates".
- In `[placement]`'s bolt example, `p.From{hole}.rim` needs its sense written: "out of `p.top`".
- `[placement.mates]` refuses an odd number of flips on a side. A flip inside `along` has to count, through `PoseDef::sensed_through`.
- The angle rule belongs with `MeasurePrimitive::Angle` and `pncad.pyi`, not in DESIGN.

## PR 11426

**This stands whichever way Ev rules on question 1.** On yes, it is the cure for that list's cause A. On no, it rests on `[variables.poses]` and `[intrinsic.no-guess]`, and that PR says the worst cases get fixed anyway. Ev's latest worry there is about "a new type of number". This adds none, but it does add a pose kind, so the PR should say why: the quieting rule and distances need it.

**Suggested single question for Ev:** "May a line read off an edge or a round wall have no direction until the document states one?" The kind's name and the two forms are today's means.

## Neighbouring rows

- **`a-face-read-as-a-plane-has-no-stated-sense` (P0): settled.** `angle` reads `Carrier::Plane.outward`, and the chart `normal` field then loses its reader in `fn angle`. Every other reader already uses outward, so I think this half needs no ruling and can be built now. (likely)
- **`an-axis-mate-between-two-rims-opens-by-their-axes`: cause removed, row stays.** The senses become visible and stable. Whether the mate opens same or opposed is still the viewer's choice.
- **`a-cones-pivot-opens-by-its-axis-…`: same.** A cone's stored axis is not a safe default, since a face on the other nappe opens the other way (that row's reading).
- **`face-frame-and-edge-frame-…`: partly settled.** `edge_frame`'s direction should be given as a line. Its origin and `u_ref` are not touched here.

## Open points and confidence

- **A lone torus or a fully symmetric imported part has no face to run along.** A datum placed in that body's own space with zero values should supply a direction. I read this from `[placement.datums]` and `Node::Datum`; not run. (likely)
- **The 0–90° angle has a corner at exactly 90°**, so its sensitivity there has no single value. Claims and enclosures are fine. An author who needs signed deviation from square should state senses. How E4 reports it is not worked out. (unsure)
- **The square-to-the-line test** should use the margin `crossing` already uses (`PoseQueryRead::UnitNorm`). I did not check its lever against `[tolerance.margins]`.
- **Nothing was run.** The rows' measured numbers are taken as given. The washer and the code paths above were read only.

## Off the question, worth a row

- **The lint's offered axis mate may depend on storage** (`coincide/edit.rs`). It writes `MateSense::Same` only, and `made` drops the edit if the copy would move. So whether the recourse is offered can turn on how the two walls are stored. Under this design it must also write a sense for each side, or name only the kind of construction. (likely, by reading)
- **`PoseDef.axis` and `PoseDef.pivot` in `pncad.pyi` do not say that they have a direction**, or which. The tests work around it by flipping by hand (`test_draft.py`, `placing.py`), and those flips should go when this lands.

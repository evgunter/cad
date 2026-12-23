---
id: a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach
kind: issue
title: A conic's bisected root and a line's cell on a spline chart are stored with no bound on where along the carrier their check admits
status: closed
opened: 2026-12-02
closed: 2026-12-06
priority: P0
parent: a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge
---



Found by SCALAR's crossing-parameter unit, 2026-12-02 (`work/scalar/a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge.md`). BY-INSPECTION; no fixture was built.

`geom-core`'s README, DL5.2: nothing is decided from an admitted proposal beyond what its check bounded, and the door returns the value with how far another admissible candidate could lie from it. The curve × face table's placement (`curve_face::cross::place`) and the storing door (`curve_face::Stored`) now carry that reach (`curve_face::Along`) for the ring composite's crossings. Two other doors propose roots through the same storing door and state none (`cross::Walked::reaches` says so), so their readers decide on the candidate alone, as before:

- **A conic's bisected root** (`half_angle`'s walk, `ReadPast::brackets`; `Door::ConicQuadric`, `Door::ConicTorus`). Its bracket is the two adjacent scalars about the residual's sign change. Its stored check (`conic_stored_root_on`) admits any parameter whose point reads ON, a stretch of the band over the sine of the crossing either side. The walk holds what would bound it: `least_slope`, `speed_hi` and `f_per_metre_hi` on the monotone piece the root was bisected in.
- **A line's cell on a spline chart** (`line_patch`, `Door::SplineFace`). Its bracket is the cell the search closed on, as long as the band's escalation along the line, and the storing door moves the candidate inside it before the check (`NurbsLane::admit_stored`). The stored parameter can stand anywhere in the cell. Stating the cell's length as the reach refuses `store_rows::a_candidate_beside_another_sheet_is_stored_within_its_own_bracket` (two sheets a cell apart), so it was not stated: that is a body that builds today, and whether it should is this row's question.

Who reads them, each on the candidate alone, by an arm that names this row (PR 7746's fix pass made the exposure a type: the door admits them beside `geom_core::solved::Unstated`, and a reader holds `curve_face::Candidates::Unbounded`, never a reach of zero and never the closed form's `Model`):

- `curve_face::cross::place`'s at-end and roots-apart readings, and `curve_face::own_place`;
- `topo::boolean::face_reading`'s containment of the stored point in the face's trim (`contain::placed_within_reach`'s `Unbounded` arm reads it at the band), its ordering of a cone's apex among the inside meetings, and `joined_on_face`'s stretch reading through `Place::decide`;
- the split (`splitting::classify::stored_crossing`) and the trace's cut (`boolean::trace`), which drop the bound;
- `geom_brep::curve_pair::on_surface`'s section side of a leg (near 1358 and 1367) and `topo::solid_contain`'s line × chart candidate (near 3868), which read `Place::value`/`Place::point`/`Proposal::candidate` and were never handed a bound.

This is the live inconsistent answer the crossing-parameter unit is for, on the common door (a circle edge against a cylinder, a cone, a sphere or a torus), which is why it is P0 under that unit.

What it asks: each door states its reach as the composite's walk does (`composite::walk::reach`), or its stored check is narrowed to what its search bounds and that is stated.

## What PR 8161 built (2026-12-04)

The text above describes main before it. On PR 8161's branch:

- **A conic's bisected root** is stored only inside the bracket its bisection closed on (`half_angle::Bisected`, sealed: only the walk makes one), on the copy of the turn the root is reported on: at `f64` two adjacent scalars, at an enclosure scalar the two hulls the undecided halvings leave. The storing door (`NurbsLane::admit_stored`) refuses a candidate outside it (`StoreRefusal::OutsideBracket`), reads the residual's sign change at its two ends again (`conic_stored_root_bracket`, `StoreRefusal::Unbracketed`), and admits with the carrier's length over it for the reach.
- **A line's crossing of a spline chart** is closed on where it is searched (`line_patch`'s `closed`: each part read by proved signs), to a few scalars of the line's parameter at `f64`, and stored only inside that advance (`line_patch::Advance`, sealed) with its length for the reach. The door's Newton steps are gone. The chart rectangle a reader places against the trim is still the walk's cell.
- `Candidates::Unbounded`, `Bounded::Unstated` and `geom_core::solved::Unstated` have no producer and are removed. Every reader this row lists decides with the bracket or is shown at its site not to turn on it; the list and each disposition are in the PR's description.
- A joined end's root is read at every scalar of its bracket (`Place::decide_each`, `face_reading`'s `every_candidates_walk`) and refuses where two differ.

Left, as rows: a cell the closing cannot narrow (`work/scalar/a-lines-chart-cell-the-closing-cannot-narrow-keeps-the-cells-length-as-its-reach.md`); the cost of the closing and of the second bisection (`work/scalar/the-line-chart-closing-and-the-conics-second-bisection-are-not-timed.md`); what the seals rest on (`work/scalar/the-bracket-seals-rest-on-inputs-their-callers-state.md`); second homes (`work/scalar/the-crossing-reach-left-second-homes.md`).


## Closed by PR 8161 (2026-12-06)

Both doors admit a candidate only inside the bracket their search proved, and their readers are handed that bracket: the unit's defect is closed. Worked by SCALAR (its parent's program). What it left is on rows of its own: the un-narrowable line × chart cell, the trace's panic on a kernel fault, the closing's timing, the seal's caller-stated inputs, the second homes, the census's blind spot; the composite walk's crossing on a trim edge is `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`.

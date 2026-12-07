# The problem: a count whose window is a whole number of steps

You are a designer. Read `docs/prompts/designer.md` in full first; it binds you. This is the statement of the PROBLEM. The options are yours to find.

## Where to read

A checkout is at `/root/.local/share/cad-work/tesslane-rect` (detached at `7033107680e`, the head of TESSLANE's unit 6, PR 8613, which is under review). Read it; do not edit it, build in it, or push from it. Read no branch under `analysis/`, no pull request's comment thread, and nothing else under `/root/.local/share/cad-work/`. You may run `git log`, `git show` and `rg` there. The unit's base is `a567e859fd` (`git show a567e859fd:<path>` reads the tree before the unit; `crates/mesh/src/curved.rs` exists there and not on the head).

- `crates/mesh/README.md` `[mesh.sizing]` (written in an `[ev]` PR, `ff1f4265bb4`), and `docs/DESIGN.md` `[tolerance.chordal]`.
- `crates/mesh/src/sizing.rs`: the module doc (reach, step, count; "every count in the crate is `ceil_count(span, step)` or a rule applied to one"), `ceil_count`, `MAX_ANGULAR_STEP` and `cap_angular`, and the step functions with their theorems.
- Every caller of `ceil_count` (`rg -n 'ceil_count' crates/mesh/src`): `chart_table::AnalyticRow::rows_at_steps`, `trimmed.rs` (the column count, `repeat_columns`), `chords.rs` (`compute_chords`, `tighten`), `nurbs_cert.rs`.
- `work/tesslane/a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge.md` (filed 2026-11-23): an earlier instance, on an edge's chord count.
- `work/tesslane/rectangle-faces-move-to-the-chart-lane.md`: unit 6, its acceptance (from `[ev]` PR 8385, which Ev answered "A sounds great!"), and its measurement table's torus row.
- `crates/topo/src/pcurves_rings.rs` (`face_lift_as`): the stored lift a face's chart window is read from on the head. On the base, `curved.rs` and `walk.rs` read a rectangle's window by inverting the chart at carrier points.

## What exists

`mesh::tessellate` sizes a curved face from a **step** (an `f64` increment in a chart parameter, the coarsest its closed-form deviation bound allows at δ) and turns it into a **count**: `ceil_count(span, step)`, the ceiling of the window's span over the step. An angular step is capped at `MAX_ANGULAR_STEP = π/4`, a cap the code calls structural, and the cap binds wherever δ is large against the radius (a small fillet at a display δ; any face in the viewer's coarse picture). `[mesh.sizing]` says: make the mesh as coarse as possible without extra work; the step is a first guess and the certificate decides; no safety factor; "ε and rounding sit outside this choice". `[tolerance.chordal]` says the mesh layer never reads ε for sizing.

The windows that occur most are whole numbers of capped steps: a quarter turn is two, a half turn four, a full turn eight. On such a window the count is decided by the last bits of the span.

## What was measured

- **An edge (2026-11-23, the filed row).** Two builds of one fillet slit store spans of π/2 and π/2 + 5 ulp; the second chords 3 where 2 serve.
- **A face's rows, one way (unit 6's own table).** On 7 fillet quarter-bands the base's curved lane read a window of a quarter turn plus 5.6e-14 and laid 3 rows; the head's chart lane reads the stored lift, π/2 exactly, and lays 2.
- **A face's rows, the other way (unit 6's review, two reviewers independently, base against head through the public doors).** On a hemisphere made by a boolean (a block with a ball centred on its top face, united) the head's window in v reads (−2.2e-16, π/2): `(v1 − v0)/(π/4) = 2.0000000000000004`, three cells where the base laid two, and the sphere face takes 40 triangles where it took 26, at every δ from 0.1 to 3. On a donut less a slab the torus window reads (−π/2, +2.2e-16): 34 becomes 48 triangles and 46 becomes 66. Over about 8,500 public-door meshes a side, head against base: sphere faces 24 greater and 33 fewer, torus 18 and 153, spindle 17 and 9, cylinder and cone equal. Every mesh on both sides is closed, wound and within δ. (The spindle differences have not been traced to this cause.)

On the faces traced, each lane's read of a window is a rounding away from the other's, neither is the exact one on every body, and which bodies pay half again as many cells is decided by which read rounded up. The totals above were counted, not traced face by face. Unit 6's acceptance reads: "A rectangle's triangle count … is greater only where the page requires it … Where a face fails the first, the arm that breaks the page is fixed for every face it takes."

## What needs deciding

What is a count, in the final state, when its window is a whole number of steps up to the rounding of how the window was read? Say what the measurements are evidence of: the count rule, the cap, the way a window is read or stored, the acceptance sentence, or something beneath them. Who knows a face's window, and how exactly? What may a cell wider than its step by a rounding rest on (the theorem, the certificate, the promise's own wording), and what may it not? Does the answer differ between a capped step and one solved from δ, between an angle and a NURBS parameter, between a face's rows and columns and an edge's chords? What does a face owe an edge it shares, and two builds of one geometry owe each other? What do `[mesh.sizing]`, `[tolerance.chordal]` and `sizing.rs`'s own rule say afterwards?

State the design you recommend as a final state of the code and of the text, say what in the ratified text you would change, and say what is the owner's to decide and what is not a question.

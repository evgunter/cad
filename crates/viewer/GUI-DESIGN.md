# GUI design (GUI-DESIGN G1–G7, GQ1–GQ7)

Ratified with GUI v1; G7 with the UX program's layout. This page is what
the viewer decides and why. `crates/viewer/README.md` beside it is the
implementation record (module boundaries, vocabularies, what the CI
gates parse), which the program maintains itself.

## The three layers (G1)

The recipe is data (DESIGN D8), and so are changes to it. So the split
is three layers, not GUI against library:

1. **The kernel**: `build(params) → solid`.
2. **`editor-core`**, headless. The document is a value, `DocEdit` is a
   sum type, `apply : Doc × DocEdit → Result<Doc>` is pure, and undo is
   keeping the old value. It also answers hit tests, `ray → stable
   name`, and runs evaluation, which is memoized and cancelable.
3. **Interaction**, this crate. Tools fold input into edits,
   `handle(event, ui_state) → (ui_state′, Vec<DocEdit>, overlay)`, and
   the picture is a function of the evaluated body, the selection and
   the overlays.

The edit vocabulary is the one API surface, shared with the Python
bindings, macros and headless tests; none of them knows of the others.
What follows from the split, each held by a type:

- **The GUI never sees an arena key.** Only stable names cross from
  layer 2. A selection is the same value a recipe reference is, so a
  selection staying valid and a reference staying valid are one problem.
- **Gesture state never enters the document.** A gesture emits preview
  edits against scratch state and exactly one committed edit on release:
  one undo step.
- **Everything the GUI does is a typed operation on a state value**
  (`CameraOp`, `SessionOp`), callable with no renderer. Nothing can be
  said only by touching a widget.
- **Layer 3 is tested headless**, by replaying events and asserting on
  the edits. The render pipelines are built on a software adapter in CI.
  CI also paints frames on it and reads them back. *Not yet:* the id
  pass's own readback has no such test
  (`work/vgeom/the-id-pass-readback-has-no-headless-test.md`).

## Sketch editing (G2)

*Not yet built* (`work/sketching/the-viewer-has-no-sketcher.md`).
**Sketching is the profile editor**, with drawn numbers and relations
(DESIGN `[sketches]`), and not a document of its own. It drafts steps and
relations together, and committing them is one recipe edit. A clicked
number is sketched, a typed one is not, and what no relation fixes is
shown as held where it was drawn.

## What v1 is (G3)

Selecting for the existing edits; moving the camera; showing and hiding
spaces and bodies; mating parts that are not yet mated; and moving the
shown spaces against each other, to try a fit before a mate exists.
There is no live dragging of partly constrained geometry.

Hiding and free-moving are display state: neither is saved in the
recipe, and a free-moved placement is drawn so that it cannot be taken
for a mated one.

## Micro-decisions (G4)

- **A dimension driven by an expression does not drag.** The refusal
  offers to edit the expression.
- **A failure is a typed value the GUI renders**, never an exception or
  a string: the entity is highlighted and the feature to act on is
  marked. The payload says which feature that is, so a node a failure
  merely reached draws poisoned and quiet, pointing at the cause
  (`crate::nodes`).
- **A preview may coarsen the display tolerance, never ε**, so a preview
  cannot disagree with the commit.
- **Typing a value mints a variable** (VARIABLES-DESIGN VR6) and offers
  an existing one of equal value that it is not already the same as.
  Declining is what makes the two distinct. A lone `0` is a constant
  (DESIGN `[variables.literals]`), so it neither draws an offer nor is
  offered.
- **A node is named by its label alone, or, when it has none, by what
  tells a reader which node it is**, never by its tag. Today that is a
  placement's source (`the copy of Extrude 1`, `copy 2 of Extrude 1`
  where there are several, `the pattern of Extrude 1`) and any other
  node's kind. The name looks like a node and links to it, and its hover
  gives the kind, the tag and whatever else tells two apart. Plain text
  outside the viewer keeps DESIGN's `"label" (tag)`.

## Colour (G5)

**The theme is the user's and the document's colours are the author's.**

- A **theme** supplies every mark (selection, hover, free-move, focus,
  actionable), the default body colour, the ambient light and the
  viewport's ground. It is a preference, kept in a hand-editable file,
  and never reaches a document or a content key.
- A **document** may colour a body (`Attr::Color` on a stable name). It
  travels with the file, and no theme overrides it.

**A theme that claims colour-blind legibility is held to it**, by
simulating the three dichromacies over the colours as composited, since
marks are mixed over the body (`tests/theme.rs`). The claim covers the
chrome as well: the actionable colour stays apart from the panel and
from plain and weak text. A theme that makes no claim is not
constrained.

A preference the viewer cannot use is always reported: an unknown key or
value falls back and says so, malformed TOML refuses, and a theme named
on the command line refuses rather than falling back. With nowhere to
save, the toolbar says so beside the picker, not at the end of the
session.

## The recipe graph (G6)

**The viewer shows a document as its recipe graph; there is no feature
tree.** A box is one recipe node and an arrow is one read, so the arrows
are exactly the edges evaluation schedules by, and the result (GQ2) is
this graph with each box wearing its node's.

- **The layout is a pure function of the recipe's structure**, never of
  values or results, and is never stored.
- **A box says which node it is** by its name and, where the value has a
  shape, a picture of it. It wears a status where it has a result to
  wear.
- **A space is read by name**, which schedules nothing, so no arrow
  leaves one. Selecting a space marks the nodes in it, and a node marks
  its space.
- **A failure is one value, and every surface draws that value**, never
  words of its own: the viewport its headline and offers at the site,
  the node's properties the whole of it, which a click on the box's
  status opens. Which box it belongs to is one answer too.
- **A box selects as a viewport pick does**, and seats an open tool the
  same way. The graph edits nothing; edits stay in the forms.

## Judging a layout (G7)

G7 is a check to run on a layout by using it, not a rule to follow to
the letter. Ask:
- Can everything a person uses often be found in a place that looks the
  same every time?
- Does finding something require scanning lots of similar-looking text?

## The GUI questions

**GQ1 — The solver proposes and the kernel certifies.** The drawing that
a person accepted says which solution is meant (W1–W9,
`crates/editor-core/README.md`).

**GQ2 — A partial build is shown as far as it got.** Evaluation returns
a result per node: a failure poisons only what descends from it, and the
rest completes.

- The status a node wears follows the cause, which is wider than
  descent: a mate solve refuses across placements, and those nodes draw
  as downstream of the mate the fault names.
- **The picture is partial the same way.** A failure takes away its own
  picture and no other. A body is left out for being an input only while
  every node built from it has a value; where one has none, the input is
  drawn, marked as standing in for it, with the places the failure names
  marked on it. (A node whose new body is still being worked out keeps
  its last one there: GQ6.) A profile with no value stands in as the
  loops it writes.
- **What has a value and still cannot be drawn is said loudly**, naming
  its node, because no status reports it.
- The index as a whole refuses only for a fault of its own (a name map
  that is not one-to-one, a body drawn twice, another document's names).

- **A run that takes long says how far it has come**, beside its Cancel:
  how many features are done of how many, and which is being worked out.

*Not yet:* progress inside one operation or among a family's members, and a
cancel inside one operation
(`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`).
Until then the count stands still while one feature is worked out.

**GQ3 — A file holds a document's state, not its past**: its id and its
current snapshot. Undo reaches every state the folder's store holds,
across a reopen (`crates/editor-core/ASSEMBLY.md` AQ1). Resolving a
file's references needs the store to hold what they pin, as a lockfile
needs its registry. There is no schema version before release: a file a
build cannot read refuses, and the recourse is to regenerate it.

**GQ4 — One document is one part's recipe**, which may yield several
bodies. An assembly is a recipe of the same kind whose references across
documents carry a pin (`crates/editor-core/ASSEMBLY.md`).

**GQ5 — Quantities are typed** (DESIGN `[units]`). The panels render the
display unit stored beside a value.

**GQ7 — A pick is what the person most plausibly means**: the thing
nearest the cursor in the picture, and, while an open seat asks for a
corner, the corner it asks for. Selection is single in v1 and is no part
of a document's history. Today that is met so:

- **Body first, then its edges.** The ray picks a face, and an edge of
  that face's body within `EDGE_PICK_RADIUS_PX`, not hidden by the
  solid, beats it.
- **A committed profile's or path's outline is a line like an edge**,
  with the same radius and the same hiding, and picks its node. The nearer
  line wins, a body's edge at a tie. An outline needs no face under the
  cursor, so where one is in the contest so are every drawn body's
  edges, or an outline along a silhouette would win from outside it and
  lose from within.
- **A tool narrows what it accepts** (`PickKinds`). An outline is offered
  to the bare cursor and to a tool that reads one, and to no other.
- **While a seat asks for a vertex, the corners it could take are drawn
  and come first**, over a body or not, unless the solid hides them:
  within `SEAT_VERTEX_PICK_RADIUS_PX` over a face or nothing; within a
  third of an edge's drawn length where an edge has the cursor, so the
  edge keeps its middle; and within `EDGE_PICK_RADIUS_PX` beside a
  datum's square and on an edge too short for its third to reach that.

*Not yet:* selecting several things
(`work/vseam/the-viewer-selects-one-thing-at-a-time.md`), and offering
filters (`work/vseam/pick-priority-filter-vocabulary.md`). What a filter
is, and what happens to a name that no longer resolves, is
`docs/SELECT-DESIGN.md`'s.

## Toolkit (GQ6)

**egui with eframe; iced is the fallback.** egui tracks current wgpu and
has the docking a graph, viewport and property panel need, and rerun
shows the shape in production. The architecture sits below any toolkit,
so changing it costs the interaction layer alone. Three things would
force the change: the immediate-mode loop needing state between frames
to keep `Doc` authoritative; an egui compiler requirement the
bit-identity gate is not ready for; or chronic cost in following wgpu.

**The viewport is a thin wgpu pass of our own**, and picking is our
deterministic `Bvh::ray`, with the GPU's id pass advisory. The toolkit
sits behind the non-default `app` feature; without it the crate has no
renderer.

**Slow work leaves the UI thread, and each answer in the window is about
the document as it stands, or says that it is still being worked out.**
An answer is anything computed: a drawn body, a node's status, a
measurement, a check, the product. It waits for what it reads and for
nothing else, so what is ready is shown beside what is not. Evaluation,
the display budget's fit and the pick index each have their own worker
(`src/evalseam.rs`), since one that cannot be interrupted must not hold
up another's cancel. The fit comes before the index, which waits for the
δ it chooses. *Not yet:* an edit made while an operation runs is worked
out once that operation has ended
(`work/ux/a-cheap-result-waits-for-the-slow-one-beside-it.md`); one made
while a body is tessellated is drawn once that has ended
(`work/ux/an-edit-waits-for-the-one-body-being-tessellated.md`); and the
browser build shows a run whole, since it has one thread
(`work/offer/the-web-build-has-one-thread.md`).

- **While a node's body is being worked out again, its place shows the
  last body that the node finished, as a picture and marked as one.** It
  is there only as long as something computes the new body, or a body
  that the new one waits for. Once nothing does (a cancel, a run out of
  its member budget, a failure), or where the node never had a body, its
  inputs are drawn, as GQ2 says. Today's means: the picture is faded and
  captioned with the node that it waits for, once it has been out of
  date for longer than a glance (0.2 s), so a body that trails a drag
  closely is not marked. *Not yet:* the picture says nothing of what the
  new body will be
  (`work/ux/a-drag-over-a-slow-operation-shows-only-the-number.md`).
  The picture is triangles and a node. No face, edge or name can be
  read off it, so nothing that takes a body can be handed it. A click on
  it refuses, naming the node.
- **A tool does not take what stands in for a running node.** Its inputs,
  where they are drawn in its place, can be selected, and a tool's pick
  of one refuses until the node has its result. Otherwise one click
  would mean the uncut plate now and the cut one a moment later.
- **The index is dropped when its successor is requested**, and a build
  whose document has been replaced is discarded when it lands. Until the
  new one arrives the viewport keeps the last mesh, the toolbar reads
  `indexing…`, and a click is refused as `NotIndexed`, a different
  answer from *nothing there*. An index refused as a whole draws nothing.
- **The index restarts without cancelling**, because neither
  tessellation nor the BVH build takes a cancel token. A display change
  part-way through costs a second build.
- None of this is a second opinion about the document. What the app
  keeps between frames is what it has asked for and not been answered.

**The kernel and `editor-core` compile to wasm**, and CI checks that
they do on every code pull request. It checks compiling, not linking or
running. The browser build needs `getrandom`'s wasm backend named in
both `Cargo.toml` and `RUSTFLAGS` (`local-scripts/serve-wasm.sh`).

## Not yet

A threaded web build (GUI-5; `crates/viewer/README.md`, "Running it in a
browser"), and a branch picker over the undo tree (GUI-6;
`work/doors/the-undo-tree-has-no-branch-picker.md`): an edit after an
undo mints a sibling, so nothing is destroyed.

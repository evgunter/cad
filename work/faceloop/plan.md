# FACELOOP — a profile drawn on a face holds that face's loops (plan)

The ruling is `docs/DESIGN.md` `[variables.kinds]` (PR 7284); the
agreed state, its corrections and the measured elbow are the parent
row, `a-faces-loop-or-closed-trace-cannot-become-a-profile-loop`. Each
unit's body is its spec.

## The slate, in dependency order

1. **U1** `a-faces-loop-reads-each-joint-off-the-body` (closed):
   `topo::face_loop_joints`, the joint at each vertex of a face's loop,
   corner or tangent, at every lane.
2. **U2** `a-profile-on-a-face-holds-that-faces-outline-or-a-hole` (H,
   open, `design`): `LoopProgram::Boundary(Outer | Through(edge))`, its
   read, its lowering at each lane, its typed refusals, and the names
   of the walls it sweeps (step id plus source edge).

Off this slate, parked on U2: the click, on VSEAM
(`a-click-on-an-edge-of-the-sketched-face-writes-its-loop`, M), and the
Python spelling, on PYDOOR (`a-faces-loop-has-no-python-spelling`,
P2, E). The parent row is parked on U2 and the click.

## What runs beside it

- **The elbow's two kernel refusals are closed** (LATHE's revolve on
  one side of its axis, HELDRECORDS's union of pipe and elbow), so U2's
  rows assert both headings of the axis, and the union.
- **An ellipse edge has a profile spelling now** (`ellipse`, and
  `ellipse_to` for an arc), so U2 lowers one, and does not refuse it.
- **What a name denotes when its edge is divided is moving**
  (REFS and BORDERS, PRs 10510 and 11176). U2's hole read meets it at a rim that
  a keyway splits: first check 1 is measured on today's main.
- **What U2's lowering writes at a tangent joint:** `Step::Tangent`, then
  `Step::LineTo` or `Step::ArcTo(End)`. PR 7251's build has deleted
  `Step::ContinueTo` and `Step::TangentArcTo`, so nothing is left to
  wait for there. SELFREF adds document
  reads to the same resolve hop and is told likewise.
- **Re-baselines U2 will meet:** `circle-lowers-to-one-segment`
  (PROFILE, parked) turns a pipe's two-arc rim into one closed edge.
  U2's lowering then writes one `circle` where it wrote two arcs, and
  the source-edge names inside its piece names move with the rim's.

## Open questions (not settled by the ruling)

1. **The static doors** (blocks U2). `ProfileProgram::shape`,
   `partition`, `structure` and `pieces` answer without an evaluation;
   a `SetProgram` that keeps named steps calls `partition`. A
   `Boundary` loop's pieces are known only with the body. Do these
   doors refuse it typed (as the trace forms refuse `Unevaluated`),
   which makes any reshape of a profile with a named `Boundary` piece
   refuse; or treat the step as one run whose members are checked at
   evaluation (N5 `Vanished`)?
2. **Where the hole's edge read sits** (blocks U2): in the loop
   (`LoopProgram` holding a read, a seat per loop), or in `DrawnOn`
   beside the traced faces (a seat per hole). Both persist.
3. **The arc at a tangent joint** (blocks U2). The lowering writes
   `arc_to(End { p })` after `.tangent()`, and the centre is derived from the inherited
   tangent and the end, not read off the edge's carrier. Is that the
   "ordinary arc piece" the ruling means, and is the derived centre
   checked against the carrier, or does it hold by construction (D1:
   one or the other, never both)? The other spelling is `arc_to(Center)`
   after `.tangent()`, which holds the carrier's centre and is checked
   against the inherited direction.
4. *Settled by U1:* a sweep stores a drawn tangent joint on the lateral
   edge it mints, at every lane.
5. **A hole named through a rim a keyway splits** (blocks U2 only if
   its first check fails): Ev's example has the elbow keyed through its
   bore; if the split rim's name refuses N5, the hole refuses instead.
6. **Click order** (blocks U3): if the program's loop order, not
   containment, decides the outer loop, the click needs a placement
   rule the ruling does not state.
7. **`Through` an edge of the outer loop**: read here as a typed
   refusal naming `Outer` (one spelling per act, `[one-way]`); confirm.

## Exit shape

U1 and U2 merged, and the click on VSEAM. The parent row closes with
the last of them. No exit criteria are set, so no walk is owed.

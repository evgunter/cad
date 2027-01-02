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
   closed): `LoopEntry::OfFace(Outline | Hole { edge })`, its
   read, its lowering at each lane, its typed refusals, and the names
   of the walls it sweeps (step id plus source edge).

3. **U3** `a-click-on-an-edge-of-the-sketched-face-writes-its-loop` (M,
   closed): a click on an edge of the face that a profile is drawn on adds
   the edge's loop to the profile.

Off this slate, open since U2: the Python spelling, on PYDOOR
(`a-faces-loop-has-no-python-spelling`, P2, E). The parent row closed with U3.

## What runs beside it

- **The elbow's two kernel refusals are closed** (LATHE's revolve on
  one side of its axis, HELDRECORDS's union of pipe and elbow), and U2's
  row says which poses unite.
- **An ellipse edge has a profile spelling now** (`ellipse`, and
  `ellipse_to` for an arc), so U2 lowers one, and does not refuse it.
- **What a name denotes when its edge is divided is moving**
  (REFS and BORDERS, PRs 10510 and 11176). U2's hole read meets it at a rim that
  a keyway splits: first check 1 is measured on today's main.
- **What U2's lowering writes at a tangent joint:** `Step::Tangent`, then
  `Step::LineTo` or `Step::ArcTo(Center)`. SELFREF adds document reads to
  the same resolve hop and is told of it.
- **Re-baselines U2 will meet:** `circle-lowers-to-one-segment`
  (PROFILE, parked) turns a pipe's two-arc rim into one closed edge.
  U2's lowering then writes one `circle` where it wrote two arcs, and
  the source-edge names inside its piece names move with the rim's.

## Open questions

U2's row ("The design") answers what was asked here of the static doors, the
hole's read, the arc after a smooth joint, the keyed rim, and `Through` an
edge of the outline. The click's order needs no rule: validation reads which
loops bound a region off containment (`nest`,
`crates/profile/src/structure.rs`).

## Exit shape

U1, U2 and U3 merged. The parent row closes with the last of them. No exit criteria are set, so no walk is owed.

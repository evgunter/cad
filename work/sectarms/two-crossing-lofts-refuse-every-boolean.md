---
id: two-crossing-lofts-refuse-every-boolean
kind: issue
title: Two lofted bodies whose spline walls cross refuse every boolean: the join has no frame for a spline pair
status: open
opened: 2026-12-24
priority: P0
cost: H
branch: sectarms/two-spline-faces-one-surface
---

Two lofted cylinders crossing (two poses), a lofted cylinder through a
barrel, a barrel into a barrel (two poses) and a prism across a prism, under
union, subtract and intersect: 18 of 18 refuse on main `49fc53cc56` at 1e-9,
each with

```
GermFrameUnsupported { a_kind: Nurbs, b_kind: Nurbs, .. }
```

Joining two curved parts is everyday authoring, so the row is P0.

## Where it stops

- The glue door reads no pair of two spline walls: `pair_section::builds`
  answers false for it (`crates/geom-brep/src/pair_section.rs`), so the
  section table holds none (`glue::section_door`,
  `crates/topo/src/boolean/glue.rs`).
- A germ inside a face of each solid then falls to the straight-chord test
  (`join::face_pair_straight`, `crates/topo/src/boolean/join.rs`), which has
  no arm for the pair and refuses.
- The pair's whole reading certifies every branch, and carries each on its
  cells since 2026-12-25 (`ClassCarrier::Fitted`,
  `crates/geom-brep/src/pair_section/cells.rs`, the code a spline wall's
  section against an implicit partner is carried by). The interior-loop
  guard is still its only reader.

## The stops behind it

Traced on main `51bf6355a1` at 1e-9, 1e-6 and 1.37e-12, stepping past each
in a scratch build that is not on any branch.

1. **No carried section** (above).
2. **The guard refuses a held pair.** The section table is keyed by the
   surfaces, and the rows and corners two walls share are known per face
   pair, so `ops::pair_verdict` (`crates/topo/src/boolean/ops.rs`) refuses
   `ClassificationInvariant` when the table holds a spline pair.
3. **A held side is read as wide as its wall.** `ssi::enclose`'s `inside`
   (`crates/geom-brep/src/ssi/enclose.rs`) leaves a window of zero width
   uncut, so a side's derivative is hulled over the whole span, no root on
   it isolates, and a clean crossing refuses `PairTangency::Boundary`. Seen
   on the tilted barrel pair and the prism pair, at every ε. The guard's
   own reading meets it on main.
4. **A crossing on a side of each wall at once refuses**
   `PairTangency::Boundary`: no face of the product isolates it. Two equal
   sketch planes put the walls' bottom rims in one plane, so two lofts drawn
   on one plane refuse (three poses of three, at 1e-9), and so does a pipe
   drilled square through a pipe with their seams in line (at every ε).
   What is behind it is below.
5. **A tube box cut through its own edge.** Two charts that run at one rate
   along the section get boxes with equal pads, so the section leaves each
   box through the edge of two of its faces, and the at-rest certificate
   refuses `TubeNotOneArc`. Seen on the shifted barrel pair at 1.37e-12
   only, among the poses that do not meet at 4. The same refusal stands at
   1e-9 on a plainer pair, whose cause is not traced yet: the carry rows'
   bulged wall (`y = 1.15 − 0.15·(z − 1)²`) against a flat sheet leaning
   by 5e-4 along `x`. At height 1.145 it refuses in both orders, and at
   1.148785 with the sheet first. Both read at 1e-6 and at 1.37e-12.

### Behind stop 4

Stepped past in the scratch build at 1e-9 by handing the meeting to the
boundary pass as a shared corner is, its cell read by the section's
direction in the two held coordinates alone (the free ones may turn there:
on the square drill the section runs level at the seams).

- **The branch's own certificate refuses the end**
  (`Shortfall::EndOnSides`, `crates/geom-brep/src/ssi/four.rs`): its walk
  of the end box meets the same root on two sides at once. It needs the
  same meeting, with the same cell. Unequal pads (stop 5) were stepped past
  with it, since two upright walls run at one rate.
- With both past, **the square drill builds** under all three operations
  and the results add up. **Two lofted cylinders on one plane** build as a
  union and a subtract at the closed form (7.6619759 against 7.6619755, and
  4.5832149 against 4.5832147), and the other two pairs as a subtract.
- **Their intersections, and one union, refuse
  `CarryRefused { DivisionUnread }`** (`Interior::chords`,
  `crates/topo/src/boolean/ops.rs`): whether a rim of the shared plane's cap
  and the section edge laid on it run one path does not read
  (`census::edges_are_one_path`), so the record of the glued caps is not
  carried.
- **The union of cylinders of two heights refuses `RingIslandUnread`**,
  which is `re-homing-a-ring-on-a-spline-wall-refuses-where-the-new-face-holds-a-rim-edge`
  by its text (not checked at the site).

At 1e-6 three of those poses refuse in the crossing stage, before any
section is asked: the tilted cylinder pair (`CurvedSectorSideUnsupported`,
margin 2.8e-7), a shallow graze-through (`PierceCurvature`, 6.0e-6) and a
rod near a barrel's rim (`VertexOnFace`, 7.5e-6). The last two are in the
band.

With 1 to 3 stepped past, 20 crossing poses build under union, intersect and
subtract at 1e-9, the six reported ones among them. Eleven intersections
agree with a sampled volume to within its spread (at most 3e-4 of the
volume), and at every ε the results add up to the operands within their
stated pads. No row pins any of this yet.

## Read 2026-12-26 (nothing run)

Which of the five stops still stand in the code? Read for 1 and 3 only.

- **Stop 3 looks fixed here.** `inside` (`crates/geom-brep/src/ssi/enclose.rs`)
  now takes a window of no width as a part of the span (`lo == hi && a == b`),
  and its doc says so. The refusal `PairTangency::Boundary` on the tilted
  barrels and the prisms is likely gone with it; a run has to say.
- **Stop 1 stands.** `pair_section::builds` is
  `serves(a, b) || arm(a, b) == Arm::SplineImplicit`, whose doc says that two
  spline walls are not among them, and `spline_pair.rs` still returns
  `ClassCarrier::Unminted(NoCarrier::SplinePairWhole)`.
- **Stop 2 stands, in another function.** The `ClassificationInvariant` for a
  held spline pair is in `surfaces_verdict` (`crates/topo/src/boolean/ops.rs`),
  which `pair_verdict` calls. Its reason is that the shared rows are found per
  face pair (`spline_known::shared`), so carrying stop 1's section in the
  table meets it at once.

## Stop 4, measured on the search alone (2026-12-26)

Two half-round walls crossing at 90°, 60° and 25°, radii 0.3 to 0.95 against
1, all standing on one plane (`Section::all`, 1e-9): 12 of 12 refuse
`PairBoundaryUnresolved` in every placement. With the second raised by 0.07
all 12 read, as drawn and turned.

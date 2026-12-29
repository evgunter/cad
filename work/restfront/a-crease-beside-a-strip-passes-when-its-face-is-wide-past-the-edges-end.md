---
id: a-crease-beside-a-strip-passes-when-its-face-is-wide-past-the-edges-end
kind: issue
title: Check 4 passes a crease that a slide within the band takes off its face, where the face is a strip beside the edge and wide elsewhere
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What it still asks

Where the normals agree, as in all three bodies below, the edge is legal at
any width (`crates/topo/README.md`, "How the wedge at an edge is read"), so
tier 3 has nothing to ask of it. What is left is

- **a reader that needs the class**, a fillet or the split below: it is told
  a crease that a move within the band takes off its strip;
- **a blade or a slit**, whose thickness is read over the shorter face's run,
  and by how far each face gets from the other's surface anywhere. Neither
  says that both faces are there at one place, so two that are wide only
  where the other is not are read as thick.

## Finding

Raised by both reviewers of PR 10099. `R` is how far the shorter face
gets from the edge's line anywhere, so a face wide past the edge's
end answers for a strip beside it. Main did the same.

`wedge` = extrude (-1,0), (0,0), (1,5e-5), (1,1), (-1,1) by 1;
`l` = wedge minus the brick x 1e-7..2, y -1..2, z 0.1..2;
`l2` = l minus the brick x -2..0, y -1..2, z -1..0.1. All of l2's edge
lies beside a strip 1e-7 wide at slope 5e-5. All three finish at ε 1e-9.

**It is no crease by the README's principle** ("no move within the band
could take the edge off either face"). Lowering the wall by δ slides the
edge by δ/sin θ, 2e-5 for δ = 1e-9. Rebuilt with the wall 1e-9 lower, l2
has no edge there at all; l keeps a tenth of its edge; an ordinary crease
keeps all of it. An arc wall (r 0.5, 1e-3 off tangent, strip 2e-7) does
the same.

**No wrong answer was found**, so this is no P0: volumes and `check_mesh`
are right. But the body does not survive a cut. `split` at z = 0.3
refuses it (`ResultNotAtRest`, a parting of 5e-12), and so does a union
with a brick under the floor. For the arc wall that union says
`JoinDesync`, "a site lies on no component of its section": not checked
on main, and not a refusal that a caller can act on.

## What was tried

`restfront/meter-run-probe` (`METER_RUN`) reads the run straight across
the edge at stations. It refuses l2, and real bodies with it: a 1 mm edge
between two faces 10 m long that lean 17° over it (`contact9_side_codes`)
reads 1.7e-10 straight across, and a slide of 1e-9 leaves both faces
there, 2 cm along. It also read about 0 beside a coincident twin edge,
and lost its bound in boxes.

## Wanted

**`R` is the farthest from the edge's line at which both faces are still
there at one place along it**, that place being past the edge's end or
not. It is the README's "room that both have", and says when the slid
edge survives. By hand: `contact9`'s faces lean together and stay a
crease; l2 refuses, and so does the body where each face is wide only
beside the other's strip; an acute corner and l pass, since part of the
edge survives. The bound from above has to bound the same quantity.
Measure before building: the suites' moved verdicts, the certified leaves
of `demo-tour certified`, and its time beside main's.

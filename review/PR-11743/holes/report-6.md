# PR 11743: a touch farther than a crossing, as the moved corner reads it

Read at `3aaa3c8d6a`; run at `b3818741ae`, whose `topo` is the same. The question:
does a moved corner depend on the old answer "free" there, and is the root the right
place?

**Verdict: keep the rule for both readers.** The changed test is right. I found no
place where the moved corner needed "free", and in one it did harm: a good move was
refused. Confidence high where one or two planes move, medium where three do.

## Who asks

- **A corner that travels** along a held edge, or along the curve that two planes
  sweep (`Sought::Along`): no change. Its walk stops at the first root, and a touch
  past that was off the walk already.
- **A new section, read where it passes the corner** (`replace_face.rs`,
  `Sought::Beside`): this is the one reader in the kernel that the rule changes.
  `root_along` itself is called by import alone.

## What "free" did there

- **A section made anew** was passed over, and the corner stood on its other
  candidates.
- **A section carried along with the plane** was not passed over: a graze refuses the
  corner.

## Whether the root is the right one

- Held edges are read first. Once one of them, or the two planes' path, has put the
  corner somewhere, the section is asked at that place. The nearest crossing is then
  the corner's. If the corner stands on the touch itself, the touch is nearer and
  still answers `Graze`.
- Every candidate is then held to every other within ε, so beside another candidate a
  crossing on a wrong branch refuses and does not move the vertex.
- **What is left:** where nothing has placed the corner first (three planes moving at
  it, say), the section is asked at the old corner's place, and the nearest crossing
  could be another branch's. That is so today for any section without a touch. I read
  this case and did not run it.

## Run

A loft with one spline wall of two humps, under a sloping roof. Its end face moves to
where the new section crosses the roof at the corner and just touches it on the other
hump, which the body does not reach (`round-6/touch.rs`, the rule switched by
`switch.patch`).

| pose | old rule | new rule |
|---|---|---|
| the end moves, in or out (2) | refused, `Graze` | moves |
| the end and the roof move together (2) | refused, `Graze` | moves |
| the corners lie nearer the second hump, which is out of the body (4) | moves | the same corners to the last digit |
| the body has both humps, and the roof touches one (4) | refused | refused |

In the first row the section's root is within 1e-12 of the place that the held edge
gave, in the parameter, and the corners agree with those of the body cut at the moved
plane. The old refusal named a touch that is no part of the body.

## Import's door (NOTE, by reading)

`root_read` has no say on how far a root is. Where the printed point is within u of
the surface, its crossing is farther off than u (a shallow one), and a touch is
farther still, main left the vertex free and now it is offered that root. The same
file without the touch gets that root on main too. None of my files does this. In the
test the printed point is 0.025 m off the plane, so no valid file prints it.

## Not run

The suites, and a pose with three moving planes. I did not count how often the rule
fires in the tree's own tests.

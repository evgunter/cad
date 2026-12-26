---
id: a-round-rim-and-the-upright-edge-at-its-end-meet-in-no-mitre
kind: issue
title: blend: a round rim and the upright edge at its end, requested without the rim's other neighbour, refuse: the face they share is curved
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-round-rim-ends-at-no-mitre-and-no-patch]
---

On a half-disc plate, the arc of the top rim and the upright edge at its
end, requested without the straight edge of the rim, refuse `ChainNotG1`
for a fillet: a definite turn between a round link and a ruled one. (The
chamfer refuses earlier, since a cylinder and a plane along its ruling have
no strip.) A person meets this when they round the outside of the curved
wall and leave the flat one's edge sharp.

The face the two edges share is the cylinder wall, so this is not the
corner of `crates/sweep/src/blend/seam.rs`, whose shared face is a plane
that both bands touch at one height. The two bands are a torus and a
cylinder about axes square to each other, both resting on the round wall
from inside, and their seam is a space curve of another family.
`battery::turns_built` is where the turn is refused.

## Read 2026-12-26 (nothing run)

What `battery::turns_built` tests first: each link must be plane–plane or have
a coaxial arm, and the upright edge's ruled link is neither, so it answers
`false` before it reads the shared face. Its test that the shared face is a
`Surface::Plane` comes after and would refuse this pair as well. So admitting
this turn takes both tests, the arm's kind and the shared face's surface.

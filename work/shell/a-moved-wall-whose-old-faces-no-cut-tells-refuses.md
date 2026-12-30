---
id: a-moved-wall-whose-old-faces-no-cut-tells-refuses
kind: issue
title: A moved round wall refuses where neither its cuts nor the places read say what a part of it is of
status: open
opened: 2026-12-30
priority: P3
cost: M
---

An offset door that lays a round wall's straight cuts again
(`crates/topo/src/cuts.rs`) says of each part of the moved wall which old faces
it is of. It reads that off the cuts that are laid beside the part, and off the
old faces that points along its rims lie over. Where the two do not tell, it
refuses `CutTrouble::WhichFace`: every cut beside a part is used up and no point
read says which old face is left there, or two rims cover the cuts of an old face
that no point read lies over.

No body is known that reaches it. On a wall that goes all the way round, a line of
cuts runs from rim to rim and some of it is always laid. That leaves a wall that
does not go round, with a cut that it does not need, and `finish` and the STEP
reader both join such a cut away first.

The places can be read over the part's area and not along its rims alone.

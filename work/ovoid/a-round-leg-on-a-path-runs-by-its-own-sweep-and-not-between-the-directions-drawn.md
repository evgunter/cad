---
id: a-round-leg-on-a-path-runs-by-its-own-sweep-and-not-between-the-directions-drawn
kind: issue
title: A round leg on a path runs by its circle's own sweep, where a checked arc runs between the directions drawn
status: open
opened: 2026-12-26
priority: P3
cost: E
---


A path's arc whose tangents were checked against the directions it is held to
runs as a turn between those directions (`Course::of`,
`crates/profile/src/path/open.rs`), so the legs after it start where the
drawing points them. A nearly round ellipse arc that a circle's arc stands in
for (`PlanarChain::legs_in_form`) runs by that arc's own sweep, which ends off
the drawn direction by up to `g/r`. `PlanarChain::strays` counts what that
moves, and the ellipse arc stays, so the path refuses, where a run after it or
a wide section takes it past ε.

Held to the drawn directions as a checked arc is, the frame after the leg
would have no turn left, and only the miss at the leg's end would move what
follows. More such paths would then sweep. To look at: whether `strays` is
then the miss alone, and which rows of `crates/profile/tests/round_leg.rs` and
`crates/editor-core/tests/a_document_sweeps_along_its_path.rs` hold the
present refusals. It is by inspection and has not been tried.

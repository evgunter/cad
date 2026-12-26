---
id: a-frame-built-from-corner-reads-where-a-datum-reads-naturally
kind: issue
title: The die builds its cube's own frame from a corner read and slides (corner_frame + moved_frame) where a datum is the natural spelling
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Found reviewing PR 8979, which turned the bracket's trim plane from a corner read into a `Node::Datum` (`demos/tour/src/bracket.rs`, `trimmed_and_broken`).

## What

The die sets up its cube's own frame by reading a corner of the cube
(`corner_frame`, called `own` in `demos/tour/src/diefillet.rs`), and each
pip's pole is a `moved_frame` of it that `world::on_axis` reads. A person
would set that frame up as a datum (`Node::datum(<the construction>,
<values on its space's axes>)`, D10 `[placement.datums]`) and read a role
off it. The corner read makes the frame depend on which vertex sits
where, and it is a long way round to state a position that the author
already knows in the space's coordinates.

Decide whether a datum reads more naturally there. If the frame really is
"wherever this corner is", the read is right and stays. If it is a
position in the space's coordinates, it becomes a datum, and the scene's
narration names it, as the bracket's does.

The Python mirror has the same idiom: `crates/pncad-py/tests`
(`test_placements.py` uses `doc.corner_frame` for the die's poles).
`review-probes/` is to be checked for it.

## What would close it

The die is converted, or recorded as a body-relative read that stays,
with the reason, and the Python mirror with it. A scene whose frames move
re-baselines under `[render]`.

## Done: the impeller (2026-12-26, PR 11446)

The impeller had two such frames, for its hub's axis and its blade's. Now
both parts are drawn about the axis that they share, the blade is seated
by a slide along the hub's `z`, and the ring turns about that space's own
axis (`RingAxis::Target(TargetAxis::Z)`), so it reads no frame and needs
no datum.

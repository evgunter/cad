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

Several tour scenes build a frame in a space by reading a body's corners and then sliding or turning the result. The idiom is `world::frame_on` (`demos/tour/src/world.rs`), which is `corner_frame` followed by `moved_frame`, or those two called directly. A person would set that frame up as a datum (`Node::datum(<the construction>, <values on its space's axes>)`, D10 `[placement.datums]`) and read a role off it. The corner read makes the frame depend on which vertex sits where, and it is a long way round to state a position the author already knows in the space's coordinates.

Sites, as of PR 8979's merge base:

- `demos/tour/src/impeller.rs`, the hub's axis (`let axis = …`): a frame read off the hub's corners at `hub_corner(0)` / `hub_corner(HUB_FACETS / 2)`, slid `HUB_R` along its `x` onto the hub's centre, read through `PoseRole::Z`.
- `demos/tour/src/impeller.rs`, the blade's axis (`let on = …`): a frame read off the blade's root edge, slid `BLADE_T` and `BLADE_R0` onto the same centre.
- `demos/tour/src/diefillet.rs`, the pip poles (`let own = corner_frame(…)`): the cube's frame read off its origin corner, and each pip's pole a `moved_frame` of it that `world::on_axis` reads.

For each site, decide whether a datum in the construction's space reads more naturally than the corner read. If the frame really is "wherever this corner is", the read is right and stays. If it is a position in the space's coordinates, it becomes a datum. Where a datum is the spelling, the scene's narration names it, as the bracket's does.

Also check `crates/pncad-py/tests` (`test_placements.py` uses `doc.corner_frame` for the die's poles) and `review-probes/` for the same idiom: the bindings' tests are the Python mirror of the tour.

## What would close it

Each site above is either converted or recorded as a body-relative read that stays, with the reason. A scene whose frames move re-baselines under `[render]`.

## The impeller's two sites (2026-12-26, PR 11446)

Converted, and to no datum: both parts are drawn about the axis that they
share, so the blade is seated by a slide along the hub's `z` and the ring
turns about that space's own axis (`RingAxis::Target(TargetAxis::Z)`). No
frame is read at all. `world::frame_on` had no other caller and is gone.

The die's pip poles are what is left here (`demos/tour/src/diefillet.rs`),
with the Python mirror and `review-probes/`.

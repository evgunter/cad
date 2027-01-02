---
id: a-used-profiles-outline-is-drawn-over-the-finished-part
kind: issue
title: a profile's outline stays drawn on the part built from it, so after a fillet its square corners stick out past the rounded body like edges of the part
status: closed
opened: 2026-12-28
closed: 2027-01-02
pr: PRNUM
branch: ux/a-read-profile-leaves-the-picture
priority: P3
cost: M
design: true
---


Found by the daily UX drive of 2026-12-28 (an open box: a 60 × 40 mm rectangle extruded 25 mm, shelled 2 mm open at the top, its vertical outer edges filleted 3 mm), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `0f3f16624b`.

## Finding

The rectangle that the box was extruded from stays drawn as a bright
outline on the box's bottom edge through every later step. Before the
fillet it lies on the box's edges and reads as a highlight. After
**Commit blend** with three vertical edges picked and `radius = 3 mm`,
its four corners are still square, so at each rounded corner a green
right angle stands 3 mm outside the body, drawn like an edge the part
has. The same outline was drawn on the hex standoff, the L-bracket and
the bushing in earlier drives, with nothing that says what it is.

Ev ruled on 2026-11-22 that every body is shown except an intermediate
one and that the View pane can show or hide any profile's outline
(`crates/viewer/README.md`, *What the picture shows*); the ruling does not
say whether a profile that a body is built from shows by default. Design:
whether a profile read by a feature that has a value is drawn only while it
is selected or edited, as an intermediate body is hidden, or drawn in a
way that cannot be taken for an edge.

Filed by the daily UX drive.

On the keyed shaft of 2026-12-29 the keyway's rectangle, drawn half past
the shaft's rim, stays drawn after the cut as a box floating beside the
shaft's end.

## Closed (2027-01-02, PR PRNUM)

Ev settled the design in chat on 2026-12-29 (recorded in
`a-profile-stays-drawn-after-something-reads-it`): a profile that
something reads leaves the picture by default, as a body does, and its
View toggle brings it back. The same PR does it, so the extruded box's
rectangle, the keyway's rectangle and the like are no longer drawn over
the part built from them.


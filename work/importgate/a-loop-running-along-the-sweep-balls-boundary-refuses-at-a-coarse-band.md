---
id: a-loop-running-along-the-sweep-balls-boundary-refuses-at-a-coarse-band
kind: issue
title: import: a small hole's edge refuses where its loop runs within the band along the boundary of the ball the importer hands the ruling sweep
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by `importgate/curved-rings` (2026-12-24). The ruling sweep cuts a
loop where it crosses a ball, and `step-import`'s `swept_region` chooses the
ball: the edge's own, widened by an eighth. Where the loop runs nearly along
that ball's boundary, its meetings stay in the band for a whole cell of the
turn, every angle `Sweeper::cut_at` offers is in the band, and the leaves
never decide (`ruling_cut`). The number the refusal reports is then the
band's edge again, though named `Reading::EdgeSection`.

Measured on `odri/motor_antigravity_4004_custom_shaft.step` (wild corpus), a
hole of radius 0.1 mm through a wall of radius 1.995 mm. Its edge `#33`
imports at ε 1e-9 and 1e-12, and refuses at 1e-7 and 1e-6
(`tier_gate.rs`, `EPS_ROWS`), where the hole is a thousand and a hundred
bands across. At 1e-7 the widened ball's radius is 130.448 µm, and the
loop's distances from its centre at three first cuts in a row are 127.789,
129.683 and 134.198 µm, against an escalation edge of 1 µm.

Tried, and not enough: dropping such a cut, as `Sweeper::tiled` drops one
the discriminant does not decide at. At 1e-6 the sweep then passes and the
march refuses (whether the branch has left the domain's slab is undecided);
at 1e-7 the leaf's own halving lands in the same stretch.

The ball is the importer's choice and no reading of the file, so another
radius would do. Trying radii until one passes needs an argument that no
pose reading, which the ball also levers, is decided by the choice.

## Done when

The file imports at ε 1e-7 and 1e-6, or the refusal says what is undecided
without reporting the band's edge as a distance.

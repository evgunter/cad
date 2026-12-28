---
id: an-elliptic-wall-that-a-ball-or-a-ring-touches-has-no-named-touch
kind: issue
title: A ball, a ring or a cone that touches an elliptic wall, or comes near it, refuses in a wide gap
status: open
opened: 2026-12-28
priority: P1
cost: H
---

Cut from `an-elliptic-cylinder-has-no-section-with-a-curved-surface` on
2026-12-28. **P1**: a ball or a ring drawn to touch a leaned post is an ordinary
drawing, and the two refuse at the touch and in a gap about it that can be seen.

A ball and a ring against an elliptic wall are marched over the ball that holds
them (`EllipticMarchedPose`,
`crates/geom-brep/src/pair_section/elliptic_marched.rs`), and a touch of the two
has no name, where a round wall's is read ahead of the march. The wall's rulings
against a sphere are a quadratic whose discriminant is a trigonometric polynomial
of degree two in the wall's angle, where a round wall's is of degree one, so its
double roots are the touches.

**How near a touch each refuses**, at ε 1e-9, on a wall of semi-axes 0.5 and 0.3
beside the round wall of the same half-width there: the gaps either side of the
touch, in metres, up to which the pair has no answer, of those tried: each decade
from 1e-9 to 1e-2, with 3 of each from 1e-6 up for the ball and the ring, and 2, 3,
5 and 7 of 1e-8 for the cone.

| partner | elliptic, let in | elliptic, clear | round, let in | round, clear |
|---|---|---|---|---|
| ball of 0.1, flat side or sharp end | to 1e-5 | to 1e-5 | to 1e-8 | to 1e-8 |
| ball of 0.1, inside | to 3e-6 | to 1e-5 | to 1e-8 | to 1e-9 |
| ring of 0.4 and 0.2, tube on the sharp end | to 3e-4 | to 3e-5 | to 3e-4 | to 1e-8 |
| cone of 0.08 rad, grazing from outside | to 3e-8 | to 2e-8 | to 1e-8 | to 1e-8 |
| cone of 0.08 rad, crossing from inside | to 2e-8 | to 3e-8 | to 1e-8 | to 1e-8 |

The march's accounting spends the budget (`SSI_MAX_CELLS`, 200 000), and not its
seeding, which reads 7000 cells at the most. It has to part the two
surfaces, or show each cell in a found tube, all over the patch where they run
side by side, in cells about as wide as the gap: about `1/gap` of them, for the
ball 2700 at 1e-3, 30 000 at 1e-4 and 100 000 at 3e-5. A ring let into a round
wall is marched so too, and refuses as widely; the pairs that answer nearer are
the ones whose pose is decided ahead. The cone's sweep runs out of its own cells
(`ruling_cells`).

## Done when

A ball and a ring that touch the wall, from outside and from inside, are named as
a touch, and each refuses in no wider a gap than its round twin.

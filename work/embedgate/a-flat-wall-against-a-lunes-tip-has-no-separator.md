---
id: a-flat-wall-against-a-lunes-tip-has-no-separator
kind: issue
title: A flat wall that ends on a lune's hinge line is parted from the lune's wall by no separator at the tip, so a lune over a slab spends the pair budget
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: E
branch: embedgate/fan-separator
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---

## Finding

`mesh` `trimmed::collapsed_rows::the_class` lofts eleven bodies whose
walls have a collapsed side. On `embedgate/merge-main-3` the at-rest gate
finds ten of them embedded and refuses one, "lune, last slab": a straight
slab with a lune on its top face, whose finish spends `Budget { Pairs }`
between the slab's flat wall `3v1` and the lune's curved wall `5v1`. The
body is valid. Main never asks the question of it.

**Where the walk stops.** The two walls share the two ends of the lune's
hinge line and nothing else. Every cell still held at the stop is at one of
those two vertices, at any size: the flat wall presented as its corner
there, the lune's wall as its collapsed side. Both are read, and no
separator parts them.

**Why.** At a vertex shared alone, `injective::planes_through` parted two
corners by the plane leaning furthest from all their rays, and anything else
by the plane square to the difference of the two faces' middle headings. The
hinge line is a ray of the flat wall's corner, and every ray of the lune's
fan leaves it at one angle, so that difference is square to the hinge line
for this fan, and for the part of it in every
smaller cell. The wall's rate along the hinge line is then zero, and the
plane signs nothing at any depth. Planes that part the two at first order do
exist.

## Fix

A collapsed side at the vertex is a fan of rays. `injective::fan_apart`
offers a second plane there, leaning furthest from the fan's two end rays
and the partner's, by the rule two corners already use. It chooses a
direction and decides nothing: `sign_on` reads each face's side of it.

With it the body is embedded, in 155 to 206 splits over five poses.

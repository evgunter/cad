---
id: a-turned-transversal-rim-certifies-at-1e-10-and-refuses-at-1e-12
kind: issue
title: A turned rim that crosses its wall at a shallow slope certifies at 1e-10 and refuses at 1e-12
status: closed
opened: 2026-12-24
closed: 2026-12-24
cost: M
priority: P2
---

Found by PR 10021's review.

## What happens

A quarter rim beside a sphere or a cone, its spline wall crossing the
partner along it at a slope that falls to about 4e-5 at the start: the
tangency would be 0.3 mm off the rim's end. The arc is transversal
throughout. With the pair turned off the axes it certifies at ε 1e-10 and
refuses at 1e-12, `PlaneNurbs(TubeNotOneArc)`, after 20 to 40 s. At rest the
sphere certifies at 1e-12 and the cone refuses there too.

The pose is `read(&rim, off_the_start(3e-4), &by)` in
`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`, and
`a_turned_rim_whose_node_is_past_its_start_certifies` pins the refusal at
1e-12.

Main refuses it at `c060071bba` and `a60951674`, before PR 10021 (measured
2026-12-24).

The likely cause, not measured on this pose, is the one in
`sectarms/a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12`:
where the slope is that small, rounding over the sine is wider than ε. A
turned pair's rim rounds more than one on the axes.

## What would close it

The pose certifies at 1e-12, turned as at rest, or the refusal says that
the arithmetic cannot place the section within ε, and soon.

## What closed it

The rim is the wall's own row and lies within ε of the partner, so it is the
edge (C2's rule for a row, PR 9975, built by PR 10054): the section is no
longer placed beside it by a quotient over the sine. The sphere and the cone
certify at 1e-6, 1e-9 and 1e-12, turned and at rest, and the row above pins
that.

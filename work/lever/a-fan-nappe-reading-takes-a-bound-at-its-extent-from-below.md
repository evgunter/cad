---
id: a-fan-nappe-reading-takes-a-bound-at-its-extent-from-below
kind: issue
title: A cone apex's nappe readings take a bound at its extent from below (BoundSupport::point)
status: open
opened: 2026-12-19
priority: P2
cost: M
---



Found by `the-booleans-cones-take-the-direction-picture` while sweeping for the Boolean's readers that fix a bound as a point at one lever. That unit takes the gathered cone off `BoundSupport::point`. Two readers at a cone's apex still read a bound through it. Neither is a cone of the link, and both are bound-side readings of the kind part B converts (`the-bound-side-reading-takes-the-departure-record`):

- `boolean::fan::face_side_code` (`crates/topo/src/boolean/fan.rs`, `let q = reach.point(apex.apex(), dir)`): a bound's side of a fan sector's nappe. It is read off `nappe_offset` at the bound's point, which sits at a curved edge's extent from below (`BoundSupport::Conic`'s `extent`) or a divider's arm. It decides a sign (`bool_fan_side`) and acts on its Zero (`SideCode::On`) at that one length.
- `boolean::vtxfac::cone_classes`' nappe path (`crates/topo/src/boolean/vtxfac.rs`, `.map(|&(he, dir, reach)| (he, reach.point(p, dir)))` into `boolean::fan::nappe_classes`): a vertex's edges against a partner that is one cone's whole turn, each edge as its point at its extent from below.

The nappe is homogeneous about its apex, so a sign read on a ray is the same at every length (the docs of `face_side_code` say so). What the length changes is the size of the reading against the band: a Zero read at the extent from below can be definite at the reach from above. Both readers want the bound's reach at both bounds, which `BoundSupport::Conic` now carries (`reach`), read through the both-bounds agreement.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

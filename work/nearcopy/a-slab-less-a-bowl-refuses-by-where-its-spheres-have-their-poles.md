---
id: a-slab-less-a-bowl-refuses-by-where-its-spheres-have-their-poles
kind: issue
title: A slab less a bowl whose rim lies in its top builds or refuses by where the bowl's spheres have their poles
status: open
opened: 2026-12-28
priority: P1
cost: M
---

Found beside `a-circle-alone-in-its-loop-is-parted-with-one-edge-left-out`, by run on main at
143a3f8b82d, `f64`, ε 1e-9. That row's change does not move any of these. No wrong body: each is a
refusal, of a plain cut that builds with the same shape poled another way.

**The pose.** A slab, `y` in [-2, 0.3], `x` and `z` in [-3, 3], less a bowl. The bowl is the unit
ball about the origin, cut off above `y` = 0.3, less a tool standing on the circle it is cut at
(radius `√0.91`):

- *a cone* with its apex at `y` = -0.2, or 0.1;
- *a second ball*, radius `√1.4` about (0, 1, 0).

The bowl's rim is sharp and lies in the slab's top. The slab is taken whole, or with two holes
along `y`: radius 0.2 about (2, 0.5) in (`x`, `z`), and radius 0.15 about the origin, through the
bowl.

| first ball poled on | tool | slab | `slab ∖ bowl` answers |
|---|---|---|---|
| (0.48, 0.6, 0.64) | either cone | whole or holed | `EdgeInFace { gap: Pocket }` |
| `y`, or (0.48, 0.6, 0.64) | ball poled on (0.48, 0.6, 0.64) | whole or holed | the same |
| `x` | ball poled on `x` | whole or holed | `ClassificationInvariant { "a contact record surviving into the result cites no decision" }` |
| `z` | ball poled on `x` | whole | the same |
| `z` | either cone | holed | `SectionInvariant { "no outer-loop point of a cylinder, sphere, cone, torus or spline face reads w…" }`, and so do the other five operations |
| `z` | ball poled on either | holed | the same |

Every other pose that was asked builds. The cones were asked turned 1 rad about `y` too: aslant
the answer is the same, and on `z` with the holes the turned bowl builds.

The second and the third name a fault of the kernel. `SectionInvariant` in these words is
`work/sect/a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord.md`'s
(not shown to be the same cause). `Pocket` says that both ends of an edge lie on
one hole of the face, which the parting would divide into a hole and a piece of face
(`crates/topo/src/boolean/slit.rs`); for a rim of several arcs that is the last of them. **None is
traced further.**

**Done when** each builds at the closed form of its twin, or is a row of its own with its cause.

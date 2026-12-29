---
id: a-shallow-overlap-on-a-cylinder-refuses-as-a-join-desync
kind: issue
title: A block sunk a few epsilon into a cylinder's side refuses as a join desync, the kernel's own fault by its words
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the body hunt of PR 11694, on main (2026-12-26). The answer is never a wrong
body. It is a refusal, in the words of a broken kernel:
`JoinDesync { what: "a site lies on no component of its section" }`
(`crates/geom-brep/src/pair_section.rs`).

## The pose

A cap 6 long whose top is an arc of radius `r`, and a block a metre wide and 2 long across it, its
flat foot sunk `d` under the arc and turned with it by `a / r` about the arc's centre. Unions, both
orders (they answer alike):

| ε | `r` | `a` | sunk by | answer |
|---|---|---|---|---|
| 1.37e-12 | 1 | 0.1 | 12 ε | `JoinDesync` |
| 1.37e-12 | 1 | 0.1 | 30 ε, 100 ε | `Escalated` |
| 1.37e-12 | 1 | 0.1 | 1e3 ε and more | builds |
| 1.37e-12 | 10 | 0.37 | 12 ε to 1e4 ε | `JoinDesync` |
| 1e-9 | 1, 10, 100 | 0.1 | 12 ε and more | builds |
| 1e-9 | 1e3 | 0.1 | 30 ε | `JoinDesync` |
| 1e-9 | 1e4 | 0.37 | 12 ε to 1e4 ε | `JoinDesync` |

At `a = 0` every depth builds.

## Why, by reading the figures (no trace taken)

The foot's plane cuts the wall along two rulings, at an angle of about `√(2d/r)`. A site there and
the section's own line are each rounded by about `u·r` across the wall, so they part along the plane
by `u·r / √(2d/r)`. That passes the band's escalation in the rows that refuse, and stays under it in
those that build: 2e-11 at the first row against 1.4e-11, and 2e-8 at the last against 1e-8.

So the site and the line are one place, read two ways, each as well as its numbers allow.

## The same at a pole of a ball or a spheroid

A slab square to the axis that takes a cap `h` high off a pole meets the wall
at a sine of `√(2h/r)`, `r` the radius of curvature there, and the site and the
rim part along the wall by the rounding of a height over that. Measured at ε
1.37e-12 on `(1, 1.1)`, over the south pole (PR 11789):

| `h` | answer | the gap read |
|---|---|---|
| 15 ε, 20 ε, 40 ε | `JoinDesync` | past 10 ε |
| 100 ε, 300 ε, 1e3 ε, 3e3 ε | `Escalated` | 12.8e-12, 7.4e-12, 4.0e-12, 2.3e-12 |
| 1e4 ε and more | builds | |

The gap goes as `1/√h`, as above. A plane that leaned by less than ε over the
section did the same at 1e-9, `lean · r` being its gap along the wall: that is
read now (`SectionPoseRead::PlaneSpheroidRim`), so what is left here is
rounding alone.

**Closes when** the site is read on the line it was made from, or the refusal says that the overlap is
too shallow for this size to be read, and not that the kernel is at fault.

---
id: a-row-of-a-union-cut-against-a-spline-wall-is-never-proven
kind: issue
title: The coincidence walk proves no row of a union cut against a loft's wall, since the symbolic replay has no march and refuses after building the loft
status: open
opened: 2026-12-26
priority: P2
---

The walk replays a union at `Sym<f64>`
(`crates/editor-core/src/coincide/replay.rs`). Where the union cuts a loft's
spline wall, the section of the pair wants a march, which that scalar has
none of: `SectionError::NoMarch { scalar: "symbolic" }`
(`crates/geom-brep/src/pair_section.rs`), carried as `GermSectionUnbuilt`.
The union refuses, so each of its rows is `unproven/Refused/Assert`,
whatever its cells are, and so is an at-rest row that reads a copy of it.
The `f64` evaluation builds all of them.

Seen in three documents (release, 4 cores):

| document | rows | the check |
|---|---|---|
| the tour's teapot, `demo_tour::teapot::gallery_document` | 8 of the joined union's | 27 s |
| the corpus's `loft_prism` standing on a wider block and unioned with it | 5 | 0.8 s |
| that union resting on a second block | the 5, and 1 at rest | 0.8 s |

So the wait buys nothing: the loft is built with symbols and the refusal
comes after it. The first two rows of the table are flat caps mated flush or
a spout joined to a pot, and the user is told `Assert` for all of them.

A row whose cells are two faces of the operands could perhaps be read off
the operands, as an at-rest row is read off its copies, with no union built.
Not studied.

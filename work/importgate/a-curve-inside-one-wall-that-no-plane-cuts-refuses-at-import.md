---
id: a-curve-inside-one-wall-that-no-plane-cuts-refuses-at-import
kind: issue
title: An edge inside one surface that is neither a generator of it nor its section by a plane refuses at import
status: open
opened: 2026-12-27
priority: P3
cost: M
---

What is left of
`an-ellipse-between-two-bands-of-one-wall-refuses-at-import`, which made the
plane sections of one round wall come back.

## What

An edge between two faces of one surface record is built in
`crates/step-import/src/build.rs` as a generator of the surface through a
built end (`deferred_carrier`), or else as the surface's section by a plane
through both ends, which leans as the printed curve does (`plane_section`).
Two kinds of such edge are neither, and refuse `NotYetSupported`:

- a curve that lies in no plane: a helix between two bands of a cylinder, or a
  marched intersection curve whose second wall a later cut or a merge took away;
- a plane section that the kernel builds in no closed form: a torus or a
  spheroid cut by a plane that holds no circle of it.

No body of ours in the draw of 2026-12-27 refuses so, and no file met yet
states one.

A spline that the file's band cannot tell from a straight one, and that is no
generator, refuses here too. That refusal is the file's precision and not a
missing construction.

## Done when

Such an edge is built as a curve of the one surface's chart, or a file or a
body of ours that has one is found and shows what form it needs.

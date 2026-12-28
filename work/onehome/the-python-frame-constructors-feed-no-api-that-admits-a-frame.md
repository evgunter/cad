---
id: the-python-frame-constructors-feed-no-api-that-admits-a-frame
kind: issue
title: pncad-py's Frame constructors build a frame no Python API consumes, and their docs promise an edit door that admits it
status: open
opened: 2026-11-10
priority: P3
---


Filed by PR 6717 (ONEHOME rigid-motion, fork 258's review).

`pncad.Frame` has three static constructors (`crates/pncad-py/src/py/place.rs:198`, `:213`, and the `turns` constructor below them): `translation`, `rotate_then_translate` and the fraction-of-a-turn form. Each builds a `geom_core::RigidMotion`, and no Python API takes one as an argument. The class is only ever returned, as a placement's pose read back (`crates/pncad-py/src/py/mate.rs:973`, `:1002`; `crates/pncad-py/src/py/value.rs:2414`).

The class's docs now say that no edit door takes a frame, and that the constructors build one to compare a read-back against (`crates/pncad-py/pncad.pyi`, `class Frame`).

What is owed (pncad-py's lane): decide whether a class that is only ever returned keeps its constructors for that comparison, or drops them and is read-only.

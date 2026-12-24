---
id: a-blend-along-a-general-spine-refuses
kind: issue
title: A blend along a spine that is neither a line nor a circle refuses SpineUnsupported
status: open
opened: 2026-12-23
priority: P3
cost: X
points: 24
refs: [m6-carried-items-register]
---

## What

C8 (`crates/geom-brep/README.md:623`). The rolling ball's surface along
any other spine is neither a torus nor a cylinder, so it needs an
approximating surface with a description of its own. O2 admits only an
offset's (`crates/geom-brep/README.md:865`). The refusal is
`crates/sweep/src/blend/mod.rs:2123`. `m6-carried-items-register`
re-banked it as gated on a consumer.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A fillet along such an edge is a fitted surface that states what it
approximates, certified as O3 asks.

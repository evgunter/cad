---
id: an-import-does-not-arrive-as-an-assembly-document
kind: issue
title: A STEP assembly imports as one multi-solid body and its placements, not as an assembly document
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

A8 (`crates/editor-core/ASSEMBLY.md:251`). Import returns the body and
one `PlacedInstance` per solid (`crates/step-import/src/lib.rs:308`).
Those carry the component, the occurrence and the transform, so nothing
has to be parsed again, but no door turns them into parts and
placements.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

One call turns an import into a document whose placements are the file's
occurrences.

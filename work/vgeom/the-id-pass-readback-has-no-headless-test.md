---
id: the-id-pass-readback-has-no-headless-test
kind: issue
title: The id pass's readback from the device has no headless test
status: open
opened: 2026-12-23
priority: P4
cost: M
---

## What

Disclosed at `crates/viewer/GUI-DESIGN.md:39`. CI paints frames on a
software adapter and reads them back. The id pass's readback
(`crates/viewer/src/idpass.rs:23`) is tested only on the faults that it
reports, and on no real frame.

The ray decides a pick and the id pass only checks it, so a fault here
costs a check and no answer, which is why this ranks below P1.

## Done when

A row draws the id pass on the software adapter and compares the entity
it reads back with the ray's.

---
id: an-offset-cannot-be-trimmed-or-solved-for-its-distance
kind: issue
title: An offset past the point of collapse cannot be trimmed, and an offset's distance cannot be solved for
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

Disclosed at `crates/geom-brep/README.md:840`. An offset that would
cross itself refuses before anything is made, where a trimmed one would
keep the part that does not. And the distance is always given, never
found from what the result must meet.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Each is built, or the page says that it is not wanted.

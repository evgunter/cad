---
id: prefer-the-authors-unit-over-metres
kind: issue
title: angles default to pi rad, and new values read in metres after the author has typed everything in mm
status: open
opened: 2026-12-10
priority: P2
cost: E
design: true
---

## Finding

The working notation starts as metres and `pi rad`
(`crates/viewer/src/prefs.rs:313`, `Notation::DEFAULT`). After typing
`80 mm`, `50 mm` and `10 mm` into a profile, the next extrude reads
`distance = 0.01 m`, the revolve's angles read `axis heading = 0.5
pi rad` and `revolve angle = 2 pi rad`, a refusal reads "0.05 m
apart", and a slot bound to a 100 mm variable reads `w = 0.1 m
computed`.

Few people think of a full turn as "2", and a part designed in mm
should read in mm.

## Fix

Degrees as the default angle unit; mm as the default length (or the
first length unit the author types becomes the working one); refusals
spelled in the working unit.

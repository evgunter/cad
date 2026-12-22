---
id: a-ball-centred-on-a-half-rods-end-refuses-where-the-flat-wall-meets-the-circle
kind: issue
title: A unit ball centred on a half rod's end refuses: the half rod's flat wall meets the glued circle at two points, and the glue door's crossing clause declines the circle
status: open
opened: 2026-12-02
priority: P3
cost: M
---


Found on PR 7987's review 3 (m1), a build lost on the branch, not a
regression against main (main refuses it).

## The pose

A unit ball centred on the end of a half rod: the rod's profile is the
half disc of radius 1 (`x ≥ 0`), extruded `z ∈ [−2, 0]`. The ball meets
the rod's curved wall along its equator's half and the end rim. It built
on the branch at `f3a63e209`. Since `1c79fd2f0` it refuses typed.

## Why

The rod's flat wall `x = 0` meets the glued circle at two points, the
ends of the half circle. Its edges there (the wall's rulings and the
end's straight edge) stand within reach of the circle, and the flat wall
is neither on the glued carrier nor ending on the circle along an edge
that rides it. So the glue door's crossing clause (`boolean/glue.rs`,
`decided_glue`) leaves the circle unglued, and the pair is met as on
main.

## Owed

Whether a face meeting the circle at isolated points, at the glued
face's own boundary, is one the census can confirm. If it is, widen the
clause's "faces the circle does not cut" for it, with a row. Review 3
ruled the exemption is not widened in PR 7987.

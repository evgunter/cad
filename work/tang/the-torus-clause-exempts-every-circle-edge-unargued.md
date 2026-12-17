---
id: the-torus-clause-exempts-every-circle-edge-unargued
kind: issue
title: The glue door's torus clause exempts every circle edge, off-axis ones included, on measurement alone
status: open
opened: 2026-12-02
priority: P3
cost: E
---


Found on PR 7987's review 3 (N2).

## What

The glue door's torus clause (`boolean/glue.rs`, `decided_glue`) leaves
a coaxial circle unglued where a torus face of the pair has an edge of
the other operand that is not a circle within reach of the torus's core.
It exempts every circle edge (`census::edge_is_circle`), coaxial or not.
That assumes the circle × torus doors read a circle within the band of a
torus to a typed answer, or record it, as the line × torus door does not
(`work/germ/the-line-torus-door-misses-silently-within-the-band.md`).
The assumption is measured, not argued. The upright hole across the
torus-on-plate circle, a circle off the torus's axis, answers typed
(`a_coaxial_kiss_along_a_circle::an_upright_hole_across_the_torus_circle_answers_typed_or_at_its_closed_form`),
and review 3's probes held, but no argument says an off-axis circle
within the band of a torus beside the glued circle is always recorded
or refused.

## Owed

The argument from the circle × torus root doors' contract (which decide
an in-band crossing count typed), or the exemption narrowed to circles
coaxial with the torus, with a row.

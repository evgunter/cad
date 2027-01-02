---
id: a-hole-labelled-outer-on-a-cone-cut-near-its-apex-is-called-an-inverted-wall
kind: issue
title: step-import calls a cone wall inverted where a hole in it is labelled its outer bound
status: closed
opened: 2027-01-02
priority: P3
cost: E
closed: 2027-01-02
pr: 12431
---

Found by the review of PR 11932, which brought it in.

A cone cut close by its apex, with a hole in its wall, whose file states the
hole `FACE_OUTER_BOUND` and the wall's edge to its apex nowhere, was refused as
"an ORIENTATION-INVERTED cone wall face". The wall is sound and the label is
wrong. The import did not read which bound is outer there, took the file's
word, and found a face that is everything outside the hole
(`everything_outside_its_bound`, `crates/step-import/src/normalize/singularity.rs`).

## Closed

The outer bound is read there now
([`a-cone-face-cut-just-past-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer`](a-cone-face-cut-just-past-its-apex-with-a-hole-refuses-where-no-bound-is-stated-outer.md)),
so the refusal is that the stated outer bound is not the one that the geometry
makes outer. Held by
`a_ringed_curved_face_reads_back::a_ringed_cone_wall_cut_by_its_apex_reads_back`.

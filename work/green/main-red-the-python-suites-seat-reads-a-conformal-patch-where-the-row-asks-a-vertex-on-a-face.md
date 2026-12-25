---
id: main-red-the-python-suites-seat-reads-a-conformal-patch-where-the-row-asks-a-vertex-on-a-face
kind: issue
title: "Main red: the Python suite's post on a slab reports a conformal patch, where the row asks for a vertex on a face"
status: open
opened: 2026-12-25
priority: P4
cost: E
---

`test_validate.TestTheRefusalsShape.test_two_distinct_arms_arrive_off_one_raise`
(`crates/pncad-py/tests/test_validate.py`) is red on main:
`'conformal_patch' != 'vertex_on_face'`, in the `unrecorded_contact` finding of a
cylinder that stands on a slab.

Seen on two hosted runs on the evening of 2026-12-25, whose own changes touch no
kernel code: PR 11196 (rustc 1.97.0) and PR 11223 (rustc 1.97.1). So the
compiler is not the cause. No merge was bisected. PR 10814 and PR 11042 changed
what the census finds and says that day, and are where to look first.

A flat disc on a flat top is a patch, so the new answer is probably the better
one, and the row's to follow. Whoever takes it checks that every finding of that
seat is still reported.

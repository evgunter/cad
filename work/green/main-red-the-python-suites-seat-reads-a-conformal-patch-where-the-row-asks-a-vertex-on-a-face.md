---
id: main-red-the-python-suites-seat-reads-a-conformal-patch-where-the-row-asks-a-vertex-on-a-face
kind: issue
title: "Main red: the Python suite's post on a slab reports a conformal patch, where the row asks for a vertex on a face"
status: closed
opened: 2026-12-25
closed: 2026-12-25
refs: [11106]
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

## Closed (2026-12-25)

PR 11106 moved it, and neither of the two named above. The seat's findings were
listed at `401da323c3` (PR 10814's merge) and at its first parent, at
`3d0e66187b` (before PR 11042), and on either side of PR 11106's merge
`d137d907ba`. There are six at each:

| Finding | Before PR 11106 | Since |
|---|---|---|
| unrecorded, a vertex of the rim on the slab's top | 2 | 2 |
| unrecorded, the two flat faces as a patch | 0 | 1 |
| undecided, two faces | 3 | 2 |
| undecided, the two solids | 1 | 1 |

So no finding was lost. The disc on the slab's top was an undecided pair, since
the region door does not read the disc's arc, and is now decided as a rest, by a
point inside both faces. That is the better answer, and the row asks for it: a
patch and a vertex on a face, both.

---
id: no-scene-has-a-screw-thread
kind: unit
title: No scene has a screw thread: a rod swept around its axis, or a thread turned down to a bolt's shank
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found 2027-01-02, while giving scenes to what landed in the last week of
2026. Since PR 10203's units, a document sweeps a tooth's outline around
an axis into a threaded rod (`ScrewStance::Around`), the sweep's axis is an
output that a mate can read (PR 11897), and a round bar about that axis
turns a thread down or bores it. The tour's one screw sweep is the spring
of `demos/tour/src/springs.rs`, which stands beside its axis
(`ScrewStance::Beside`).

**The natural part is a bolt and its nut**: a hexagonal head on a shank,
plain under the head and threaded to its end, the nut set on the sweep's
own axis, and both cut to one `VarDecl::Size`, as the holes of
`demos/tour/src/stool.rs` are. A thumbscrew or a levelling foot would do as
well, and the stool could take its screws from here.

`work/newverbs/a-thread-is-written-by-its-standard-size.md` is building the
call that threads a shank from a size. A scene written before it lands
writes the tooth and its clearance out by hand, and is then written again,
so this is better taken after it.

---
id: a-face-with-no-stored-rows-reads-its-carriers-whole-cover
kind: issue
title: A sphere, torus or spindle face whose boundary stores no chart rows yet reads its whole carrier as its cover, so a read made in the middle of an operation is loose
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by `boxes/one-chart-window`.

**What.** `cover::bounded_chart_window` reads the loops' stored lifts. A
face minted or cut in the middle of an operation has no rows until the
operation completes them, so its cover is the whole ball, tube or sheet.
A torus face has always read so. A sphere face used to decide its own
reading off the 3D edges at the band, so on these reads its cover got
looser when it moved to the one window.

**Measured.** On the sweep suite, 329 of about 97,000 sphere cover reads
lost a window, every one a rowless face: 288 in the partial revolve's
closing coplanar merge (`carrier_pair_decided` under `build_partial`,
where the cover is a lever) and 41 on a boolean's working copies
(`boxes::face_box`'s prune in `boolean_reduce`, and
`sectors::pair_sectors`). No verdict of the suite moved.

**The shape of a fix.** Either the operation completes its rows before it
reads a cover, or the window lifts an unrowed edge at the band as the
pcurve mint does, and widens by that band. The second gives the cover a
decision, and a refusal to answer for.

**A null strut has no row.** So a sphere face with one at a pole, whose
every other half-edge stores a row, reads its whole ball too: its loop has
no stored lift (`LiftGap`). The walk that read such a face before skipped
the strut's two halves. `sweep`'s `pole_slit_window` held that the slit's
window stays one turn wide across the strut, at both scalars; that variant
is gone with the walk. `a_null_strut_at_the_pole_leaves_the_decided_lift_standing`
(`topo::pcurves::pole_slit_tests`) holds the same of the lift decided at
the band, the second fix's reading, and no row reads a cover there.

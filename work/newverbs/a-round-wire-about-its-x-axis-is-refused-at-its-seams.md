---
id: a-round-wire-about-its-x-axis-is-refused-at-its-seams
kind: issue
title: A round wire swept along a screw about its x axis is mostly refused at its seams
status: open
opened: 2027-01-02
priority: P1
cost: M
---


A spring of round wire is the commonest spring. Swept along a screw about the
sketch's x axis it is mostly refused, by the finished body's check: "faces
meet badly at an edge (2): whether two faces meeting smoothly at an edge curve
apart there is undecided". About y it builds.

Found by the review of PR 12513 (probes in
`crates/viewer/src/app/drive/screws_probes.rs` on
`newverbs/review-viewer-screw-njpzul-probes`), at the default tolerance, with
the viewer's starting climb and 3 turns:

| section | about x, refused | about y, refused |
|---|---|---|
| circle | 16 of 25 | 0 of 25 |
| tube, a circle with a round hole | 19 of 25 | 0 of 25 |
| rectangle with two round holes | 3 of 25 | 0 of 25 |
| rectangle, square tube, triangle | 0 | 0 |

One that fails: a circle of radius 1.8 mm at (2.25, 2.8) mm, 6 mm a turn. Of
the climbs 1, 1.1, 1.3, 1.7, 2 and 3 times that, only 2 times builds. Half a
turn, one and two turns build; 5 and 10 do not.

By reading, not run: a circle's two arcs meet at its seams, and the seams lie
on the sketch's x direction, so about x and about y they stand differently to
the axis. The two walls there are fits of one smooth surface, and the check
asks whether they part beside the edge. Not known: why it cannot say that they
go on smoothly, whether main refuses the same bodies, and whether the same
happens at the other tolerances.

Done when a round wire and a tube build about either axis at every climb that
leaves its turns apart, at the three tolerances, with the 25 of the table as
rows or a sweep over such.

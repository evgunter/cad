---
id: a-cut-in-the-plane-of-a-crossed-rim-refuses-to-carry-its-record
kind: issue
title: Keeping what lies past the plane of a shell's rim refuses, where an outline of the rim crosses another, though the other half builds
status: open
opened: 2026-12-28
priority: P3
---

Found by the first review of PR 11528, and run again on its fixed head.

*The body.* A block 60 by 40 by 30 mm with a bore of radius 10 down to z = 20,
and a bore of radius 3 through it, 6.5 mm off the wide one's axis, so that the
two walls are nearer to each other than the shell's wall is thick. It is opened
at its shoulder, z = 20, at 1 mm. The rim there is two faces that face opposite
ways, with two vertices where the shoulder's outline crosses the hollow's.

*What refuses.* A block that covers all above z = 20: its difference from the
shell builds, 6513.5575 mm³, and its intersection with the shell refuses: "the
Boolean could not carry a contact record the Boolean found onto its result:
whether record 14's touch is on [face 23v5, face 36v3] could not be read". At
2 mm the same, and with the narrow bore 5.7 mm off. Where the bores are 4.5 or
2 mm apart no outline crosses another, and both halves build.

Half a stepped shaft opened at its narrow round wall does the same under a cut
in the plane that touches that wall (the outline (0,0) (20,0) (20,10) (10,10)
(10,40) (0,40) turned half way, cut at z = -10).

Main opens none of these bodies, so it does not reach the refusal by this road.
Not traced further.

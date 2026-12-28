---
id: a-round-pin-just-past-the-gap-off-its-holes-wall-takes-gigabytes-to-drive
kind: issue
title: A round pin just past the gap off its round hole's wall takes minutes and gigabytes to drive
status: open
opened: 2026-12-26
priority: P2
cost: M
---

From the review of PR 11705, which did not cause it: main has it too.

**The pose**, eps 1e-9: a cube of side 1 with a round hole of radius 0.2 through it, and in the hole a
round pin on the same axis whose radius is 1.2e-8 less, so its wall is just past the gap's 10 eps off
the hole's. The pin's foot is 0.25 over the cube's, and its top slides from 1e-3 under the cube's top
to 1e-3 over it. The two are assembled, and a union takes the assembly.

| depth of the drive | cost |
|---|---|
| 3 | about 125 s and 4.4 GB, with one receipt under main's rule for a solid pair's name and under the PR's |
| 6 | over 8 GB: killed for memory once, and stopped at 10 GB a second time |

At depth 6 main's rule finished once, in a process shared with other poses, and the memory of the two
was not compared there. A pin whose wall is 5e-9 or 9e-9 off, inside the gap, certifies nothing.
What the time and the memory go to was not traced.

**Done** when the drive to depth 6 stays inside what the other pins in holes take, or refuses the box
with a reason.

---
id: a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed
kind: issue
title: A drilled rod whose loop's corners keep their order still refuses at some poses, saying that they passed or that there is no way through
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by the review of PR 11538, which made most rods with a slanted hole
shell. These refuse though no seam passes another on the loop, so the body
exists and the refusal's sentence is false. None builds a wrong body.

Lengths are in mm and angles in rad. Each is a run of radius 10 less a
through hole of radius `r`, its axis `off` from the run's, walls inset by `t`.
A hole or a run with `n` seams has them evenly round it, the first at the
angle given.

**1. The loop's tip stands outside the ball, between two corners inside it.**
`replace_face::past_its_reading` asks of the corners alone. The section is cut
open at the tip and has no period, so `on_its_turn` cannot name its ends on a
turn, the edge reads backward, and it refuses `MovedCornersPass`.

- 20°, `r` 1, `t` **0.1**, hole seams at 0.296, three run seams, one of them at
  `y = 0`: it refuses at 8 of 10 poses that the whole body was turned to, and
  shells at 2. At `t` 0.05 it shells. The ball's radius is 3.335, the corners
  stand 3.272 and 2.941 from its centre.
- 20.8°, `r` 3, `off` −1, `t` **0.2**, seams 0.25 and 0.227, one run seam.
- 18°, `r` 1.5, `t` 2.5, seams 2.002 and 1.015.

**2. The old middle's nearest foot is on the loop's other side.**
`replace_face::on_its_turn` tells an edge's own arc by that foot, finds it
outside the right arc, and leaves the ends as they were: `MovedCornersPass`.

- 39.3°, `r` 1, `off` 5.3, `t` 1.129, three hole seams from 1.724, run seam
  −1.022. The seams are 2.09 apart at the closest.
- 39.7°, `r` 1, `off` 5.93, `t` 1.5, seams 0.
- 26.8°, `r` 0.7, `off` 1, `t` 1, run seams −1.59, opened.

**3. A corner's foot is sought up to the turn's end and not past it.**
`replace_face::read_ends` starts at the old end's parameter.

- 30.6°, `r` 1.5, `t` 2.5, both seams at 0: `VertexDisagreement`, 0.54 mm,
  "There is no way through yet", natively and from STEP. The search starts at
  0.6866 of the turn and stops at 1.0; the foot is at 1.00645. The same body
  shells at 30.5° and 30.7°, and at `t` 2.4 and 2.55, and refuses at 2.45.

**4. The section is lost** (`SectionVerdict::NoBranch`, "the moved surface no
longer meets the neighbour there. There is no way through yet"). The cause is
not traced.

- 48.65°, `r` 2, `t` 2.5, two hole seams from −1.05 and two run seams from
  −3.07, 0.68 apart at the closest.
- 57.3°, `r` 1, `off` 0.5, `t` 2.5, seams 0.83 and 0.011, two run seams, 0.95
  apart.
- 54.2°, `r` 1, `t` 1.5, two hole seams from −0.47 and two run seams from 0.031.
- A tapered hole at 37°, `r` 1.5 where the axes cross and growing by 0.015 a
  mm, `t` 2, three run seams from 1.154. Its seams' order was checked without
  the taper.

Where the seams do pass, the same verdict is right to refuse and has the wrong
words:
`work/shell/a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through.md`.

## Done when

Each pose above shells to its closed volume and passes tier 3, with one row a
cause, and a loop whose seams do pass still refuses.

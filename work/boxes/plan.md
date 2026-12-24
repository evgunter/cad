# BOXES — the plan

The region a face or edge can occupy, decided in several places.

Opened 2026-09-20 by REACH's priority-seam cut; cut again 2026-11-02,
when the rows that do not ask the extent question went to ONEDOOR and
`signed-penetration-depth` to CLEAR (`log.md`).

## The diagnosis

Every P1 row here is one question — *what region can this face or edge
occupy?* — answered away from the answer's home, or by an arm of it that
reads less than the home already knows.

## Order

The home is named (`[one-way.places]`, "The region a carrier, an edge or a
face can occupy": its cover) and gated (`scripts/gates/cover-kind-match.sh`).
The three units of 2026-12-23 landed (PRs 10001, 10046, 10081; `log.md`).
What is left at P1 is one shape:

1. `sphere-operand-box-is-the-whole-ball`: a sphere face whose loop runs a
   circle tilted to the chart, across the ball's seam. The side it is on
   needs the area under a projected image enclosed, which
   `cover::signed_area` reads for straight and harmonic images only. A
   bound on the area between a piece of the image and its chord supplies it.

## Review posture

Dual, for the reason unit 2's was: some 25 readers take the face cover, and
a cover too tight is a silent wrong answer.

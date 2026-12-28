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
The units of 2026-12-23 and 2026-12-24 landed (PRs 10001, 10046, 10081,
10437, 10726; `log.md`), and no P0 or P1 row is left. In order of worth:

1. `a-face-cover-is-read-again-for-every-direction`: one read per face per
   operation. It wins back the time that reading a tilted cut's window
   costs, and most of what the reads cost before it.
2. The faces that still cover their whole carrier: a circle through a pole,
   a net's image, a spline face, a face with no stored rows.
3. The P3 and P4 rows, most of them a second spelling of one reading.
   `a-conic-arcs-cover-loses-a-point-past-the-end-of-a-very-short-arc`
   comes first: it is the one reason that a circle's nearest distance
   (`cover::arc_nearest`) is not read off its cover.

## Review posture

Dual, for the reason unit 2's was: some 25 readers take the face cover, and
a cover too tight is a silent wrong answer.

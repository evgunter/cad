# The side of a station on a torus face with spline edges

**Read first**: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` in full; `briefs/_common-1222.md` on this branch.

Branch `embed/a-torus-faces-side-is-read-in-milliseconds`, from `embed/a-heads-side-is-asked-once` (evgunter/cad#10484, which lands first; its lane pushes fixes there, so merge it in when it moves). File the row yourself, P0's sibling at **P1**, `cost: H`, `parent: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`. Letter M, single full review.

## What is wrong

A head asks on which side of a face's trim a foot of its edge lies (`Regions::side`, from `Feet::off_face`; the reading is `cell_region::witness`). On a torus face whose trim holds section splines one ask takes 0.5 s at 20 mm and 1.5 s at 2 m, and a head asks 8 times. A donut parted at its top and bottom circles with a rod through its tube, a little off the tube's centre, so takes 70 s in place of 10, and 225 s in place of 19 at 2 m. With the rod centred on the tube an ask takes 0.01 s, and there are 2 (`briefs/hunt-done-report.md`, 1 and 2).

This is what still keeps evgunter/cad#10220 from landing.

## What to find out first

1. **Where the 0.5 s goes** in one ask: the band it is placed at, the shared boundary walk, the region's build (`torus_region::torus_face_region`), each path that its parity takes (how many are tried, how many are refused, and by what), or the edge's own search. And why off centre is fifty times dearer than centred.
2. **Why the first answers are `Undecided`**, and how far from the trim the foot then stands. A station well off the trim that does not get a side is a defect of the reading, and not of its cost.
3. **Whether `course` and `head_to` ask the same places twice.**

## What is wanted

The side of a station in milliseconds on such a face, decided wherever the station stands past the trim's error. Three things to weigh, none of them a prescription:

- A foot near the trim has a side that the nearest piece of the trim names by itself; a parity over the whole face is a far longer way to the same word. evgunter/cad#10484 did the like for a spline face, whose station is placed in its chart.
- What a face's region costs to build should be paid once for a face, and not once for a station.
- A question asked twice is answered once.

**What must hold**: a certified reading. A side that is said and wrong is a silent wrong verdict, here and in main's walk, so whatever door you change, compare it with the old one over random stations of faces with spline, circle, ellipse and seam edges on a torus, a cone, a cylinder and a sphere: no side may differ, and what was decided stays decided. If a better reading lives in the point door itself (`contain::torus_face_containment`, `torus_region`), change it there and every reader gains; then the boolean's own rows run too. `work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md` may be the same cost: time one of its ops before and after, and say so in that row.

**Stop and write to me** if the only cure is a new certificate, or a change of what a side means; or after three hours with no cure, with what 1 to 3 showed.

## Done when

- `iodonutz-across-off` + and & at 20 mm and + at 2 m come to within twice their time with the ask off, on your hunt tree;
- a row counts the work, not the seconds, of one such side, and one holds a side that the old reading left undecided;
- `ci` of topo, the slow rows of the modules you touch, clippy with all features.

Report: `SIDE ON A TORUS READY <head>`, at most 80 lines: the three answers, what you changed and why there, the comparison's table, times before and after, what you did not run.

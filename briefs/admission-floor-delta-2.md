# PR 9580, delta read 2: a carrier the kernel makes stores a point near its piece

You reviewed this PR and read `738dd97d0c`. This is one narrow read, of **`b1d2d2c9b7..2f8f5a282f`** on `oneround/ev-admission-floor-wip` (two commits after your last head: the first moves the stored extent into `geom`'s cover module and passes the gates; I read it and accepted it). The lane goes on beside you with rows: findings of your last read about rows and tables are being fixed, so leave them out.

**Why.** One of you found that a slightly tapered round body, halved through its axis, builds on main and was refused: the plane × cone section stored its two rulings at the cone's apex, a thousand kilometres off, and the door asks a line's stored origin. The rule now is that **a carrier the kernel makes stores a point near the piece it is made for, never a derived far point of the surface it lies on.** Each ruling now stores the reach's foot on it, and the one production reader that took the parameter zero for the apex reads the apex's parameter from the cone.

**Claims to falsify:**
1. **No reader still takes a ruling's parameter zero, or its origin, for the apex.** Follow every consumer of `PlaneConeSection::ApexLinePair` in `geom-brep`, `topo` and `sweep`, and of the carriers they pass on: joins, the vertex fan, chord joins, offsets, replaced faces, pcurves, properties, STEP's writer.
2. **The apex's own parameter, `l.param(apex)`, is good enough where it is read:** the rays of the section's node part there. Ask it of an apex near the region and one near the box's reach.
3. **No other mint of the kernel stores a derived far point.** Sweep every production construction of a line, conic, plane or surface whose stored point is an apex, a centre, a pole, a crossing of two carriers or a foot from the world's origin, and say for each where that point can stand from the piece. A site where a natural body is refused and main builds it is a MAJOR; show it with a body where you can.
4. **The new rows** go red with the fix undone, at 1e-9 and at the least ε.

Build only what you need, under your own target directory. This read is short: report when claims 1 to 4 are settled, and do not wait for a suite.

**Report:** `review/PR-9580/delta-2.md` on your review branch: the ladder verdict; the claims; the list of mints for claim 3; MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION; then Style. Do not name your model, and put no co-author trailer in your commits. Send the session that dispatched you the sha, the verdict and the counts; for a MAJOR, send it as soon as you have it.

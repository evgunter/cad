# What a moved direction holds: round 4

You parted in round 3. **A** holds the agreed state: a direction is made unit once, when it is made, with one read out. **B** takes the other: a direction stores its vector as made, and the read divides. Both reports are in `briefs/direction-round-4/`. You already agree on: arc length, the factor deleted, no claim that three numbers are unit, a frame left as PR 9007 has it, that only a line's direction is stored alone, and landing with or after the motion step.

Much of the difference is about facts, so each of you runs one half on the kernel. A scratch build at PR 9031's head is fine (`df09918427`, or the lane's newest pushed commit); push it nowhere but your own branch, as a patch file under `design/`.

**Common to both.** Read the other's round 3. Say what moved you, or that nothing did, and whether your own argument is answered.

**A runs the reads.** Make a line keep its vector as made and read its unit vector by division, at every scalar.
- `Interval` and `Sym`: run the suites of geom, geom-brep and topo at those scalars on both states. Which row goes from decided to in band or refused, or the other way? Your widening of 35 times comes from dividing at each of six derived steps. In B's version a derived vector stays a vector until someone needs its direction. Does the compounding still happen there, and on which path in the kernel?
- `f64`: the time of one Boolean and one mesh on a body with many straight edges, both states. Your read costs differ (12 ns against 1 ns for a line read at many `t`); find out why.

**B runs the exact digits.** A says no decision turns on them. You name two sites that ask for one direction by equal bits (`injective::stated_parallel` and the sweep's still step).
- For those two, and any other that you find: a body someone would model, on which the stored unit vectors answer wrong or refuse and the vectors as made do not. If there is none, say so; that is A's point.
- Sort the struct fields that hold a `UnitVec3`: stored directions, or values read once. Is any held unit vector later moved, so that the make-unit rule comes back? How many places outside a line would hold a `Direction`?
- STEP: does a re-export of an imported line's ratios have to match the file, and under which clause?

**Then, both:**
1. Your recommendation and confidence, on the facts that you have. Name the one fact that would turn it, and whether the other half may hold it.
2. **The principle under it.** Which of these does DESIGN ask for, and by which clause: that a type's claim is exactly true of what it stores (B), or that a value is put in its one form when it is made (A)? Is either already a clause, and does it decide this?
3. If you now agree with the other, the README section that you would both sign, at most 130 words.

At most 70 lines, as `round-4.md` beside the others. Push, and send me the commit and at most 12 lines. The rules of the first statement stand, apart from the scratch build.

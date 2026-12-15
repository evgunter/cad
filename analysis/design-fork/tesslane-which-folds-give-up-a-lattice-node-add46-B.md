TESSLANE fork 12, designer, on addendum-46.md. (Nothing run.)

**The text is wrong on this branch, and the wrong words are "and the lesser coordinate on the run's other faces".** They make the line's position a choice each *face* makes: a face that owns an end puts the line at its own end, the others at the lesser coordinate. So one merged line has two positions in the run, and a rim with no end there, shared by a face of each kind, faithfully takes both. The probe read the text correctly; the text confuses two things that the earlier clause kept apart: where the **line** stands, and which point a **rim** holds.

**The clause, in place of "where both are ends each rim's own end serves on its rim, and the lesser coordinate on the run's other faces":**

> where both are ends the line stands at the lesser of them, on every face of the run; a rim that owns one of them keeps that end as its chord point there, and a rim that owns neither takes the line's.

**What it makes true.**
- *The line:* one position for the whole run, the same on a face that owns an end as on one that does not. (The "lesser" is taken once for the run, in the chart the division is laid in, so it cannot differ between faces whose charts run opposite ways.)
- *A rim with no end among them* (the full circle in the lane's cell): one chord point, at the line. Not two.
- *A rim that owns one of the ends:* that end, its own vertex, and no other point there. So "each rim's own end serves on its rim" survives, as a statement about the rim's chord, which is what it was always for: a rim's chord ends on its own vertex.
- *A face that owns the end which is not the lesser:* its rim's end now stands off its line by up to the threshold, on its own face as on every other. That is the offset both thresholds were sized to make harmless (the lane measured an end standing off its merged line by nearly the whole fraction at over a thousand times the bound, at tubes 0.005 and 0.001). The old words spared the owning face that offset at the price of a second line position; the offset is the cheaper of the two by the lane's own inference (a piece a few allowances long on the shared rim is the regression's shape).

This is the lane's first candidate. Its second (lay the rim from one face's choice only) leaves the two faces of that rim with different lines and one of them with a chord point that is not on its line, which is the fault of this whole fork.

**Two things for the unit that this branch shows.**
- *More than two.* The lane's forced cell merged three ends into one line. The clause should be read, and the unit's docs should say, for a cluster: the line at the least of them; each rim that owns one keeps its own; a rim that owns none takes the line's. And a cluster built by chaining (a near b, b near c, a not near c) can be wider than the threshold; the unit must say how a cluster is formed so its width is bounded, and pin it.
- *A physical body.* None was built with this topology (a rim with no end near two ends that merge, shared by a face of each kind). Before landing, the unit owes one: the forced-threshold cell proves the code path and not the geometry.

**The first half of the sentence is unaffected.** "Where one of them is a rim's end the line stands at that end, and a division point that close to it is not laid" already gives one position for the whole run, since a division point is nobody's vertex.

## For the orchestrator
- The runs so far match what was predicted (the small far rim refuses at one allowance and meshes at K = 16 and 1024; the two-ends cell meshes throughout, so on that body one allowance would have done and K is carried by the far rim alone). Nothing in them changes a word besides the clause above.
- Still to come, and still holding the PR: the tangent cell's mesh runs at 1e-2, 1e-6 and 1e-7; the regression cell and its sweep under the text; the notched pipe; the ci set and the pole map; and a re-run of the forced cell under the corrected clause (expect one chord point on 6v1 and 8v1 per merged line).

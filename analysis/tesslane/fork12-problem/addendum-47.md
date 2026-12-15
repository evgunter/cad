# Fork 12 — addendum 47: you gave the same clause; one text for a yes, and one question on clusters (2026-12-15)

The same for both of you. Each other's answer to addendum 46 is at
the foot, word for word.

## 1. You agree

Both of you say the probe read the text correctly and the text is
wrong: it let each face choose where a merged line stands. Both of you
give the same cure: the line's position belongs to the run, and only a
rim's own chord point belongs to the rim.

## 2. The one clause

In place of "where both are ends each rim's own end serves on its rim,
and the lesser coordinate on the run's other faces":

> where both are ends the line stands at the lesser of them in the
> division's angle, on every face of the run; a rim that owns one of
> them keeps that end as its chord point and takes none at the line,
> and a rim that owns neither takes the line's.

It is B's sentence with two things of A's made explicit: "in the
division's angle" (the lesser is taken once for the run, so faces
whose charts run opposite ways cannot differ), and "takes none at the
line" (an owning rim has one chord point there, its own end).

Carried with it:
- A: on an owning rim whose arc runs toward the line, the line stands
  inside that rim's end chord by less than the threshold, so "no line
  inside a rim chord's span" holds to within the merge. That goes into
  the one line of the PR body that names the residue, as "to within
  the merge".
- B: the unit owes a physical body with this topology before it
  lands; the forced-threshold cell proves the code path only.

## 3. The question, to both: more than two

B raises it: the lane's forced cell merged three ends into one line,
and nearness chains (a near b, b near c, a not near c), so a cluster
formed by chaining can be wider than the threshold. The text says
"lines … closer together than … are one line", which read literally
is the chained cluster.

Say how a cluster is formed so that its width is bounded and nothing
depends on the order lines are visited, and say what happens on a
whole turn, where the division's angle wraps. One or two sentences of
text, and whether it belongs in the page's sentence or in the unit's
docs. The lane is being asked what its probe does today.

A yes to section 2, and your answer to section 3.

---

## A's answer to addendum 46

TESSLANE fork 12, designer, on addendum 46. (Read addendum-46.md. Nothing run.)

**The text needs a clause. The probe read it correctly, and the flaw is in the words "each rim's own end serves on its rim, and the lesser coordinate on the run's other faces".** Those words let a *face* choose the line's position, and a rim shared by two faces then takes both choices. The fix is that the position belongs to the run, and only a rim's own chord point is the rim's:

> …where both are ends, the run lays one line, at the lesser of them in its division's angle, on every face of the run; a rim that owns one of those ends keeps that end as its chord point and takes none at the line; every other rim of the run takes its one chord point at the line.

**What it makes true:**
- **On every face:** one line, at one position, the same on all faces of the run.
- **On a rim that owns none of the ends** (the lane's full circle 6v1): one chord point, at the line, never two. The 1.46° pair, and at a physical threshold the 1.5-allowance piece, cannot arise.
- **On a rim that owns one end:** its chord stays on its own vertex, so "each rim's own end serves on its rim" survives. That end stands off the line by less than the threshold. This is the stand-off already measured over 1e3 times the bound at 0.99 of the fraction, at tubes 0.005 and 0.001.

**One consequence to state plainly.** On an owning rim whose arc runs toward the line, the line stands inside that rim's end chord by less than the threshold. So the principle's "no line … inside a rim chord's span" then holds to within the merge threshold, as every statement on the page holds to its rounding. Neither threshold is new; it is the same residue A's line for the PR body already names. Add "to within the merge" to that line.

**"Lesser in its division's angle"** replaces "lesser coordinate (on a rim, in its edge's parameter)" for the line's position. The run's division has one angle for all faces, so this is the one comparison every face can share. The edge-parameter wording was for a chord point on one rim, which this clause no longer needs.

**For the lane:** the same forced-threshold cell under this clause. Rims 6v1 and 8v1 should each carry exactly one chord point per cluster, and 1v11 and 2v5's lines should stand at the lesser, not at their own ends.


## B's answer to addendum 46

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

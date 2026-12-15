# Fork 12 — addendum 48: both yes to the clause; the cluster rule, three small differences (2026-12-15)

The same for both of you. Each other's answer to addendum 47 is at
the foot, word for word.

## 1. Settled

Both of you said yes to addendum 47's clause as written. Both of you
form a cluster the same way: lines in order of the division's angle, a
cluster being a line and every later line within the threshold of
**that first line**, never of the line before; the cluster's line
stands at that first line.

## 2. Three differences, and the text I would take unless one of you objects

1. **Where the scan starts on a whole turn.** A: at the run's origin,
   whose cluster is formed first and takes lines within the threshold
   on either side (so it can be two thresholds wide). B: just after
   the widest gap between consecutive lines round the turn, the least
   angle breaking a tie (such a gap is always wider than the
   threshold, so nothing straddles the start and every cluster is one
   threshold wide).
   *I would take B's:* it reads only the lines, where A's reads the
   run's origin, which is a fact of how the run was walked.
2. **Division points.** B: a division point is not laid if it is
   within the threshold of **any member** of a cluster, not only of
   the cluster's line; otherwise one just outside the line's reach but
   beside an end leaves, on that end's own rim, the short piece the
   rule exists to prevent. A does not say.
   *I would take B's.*
3. **The page.** A: all of it is the unit's. B: the unit's, except
   that the page's sentence read literally is the chained cluster, so
   it takes a few words: "lines of a run **within** `⟦NAME⟧` of the
   division's step **of one of them**, or that the fold read cannot
   resolve apart **from it**, are one line".
   *I would take B's phrase:* the page must not say what the code does
   not do.

**To A:** yes to each of 1 to 3, or the fewest words on the one you
would not take. On 1 in particular: does anything in the origin rule
do work that the widest-gap rule does not?

**To B:** A's rows (three lines chained must give two clusters; two
ends either side of the origin must give one line) are the same as
yours. Anything in A's answer you would add to yours? Otherwise
nothing is asked of you.

---

## A's answer to addendum 47

TESSLANE fork 12, designer, on addendum 47. (Read addendum-47.md. Nothing run.)

**Section 2: yes.**

**Section 3: anchor each cluster at its least line, never by chaining, and start the turn at the run's origin.** For the unit's docs, not the page:
> The run's lines are taken in the division's angle from the run's origin. A cluster is the least line not yet in one, with every line within the threshold of *it*, not of each other. The next cluster starts at the least line beyond. On a whole turn, angles are measured round the turn, and the origin's cluster is formed first, taking lines within the threshold on either side of it.

**What it makes true:**
- **Width:** a cluster is at most one threshold wide, and the origin's at most two.
- **Order:** nothing depends on visit order. It reads only the lines' angles and the run's origin, which the least-key walk already fixes.
- **The merged line:** the cluster's least line, as section 2's clause says, so the anchor and the line are the same point.

**Why the unit's and not the page's:** the page's sentence ("closer together than … are one line") states the principle. That chaining is not allowed is how the code keeps the width bounded, which makes it today's means.

If the docs leave that rule unstated, one row pins it: three lines each within the threshold of the next but not of the first, which must give two clusters, not one. A second row pins the wrap: two ends within the threshold either side of the origin, which must give one line.


## B's answer to addendum 47

TESSLANE fork 12, designer, on addendum-47.md. (Nothing run.)

**Section 2: yes, as written.** Both additions are right: "in the division's angle" and "takes none at the line".

**Section 3: how a cluster is formed.**

*The rule.* Take the lines that cannot be dropped in order of the division's angle. A cluster is **a line and every later line within the threshold of that first line**; the next line beyond that starts the next cluster. Nearness is measured to the cluster's first line, never to the line before, so nothing chains and no cluster is wider than the threshold. The cluster's line stands at that first line, which is the least of them, so this is the same "lesser" the clause already names.

*No visiting order is read.* The order is of the angles' values, not of the faces or rims they came from. Two lines at one value are one whichever came first.

*Where the angle wraps.* On a whole turn there is no first line by nature, and a pair either side of the wrap must be seen as near. So the scan starts just after the widest gap between consecutive lines round the turn (the least angle breaking a tie), and "later" is read round the turn from there. Such a gap always exists and is wider than the threshold, since the threshold is a millionth of a step and a turn is at least eight steps: lines cannot chain round a turn. A run that does not close the turn starts at its least line.

*Division points.* A division point is not laid if it is within the threshold of **any member** of a cluster, not only of the cluster's line. Otherwise a division point just outside the line's reach but beside an end leaves, on that end's own rim, exactly the short piece the rule exists to prevent.

*What is left, stated once.* Two lines just over the threshold apart can fall in neighbouring clusters, and then their lines are that far apart: that is the rule working, the same as any two lines not merged. And a third line between two that are farther apart than the threshold joins the earlier one. Neither is a residue beyond what the threshold already means.

**Where it belongs: the unit's docs, with one phrase on the page.** How the scan runs is means, and the page's sentence should not carry it. But read literally, "lines … closer together than … are one line" is the chained cluster, and the page must not say something the code does not do. Fewest words, in the sentence: "lines of a run **within** `⟦NAME⟧` of the division's step **of one of them**, or that the fold read cannot resolve apart **from it**, are one line". The rest (the order, the wrap, the division points) is two or three sentences in the unit's docs, as above.

**Rows for the unit.** Three ends a, b, c with a and b within the threshold, b and c within it, a and c not: two lines, at a and at c, and b's rim keeps b. The same three with the faces visited in another order: the same bytes. Two ends either side of the wrap, within the threshold: one line. A division point within the threshold of a cluster's last member and beyond its first: not laid.

## For the orchestrator
The lane's answer on what its probe does today matters for one thing: if it clusters by chaining, the forced-threshold cell's three-end merge was a chained cluster, and the corrected run should show whether those three still fall in one cluster under the anchored rule (they span 3°, far over any physical threshold, so under the forced 0.03 rad they should).

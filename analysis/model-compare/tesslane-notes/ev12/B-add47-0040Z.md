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

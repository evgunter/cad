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

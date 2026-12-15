TESSLANE fork 12, designer B, on addendum 63's question. (Read addendum-63.md @ 1890b4b611 only. Nothing run.)

**Yes, that is what I meant: the set of division points not laid is read once, on the whole division with every point laid, and is not iterated.** A trigger on the second reading is a finding, not a second round of declining.

Why I expect none (reasoned from the rule, not measured): declining a point removes its line's nodes and one chord point from the rims. The other lines, the clearance box (read from the division's step) and every other edge's points are unchanged, so every remaining node meets the same clearance test as on the first reading. A new trigger would mean something in the clearance depends on which neighbours are laid, and that would be worth knowing. The read-once definition is also what keeps the result independent of visiting order, and it cannot cascade into two neighbouring points both declined.

If the page needs words for it, six in the means clause do it: "…leaves unlaid, **read with every division point laid**, for a point of an edge…".

One thing on the implementer's stated approximation: the unlaid node itself is recorded from the clearance, so that part is exact; only the attribution to an edge is by points inside the box. If the clearance can drop a node for a side whose points are both outside the box, that node has no edge attributed and no trigger. I ask that the count log those as a bucket of their own (a division line's node unlaid with no boundary point in its box), so that a missed trigger shows as a number and not as silence.
